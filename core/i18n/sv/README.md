# hio_api_core

Byggd på hio:s enkärniga körtid och [icode](https://atomgit.com/i18n-site/rs/tree/main/icode):s strömbaserade batch-RPC-kärna, ovanpå [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

En enskild PUT-förfrågan bär med sig en batch anrop kodade med icode. Servern exekverar alla delanrop parallellt på den kärna som accepterar anslutningen och skriver resultaten i den explicit ramindelade svarsströmmen i den ordning de slutförs; även ett enskilt anrop kan kontinuerligt skicka data. Om batchen innehåller anrop som skriver svarshuvuden skickas huvudena först när det sista anropet som skriver huvuden har slutförts.

## Huvuddrag

- Förfrågans kropp är `CallLi`, där parallella listor anger anropsordning, funktions-ID och icode-kodade indata. Vid avkodning kontrolleras att längderna stämmer överens, att anropsordningen inte är 0 och inte förekommer flera gånger, samt att antalet batcher och bytegränsen inte överskrids. Förfrågans kropp som överskrider gränserna avvisas innan minne allokeras för kolumnvis avkodning.
- Svarsströmmen använder explicita ramar `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` inom HTTP-chunking. Anropsordningen börjar på 1, medan 0 är reserverat för protokollfel på batchnivå. Parsningen är inte beroende av transportlagrets paketgränser. Variabellånga heltal kodas kompakt med LEB128; kodningar som överskrider heltalbredden eller använder överflödiga bytes avvisas som protokollfel.
- Ram-parsningen återanvänder direkt svarsbufferten utan att kopiera nyttolasten, och anroparen kan läsa ramarna en efter en i den ordning de anländer. Vid avkodningsfel flyttas inte anroparens markör.
- Statuskoderna täcker framgång, strömelement, strömslut, affärsfel, verifieringskod, ej inloggad, otillräcklig behörighet, trafikbegränsning, funktionen finns inte, felaktiga indata, batchgräns överskriden, internt fel och middleware-fel.
- Felmodellen skiljer mellan ramverkets status och starkt typade affärsfel. Affärsfel kan automatiskt konverteras med `?`, och statuskoder kan returneras som de är eller bära med sig kodad nyttolast. Status som returneras av extraherare kan också konverteras till valfri affärsfelstyp.
- Parallella delanrop inom samma batch delar förfrågningskontexten. Anpassade extraherare cachas per typ; när flera delanrop samtidigt extraherar samma typ körs `from_ctx` endast en gång, medan de andra väntar och återanvänder resultatet. Vid misslyckande återanvänds felet på samma sätt; om extraheringsuppgiften avbryts får väntande anropare felet istället för att hänga upp sig.
- `Ctx::attr` exponerar de förfrågningsattribut som middleware har fäst, så att externa `Extract`-implementationer kan läsa attributen utan att kärnan behöver känna till några affärsfält. Enhetscookies, verifieringskoder och betrodda klient-IP-adresser hanteras respektive i [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) och [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Barriären för skrivning av huvuden markeras med en signatur vid kompilering: om batchen inte innehåller några anrop som skriver huvuden skickas svarshuvudena omedelbart; om de finns exekveras först alla delanrop parallellt, medan resultatramar från vanliga anrop lagras tillfälligt. När det sista anropet som skriver huvuden slutförs slås svarshuvudena samman och skickas i ett svep. Barriären hanteras av anropssändarens `Drop`; även om anropet som skriver huvudet panikar eller avbryts kan svarshuvudena ändå skickas.
- Anropet stängs efter avslutningsramen; efterföljande dubbletter ignoreras.
- Serverns strömgrenssnitt skickar kontinuerligt element via `StreamTx`; när klienten kopplar bort och den underliggande kanalen stängs returneras omedelbart ett fel, vilket gör att affärsuppgiften kan avslutas.
- All status hanteras med `Rc`, `Cell` och `RefCell`, utan att introducera lås mellan kärnor, atomära operationer eller inkapslade futures.

## Användning

Följande exempel motsvarar `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstrerar distributör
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
        let _ = tx.ok(&"signed in").await;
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

// Hämtar inloggad användare en gång per batch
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

// Ekar en UTF-8-parameter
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

`Extract::from_ctx` returnerar crate:s `Result`, medan `Ctx::extract` returnerar `StatusErr`; dessa två konverteringar gör att affärsfunktioner, oavsett om de returnerar `Result<T>` eller `Result<T, BizErr>`, direkt kan använda `?` för att propagera felet.

## Gränssnitt

- `RpcHandler`: `writes_head` och `call`, implementerade av genererad kod för att distribuera varje funktionsgrupp.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementerar `Handler` och kan fästas direkt på `Router::put`, med möjlighet att lägga till ytterligare middleware-lager.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` och `Ext`: anpassade extraherarkontrakt och omslutningstyper för affärsfunktioner.
- `SetHeader`: lägger till svarshuvuden och skriver över statuskoder. `SetCookie`: lägger till cookies.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, skickar `StreamItem`-ramar.
- `State`, `ApiErr`, `StatusErr`, `Result`: statuskoder, felbärare, extraherarens status och resultatalias.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` och `decode_frame_li`: kodning och avkodning av svarsramar, där `FrameRef` lånar källbufferten utan kopiering.
- `CallLi` och `RpcCfg`: förfrågningsbatchar samt gränser för antal, längd och den ursprungliga förfrågans kropp.
