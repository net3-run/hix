# hio_api_core

Byggd på hio:s enkärniga runtime och strömningsbaserade batch-RPC-kärnan från [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), ovanpå [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

En enskild PUT-förfrågan överför en batch med icode-kodade anrop. Servern exekverar samtidigt alla underanrop på den kärna som accepterade anslutningen och skriver resultaten i en explicit inramad svarsström i färdigställandeordning; enskilda anrop kan även kontinuerligt skicka data. Om batchen innehåller anrop som skriver svarsheadrar hålls headrarna tills det sista anropet som skriver headrar har slutförts, varefter de skickas tillsammans.

## Nyckelfunktioner

- Förfrågans kropp är `CallLi`; parallella listor anger i tur och ordning anropets sekvensnummer, funktions-ID och icode-kodade indataargument. Under avkodningen valideras att deras längder matchar, att anropens sekvensnummer är nollskilda och unika, samt att batchstorleken och bytegränsen respekteras. En förfrågans kropp som överskrider gränsen avvisas innan den kolumnvisa avkodningen allokerar minne.
- Svarsströmmen använder explicit inramning inom HTTP:s chunkade kropp: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; anropens sekvensnummer börjar på 1, medan 0 är reserverat för protokollfel på batchnivå. Parsningen är inte beroende av transportlagrets paketgränser. Variabellängdsintegers använder kompakt LEB128, och icke-minimala kodningar som överskrider integerbredden eller använder överflödiga bytes avvisas som protokollfel.
- Ramparsningen lånar svarspufferten direkt utan att kopiera nyttolaster, vilket gör att anropare kan läsa ramar i den ordning de anländer. Vid ett avkodningsfel flyttas inte anroparens markör framåt.
- Statuskoder täcker framgång, strömningsingång, strömslut, affärsfel, verifieringskod, oautentiserad, obehörig, hastighetsbegränsad, funktion ej funnen, ogiltig indata, överskriden batchgräns, internt fel och middleware-fel.
- Felmodellen skiljer mellan ramverkets status och starkt typade affärsfel. Affärsfel kan automatiskt konverteras med `?`; statuskoder kan returneras som de är eller bära med sig en kodad nyttolast. Status som returneras av extraktorer kan också konverteras till vilken affärsfelstyp som helst.
- Samtidiga delanrop inom samma batch delar anropskontexten. Anpassade extraherare cachas per typ: när flera delanrop extraherar samma typ samtidigt körs `from_ctx` endast en gång och de övriga väntar på att återanvända resultatet. Fel delas på samma sätt; om extraheringsuppgiften avbryts får väntarna felet i stället för att hänga obegränsat.
- `Ctx::attr` exponerar anropsattribut monterade av middleware, så att externa `Extract`-implementationer kan läsa dem utan att kärnan behöver känna till affärsfält. Enhetscookies, verifieringskoder och betrodda klient-IP-adresser tillhandahålls av [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) respektive [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Barriären för headerskrivning markeras vid kompilering utifrån signatur: om batchen saknar anrop som skriver headers skickas svarshederna omedelbart. Om batchen innehåller sådana exekveras först alla delanrop samtidigt, resultatramar från vanliga anrop hålls tillbaka, och när det sista anropet som skriver headers är klart slås headerna ihop och släpps i ett svep. Barriären avgörs genom `Drop` på anropsavsändaren, så headerna släpps även om ett anrop som skriver headers panikar eller avbryts.
- Ett anrop stängs efter sin avslutningsram; efterföljande dubbletsändningar ignoreras.
- Det serverbaserade strömmande gränssnittet skickar kontinuerligt poster via `StreamTx`; när en klientavhopp stänger den underliggande kanalen returnerar sändningen omedelbart ett fel, vilket gör att affärsuppgiften kan avslutas.
- All tillståndsdata använder `Rc`, `Cell` och `RefCell`; inga lås mellan kärnor, atomära operationer eller inkapslade futures introduceras.

## Användning

Exemplet nedan motsvarar `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstrerar dispatcheren
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, func_id: u32) -> bool {
    func_id == 2
  }

  async fn call(
    &self,
    ctx: Rc<Ctx>,
    func_id: u32,
    _call_id: u32,
    arg: Vec<u8>,
    tx: FrameTx,
  ) {
    match func_id {
      1 => {
        let _ = tx.reply(echo(&arg)).await;
      }
      2 => {
        SetCookie::new(Rc::clone(&ctx)).set_max("sid", "token");
        let _ = tx.ok(&"inloggad").await;
      }
      3 => {
        let stream = tx.stream_tx::<u32>();
        for item in [1, 2, 3] {
          if stream.send(&item).await.is_err() {
            return;
          }
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      4 => {
        let _ = tx.reply(profile(&ctx).await).await;
      }
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

// Hämtar den inloggade användaren en gång per batch
struct AuthUser {
  name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Some(name) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

// Demonstrerar affärsfel
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Affärsfunktion: `?` propagerar extraherarens status till `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Sänder tillbaka en UTF-8-parameter
fn echo(arg: &[u8]) -> Result<String> {
  Ok(from_utf8(arg).unwrap_or_default().to_owned())
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new().put("/rpc", RpcService::new(Api));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

`Extract::from_ctx` returnerar kretsens Result; `Ctx::extract` returnerar StatusErr. Båda konverteringarna låter en affärsfunktion använda `?` för att propagera fel direkt, oavsett om den returnerar `Result<T>` eller `Result<T, BizErr>`.

## Gränssnitt

- `RpcHandler`: `writes_head` och `anrop`; genererad kod implementerar dispatch för varje funktionsgrupp.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementerar `Handler` och kan monteras direkt på `Router::put` med ytterligare middleware-lager staplade ovanpå.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` och `Ext`: kontraktet för anpassade extraherare och en omslutningstyp för affärsfunktioner.
- `SetHeader`: lägger till svarshuvuden och skriver över statuskoden. `SetCookie`: lägger till en cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, som skickar en `StreamItem`-ram.
- `State`, `ApiErr`, `StatusErr`, `Result`: statuskoder, felbärare, extraherarens status och resultataliaser.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, och `decode_frame_li`: kodning/avkodning av svarsramar, där `FrameRef` lånar källbufferten med nollkopiering.
- `CallLi` och `RpcCfg`: anropsbatch med begränsningar för antal anrop, längd och storlek på råa anropsdata.
