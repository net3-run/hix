# hio_api_core

Baseret på hio's single-core-runtime og [icode](https://atomgit.com/i18n-site/rs/tree/main/icode)'s strømbaserede batch-RPC-kernel, bygget oven på [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

En enkelt PUT-anmodning indeholder en batch af icode-kodede kald. Serveren udfører alle subkald parallelt på den kerne, der accepterer forbindelsen, og skriver resultaterne i færdigstillingsrækkefølgen til en responsstrøm med eksplicitte rammer; et enkelt kald kan også løbende sende data. Hvis batchen indeholder kald, der skriver responshoveder, udsendes responshovederne først samlet, når det sidste kald, der skriver et hoved, er afsluttet.

## Kernegenskaber

- Anmodningsbrødets type er `CallLi`. Den parallelle liste angiver henholdsvis kaldets sekvensnummer, funktionsnummer og icode-kodede indparametre. Under afkodning kontrolleres det, at længderne stemmer overens, at sekvensnumrene ikke er 0 og ikke gentages, samt at batch-antal og bytegrænsen overholdes. Anmodningsbrød, der overskrider grænserne, afvises, før der allokeres hukommelse til kolonnevis afkodning.
- Responsstrømmen bruger inden for HTTP-chunking eksplicitte rammer af typen `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`. Kaldenes sekvensnumre begynder ved 1, mens 0 er reserveret til protokolfejl på batchniveau. Parsningen er ikke afhængig af transportlagets pakkeafgrænsning. Variabellange heltal anvender kompakt LEB128; koder, der overskrider heltallets bitbredde, eller som bruger overflødige bytes i stedet for den mest kompakte repræsentation, afvises som protokolfejl.
- Rammeparsningen genbruger direkte responsbufferen uden at kopiere payloaden, så den kaldende part kan læse rammerne én ad gangen i ankomstrekkefølgen. Ved afkodningsfejl flyttes den kaldende parts markør ikke.
- Statuskoderne dækker succes, strømmelement, strømmeafslutning, forretningsfejl, bekræftelseskode, ikke logget ind, manglende rettigheder, ratebegrænsning, manglende funktion, ugyldige indparametre, batchgrænse overskredet, intern fejl og fejl i middleware.
- Fejlmodellen skelner mellem frameworkstatus og stærkt typede forretningsfejl. Forretningsfejl kan konverteres automatisk med `?`, og statuskoder kan returneres alene eller ledsages af en kodet payload. Status, der returneres af ekstraktorer, kan også konverteres til enhver forretningsfejltype.
- Subkald, der udføres parallelt inden for den samme batch, deler anmodningskonteksten. Brugerdefinerede ekstraktorer cachelagres efter type. Når flere subkald samtidigt ekstraherer den samme type, udføres `from_ctx` kun én gang, mens de øvrige venter og genbruger resultatet. Fejl genbruges på samme måde; hvis en ekstraheringsopgave annulleres, modtager de ventende parter fejlen i stedet for at blive hængende.
- `Ctx::attr` eksponerer de anmodningsegenskaber, som middleware har knyttet til. Eksterne `Extract`-implementeringer kan læse disse egenskaber, uden at kernelen behøver at kende til nogen forretningsfelter. Enhedscookies, bekræftelseskoder og IP-adresser for betroede klienter findes henholdsvis i [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) og [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Barrieren for skrivning af hoveder markeres med en signatur fra kompileringstidspunktet: Hvis batchen ikke indeholder kald, der skriver hoveder, udsendes responshovederne straks. Hvis der er sådanne kald, udføres alle subkald først parallelt, og resultatrammerne fra almindelige kald gemmes midlertidigt. Når det sidste kald, der skriver et hoved, er afsluttet, samles responshovederne og sendes i ét stykke. Barrieren afregnes af kaldsenders `Drop`-implementering, så responshovederne kan stadig udsendes, hvis et kald, der skriver et hoved, panic'er eller annulleres.
- Kaldet lukkes efter afslutningsrammen, og efterfølgende gentagne afsendelser ignoreres.
- Serverens strømmeinterface sender løbende elementer via `StreamTx`. Når en afbrudt klient lukker den underliggende kanal, returnerer afsendelsen straks en fejl, så forretningsopgaven kan afsluttes.
- Alle statusser anvender `Rc`, `Cell` og `RefCell` uden at indføre låsning mellem kerner, atomære operationer eller boxed futures.

## Brug

Følgende eksempel svarer til `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demo af distributoren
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

// Ekstrahér den loggede bruger én gang per batch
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

// Demo af forretningsfejl
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Forretningsfunktion: `?` fremsender ekstraktorens status til `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Echoér en UTF-8-parameter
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

`Extract::from_ctx` returnerer crate'ens `Result`, mens `Ctx::extract` returnerer `StatusErr`. Disse to konverteringer gør, at forretningsfunktioner, uanset om de returnerer `Result<T>` eller `Result<T, BizErr>`, direkte kan fremsende resultater med `?`.

## Interface

- `RpcHandler`: `writes_head` og `call`. Den genererede kode implementerer distributionen for hver gruppe af funktioner.
- `RpcService`: `new`, `with_cfg` og `with_batch_limit`. Implementerer `Handler` og kan knyttes direkte til `Router::put`, hvorefter yderligere middleware-lag kan tilføjes.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` og `Ext`: Kontrakt for brugerdefinerede ekstraktorer samt en indpakningstype til forretningsfunktioner.
- `SetHeader`: Føj responshoveder til og overskriv statuskoden. `SetCookie`: Føj en cookie til.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, som sender en `StreamItem`-ramme.
- `State`, `ApiErr`, `StatusErr`, `Result`: Alias for statuskoder, fejlpayloader, ekstraktorstatus og resultater.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` og `decode_frame_li`: Kodning og afkodning af responsrammer, hvor `FrameRef` genbruger kildebufferen uden kopiering.
- `CallLi` og `RpcCfg`: Anmodningsbatch samt grænser for antal, længde og det oprindelige anmodningsbrød.
