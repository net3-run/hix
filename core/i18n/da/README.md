# hio_api_core

Bygget ovenpå hio-singlekerneruntiden og streaming-batch-RPC-kernen fra [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), i kombination med [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

En enkelt PUT-anmodning indeholder en batch af icode-kodede kald. Serveren udfører samtlige underkald parallelt på den kerne, der accepterede forbindelsen, og skriver resultaterne til en eksplicit indrammet responsstrøm i færdiggørelsesorden; enkelte kald kan desuden løbende sende data. Når batchen indeholder kald, der skriver responsheaders, tilbageholdes headers, indtil det sidste kald, der skriver headers, er afsluttet, hvorefter de sendes samlet.

## Nøglefunktioner

- Anmodningens krop er `CallLi`; parallelle lister angiver henholdsvis kaldets sekvensnummer, funktions-ID og icode-kodede inputargumenter; ved afkodning valideres det, at længderne stemmer overens, at sekvensnumrene er ikke-nul og unikke, samt at batchantallet og bytegrænsen overholdes; en anmodningskrop, der overskrider grænsen, afvises, før den kolonnebaserede afkodning allokerer hukommelse.
- Responsstrømmen anvender eksplicit indramning inden for den chunkede HTTP-krop: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; kaldenes sekvensnumre starter ved 1, mens 0 er reserveret til protokolfejl på batchniveau; parsningen er uafhængig af transportlagets pakkegrænser; variable heltal bruger kompakt LEB128, og ikke-minimale kodninger, der overskrider heltallets bredde eller bruger overflødige bytes, afvises som protokolfejl.
- Ramme-parsningen låner responsbufferen direkte uden at kopiere nyttelastene, så kaldere kan læse rammer i ankomstorden. Ved afkodningsfejl fremrykkes kalders markør ikke.
- Statuskoder dækker succes, streaming-start, stream-afslutning, forretningsfejl, verifikationskode, uautentificeret, uautoriseret, ratebegrænset, funktion ikke fundet, ugyldigt input, batchgrænse overskredet, intern fejl og middleware-fejl.
- Fejlmodellen skelner mellem frameworkstatus og stærkt typede forretningsfejl. Forretningsfejl kan automatisk konverteres med `?`; statuskoder kan returneres alene eller med en kodet nyttelast. Status, der returneres af ekstraktorer, kan ligeledes konverteres til enhver forretningsfejltype.
- Samtidige underkald inden for samme batch deler forespørgselssammenhængen. Tilpassede ekstraktorer caches efter type: når flere underkald ekstraherer samme type samtidigt, køres `from_ctx` kun én gang, og de resterende venter på at genbruge resultatet. Fejl deles på samme måde; hvis ekstraktionsopgaven afbrydes, modtager ventende parter fejlen i stedet for at hænge uendeligt.
- `Ctx::attr` eksponerer forespørgselsattributter, der er monteret af middleware, så eksterne `Extract`-implementeringer kan læse dem uden at kernen behøver at kende til forretningsfelter. Enhedscookies, verifikationskoder og betroede klient-IP'er leveres af henholdsvis [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) og [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Header-skrivebarrieren markeres ved kompilering via signatur: hvis batchen ikke indeholder nogen header-skrivende kald, sendes svarhoveder straks. Hvis den gør det, udføres alle underkald først samtidig, resultatrammer fra almindelige kald holdes tilbage, og når det sidste header-skrivende kald afsluttes, samles hovederne og frigives i ét stykke. Barrieren afsluttes ved `Drop` af kaldsabsenderen, så hoveder frigives stadig, selv hvis et header-skrivende kald fejler eller afbrydes.
- Et kald lukkes efter sin afslutningsramme; efterfølgende duplikerede sendinger ignoreres.
- Server-side streaming-grænsefladen sender kontinuerligt poster via `StreamTx`; når en klient afbryder forbindelsen og lukker den underliggende kanal, returnerer senden straks en fejl, så forretningsopgaven kan afsluttes.
- Alt tilstand bruger `Rc`, `Cell` og `RefCell`; der introduceres ingen kerne-overskridende låse, atomære operationer eller indkapslede futures.

## Brug

Eksemplet nedenfor svarer til `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstrerer dispatcheren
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

// Henter den indloggede bruger én gang pr. batch
struktur AuthUser {
  navn: String,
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

// Demonstrerer forretningsfejl
#[derive(Debug, icode::Encode)]
enum BizErr {
  Låst,
}

// Forretningsfunktion: `?` videregiver ekstraktorstatus til `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Genspejler en UTF-8-parameter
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

`Extract::from_ctx` returnerer crate'ens `Result`; `Ctx::extract` returnerer `StatusErr`. Begge konverteringer lader en forretningsfunktion bruge `?` til at videregive fejl direkte, uanset om den returnerer `Result<T>` eller `Result<T, BizErr>`.

## Grænseflader

- `RpcHandler`: `writes_head` og `call`; genereret kode implementerer dispatch for hver funktionsgruppe.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementerer `Handler` og kan monteres direkte på `Router::put` med yderligere middleware-lag ovenpå.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` og `Ext`: kontrakten for brugerdefinerede ekstraktorer og en wrapper-type for forretningsfunktioner.
- `SetHeader`: tilføjer svarhoveder og overskriver statuskoden. `SetCookie`: tilføjer en cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, som sender en `StreamItem`-ramme.
- `State`, `ApiErr`, `StatusErr`, `Result`: statuskoder, fejlbeholdere, ekstraktorstatus og resultataliaser.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` og `decode_frame_li`: kodning/afkodning af svarrammer, hvor `FrameRef` låner kildebufferten uden kopiering.
- `CallLi` og `RpcCfg`: anmodningsbatch med begrænsninger på antal kald, længde og størrelse af råanmodningskroppen.
