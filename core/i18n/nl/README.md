# hio_api_core

Gebaseerd op de hio single-core runtime en de stroomgebaseerde batch-RPC-kernel van [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), gebouwd bovenop [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Een enkele PUT-aanvraag bevat een batch met icode-gecodeerde aanroepen. De server voert op de core die de verbinding accepteert alle subaanroepen gelijktijdig uit en schrijft de resultaten in voltooiingsvolgorde naar een expliciet geframede responsstroom; een enkele aanroep kan ook continu gegevens pushen. Als de batch aanroepen bevat die responskoppen schrijven, worden de responskoppen pas verzonden nadat de laatste koppen-schrijvende aanroep is voltooid.

## Kernkenmerken

- De aanvraagbody is `CallLi`. De parallelle lijst bevat respectievelijk het aanroepnummer, het functienummer en de met icode gecodeerde invoerparameters. Bij het decoderen wordt geverifieerd dat de lengtes overeenkomen, dat het aanroepnummer niet 0 is en niet dubbel voorkomt, en dat het aantal batches en de byte-limiet niet worden overschreden. Een aanvraagbody die de limieten overschrijdt, wordt geweigerd vóórdat de kolomsgewijze decodering geheugen toewijst.
- De responsstroom gebruikt binnen de HTTP-chunked body expliciete frames in het formaat `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`. Het aanroepnummer begint bij 1; 0 is gereserveerd voor protocolfouten op batchniveau. De parsing is niet afhankelijk van de pakketgrenzen van de transportlaag. Variabel-lange gehele getallen worden compact gecodeerd met LEB128; coderingen die de integerbreedte overschrijden of niet de minimale representatie zijn door gebruik van redundante bytes, worden als protocolfout geweigerd.
- De frameparsing maakt rechtstreeks gebruik van de responsbuffer zonder de payload te kopiëren; de aanroeper kan de frames één voor één lezen in de volgorde waarin ze arriveren. Bij een decoderingsfout wordt de cursor van de aanroeper niet verplaatst.
- De statuscodes dekken succes, stroomitem, einde van de stroom, zakelijke fout, verificatiecode, niet ingelogd, geen toestemming, rate limiting, functie niet gevonden, fout in invoerparameters, batchlimiet overschreden, interne fout en middlewarefout.
- Het foutmodel onderscheidt frameworkstatussen van sterk getypeerde zakelijke fouten; zakelijke fouten kunnen automatisch worden omgezet met `?`. Statuscodes kunnen onverzadigd worden geretourneerd of een gecodeerde payload bevatten; statussen die door extractoren worden geretourneerd, kunnen eveneens worden omgezet naar willekeurige zakelijke fouttypes.
- Gelijktijdige subaanroepen binnen dezelfde batch delen de aanvraagcontext. Aangepaste extractoren worden per type gecached: wanneer meerdere subaanroepen tegelijkertijd hetzelfde type extraheren, wordt `from_ctx` slechts één keer uitgevoerd; de overige wachten en hergebruiken het resultaat. Fouten worden eveneens hergebruikt: als een extractietaak wordt geannuleerd, ontvangen de wachtende taken een fout in plaats van voor onbepaalde tijd vast te zitten.
- `Ctx::attr` maakt de door middleware gemonteerde aanvraagattributen toegankelijk, zodat externe `Extract`-implementaties hierop kunnen lezen zonder dat de kernel enige zakelijke velden hoeft te kennen. Apparaatcookies, verificatiecodes en vertrouwde client-IP's bevinden zich respectievelijk in [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) en [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- De schrijfbarrière voor koppen wordt gemarkeerd via een compileertijd-handtekening: als de batch geen koppen-schrijvende aanroepen bevat, worden de responskoppen onmiddellijk verzonden. Als er wel zulke aanroepen zijn, worden eerst alle subaanroepen gelijktijdig uitgevoerd, waarbij de resultaatframes van gewone aanroepen tijdelijk worden opgeslagen; wanneer de laatste koppen-schrijvende aanroep is voltooid, worden de responskoppen samengevoegd en in één keer verzonden. De barrière wordt afgehandeld door de `Drop`-implementatie van de aanroepzender; zelfs bij een panic of annulering van een koppen-schrijvende aanroep kunnen de responskoppen nog steeds worden verzonden.
- De aanroep wordt gesloten na het terminatieframe; latere herhaalde verzendingen worden genegeerd.
- De stroominterface aan de serverkant verzendt via `StreamTx` continu items; wanneer een clientverbreking het onderliggende kanaal sluit, retourneert de verzending onmiddellijk een fout, zodat de zakelijke taak kan afsluiten.
- Alle statussen gebruiken `Rc`, `Cell` en `RefCell`, zonder locks over cores, atomische operaties of geboxte futures.

## Gebruik

Het volgende voorbeeld komt overeen met `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstratie van de dispatcher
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

// Per batch wordt de ingelogde gebruiker één keer geëxtraheerd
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

// Demonstratie van zakelijke fouten
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Zakelijke functie: `?` leidt de extractorstatus door naar `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Echo een UTF-8-parameter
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

`Extract::from_ctx` retourneert de `Result` van de crate, terwijl `Ctx::extract` een `StatusErr` retourneert. Deze twee conversies maken het mogelijk dat zakelijke functies, ongeacht of ze `Result<T>` of `Result<T, BizErr>` retourneren, `?` direct kunnen gebruiken om fouten door te geven.

## Interfaces

- `RpcHandler`: `writes_head` en `call`; de gegenereerde code implementeert de distributie voor elke groep functies.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementeert `Handler` en kan rechtstreeks aan `Router::put` worden gekoppeld, waarna verdere middlewarelagen kunnen worden gestapeld.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` en `Ext`: contract voor aangepaste extractoren en een verpakkend type voor zakelijke functies.
- `SetHeader`: voegt responskoppen toe en overschrijft de statuscode. `SetCookie`: voegt een cookie toe.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, verzendt een `StreamItem`-frame.
- `State`, `ApiErr`, `StatusErr`, `Result`: statuscode, foutdrager, extractorstatus en resultaat-alias.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` en `decode_frame_li`: codering en decodering van responsframes, waarbij `FrameRef` de bronbuffer leent zonder kopie.
- `CallLi` en `RpcCfg`: aanvraagbatch en limieten voor aantal, lengte en de oorspronkelijke aanvraagbody.
