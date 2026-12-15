# hio_api_core

Gebaseerd op de hio single-core runtime en de streaming batch RPC-kernel van [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), bovenop [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Eén PUT-aanvraag bevat een batch van icode-gecodeerde aanroepen. De server voert alle subaanroepen gelijktijdig uit op de core die de verbinding heeft aanvaard en schrijft de resultaten in een expliciet geframeerde responsstroom in de volgorde van voltooiing; individuele aanroepen kunnen ook continu gegevens pushen. Wanneer de batch aanroepen bevat die responsheaders schrijven, worden de headers vastgehouden totdat de laatste aanroep die headers schrijft is voltooid, waarna ze gezamenlijk worden verzonden.

## Kernfuncties

- De aanvraagbody is `CallLi`; de parallelle lijsten leveren respectievelijk het volgnummer van de aanroep, de functie-ID en de icode-gecodeerde invoerargumenten. Tijdens het decoderen wordt gevalideerd dat de lengtes overeenkomen, dat de volgnummers niet nul zijn en uniek, en dat de batchgrootte en de bytegrens worden gerespecteerd. Een aanvraagbody die de limiet overschrijdt, wordt afgewezen voordat de kolomsgewijze decodering geheugen toewijst.
- De responsstroom maakt gebruik van expliciete inkadering binnen de HTTP-chunked body: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; de volgnummers van de aanroepen beginnen bij 1, waarbij 0 gereserveerd is voor protocolfouten op batchniveau. Het parsen is niet afhankelijk van pakketgrenzen op transportniveau. Variabele-lengte gehele getallen gebruiken compacte LEB128-codering, en niet-minimale coderingen die de integerbreedte overschrijden of redundante bytes bevatten, worden afgewezen als protocolfouten.
- Het parsen van frames leent de responsbuffer rechtstreeks zonder payloads te kopiëren, waardoor aanroepers frames in de volgorde van aankomst kunnen lezen. Bij een decoderingsfout wordt de cursor van de aanroeper niet verder opgeschoven.
- Statuscodes omvatten succes, streaming-entry, einde van de stroom, zakelijke fout, verificatiecode, niet-geauthenticeerd, niet-geautoriseerd, rate-limited, functie niet gevonden, ongeldige invoer, batchlimiet overschreden, interne fout en middlewarefout.
- Het foutenmodel onderscheidt frameworkstatus van sterk getypeerde zakelijke fouten. Zakelijke fouten kunnen automatisch worden omgezet met `?`; statuscodes kunnen los worden geretourneerd of een gecodeerde payload bevatten. Status die door extractors wordt geretourneerd, kan eveneens worden omgezet in elk type zakelijke fout.
- Gelijktijdige subaanroepen binnen dezelfde batch delen de aanvraagcontext. Aangepaste extractoren worden per type gecached: wanneer meerdere subaanroepen tegelijkertijd hetzelfde type extraheren, wordt `from_ctx` slechts één keer uitgevoerd en wachten de overige aanroepen om het resultaat te hergebruiken. Fouten worden op dezelfde manier gedeeld; als de extractietaak wordt geannuleerd, ontvangen de wachtende aanroepen de fout in plaats van oneindig te blijven hangen.
- `Ctx::attr` geeft aanvraagattributen bloot die door middleware zijn gemount, zodat externe `Extract`-implementaties deze kunnen lezen zonder dat de kernel kennis hoeft te hebben van zakelijke velden. Apparaatcookies, verificatiecodes en vertrouwde client-IP's worden respectievelijk geleverd door [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) en [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- De header-schrijfblokkade wordt op compileertijd via de handtekening gemarkeerd: als de batch geen aanroepen bevat die headers schrijven, worden de response-headers onmiddellijk verzonden. Als dat wel het geval is, worden eerst alle subaanroepen gelijktijdig uitgevoerd, worden de resultaatframes van gewone aanroepen vastgehouden en worden de headers, wanneer de laatste header-schrijvende aanroep is voltooid, samengevoegd en in één keer verzonden. De blokkade wordt opgeheven door de `Drop` van de aanroepafzender, zodat headers nog steeds worden verzonden, zelfs als een header-schrijvende aanroep een panic veroorzaakt of wordt geannuleerd.
- Een aanroep wordt gesloten na het beëindigingsframe; daaropvolgende dubbele verzendpogingen worden genegeerd.
- De server-side streaminginterface stuurt continu items via `StreamTx`; wanneer een client-ontkoppeling het onderliggende kanaal sluit, retourneert de verzendoperatie onmiddellijk een fout, waardoor de zakelijke taak kan afsluiten.
- Alle staat gebruikt `Rc`, `Cell` en `RefCell`; er worden geen cross-core locks, atomische operaties of gebokste futures geïntroduceerd.

## Gebruik

Het onderstaande voorbeeld komt overeen met `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Toont de dispatcher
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

// Extraheert de ingelogde gebruiker één keer per batch
struct AuthUser {
  name: String,
}

implementatie van Extract voor AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    als de header 'x-user' ontbreekt, dan {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

// Toont zakelijke fouten
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Zakelijke functie: `?` propageert de status van de extractor naar `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  als de naam van de gebruiker leeg is {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Echoert een UTF-8-parameter terug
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

Extract::from_ctx retourneert de `Result` van de crate; `Ctx::extract` retourneert `StatusErr`. Beide conversies laten een zakelijke functie `?` gebruiken om fouten rechtstreeks te propageren, ongeacht of het `Result<T>` of `Result<T, BizErr>` retourneert.

## Interfaces

- `RpcHandler`: `writes_head` en `call`; gegenereerde code implementeert dispatch voor elke functiegroep.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementeert `Handler` en kan direct worden gemount op `Router::put` met extra middleware-lagen erboven.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` en `Ext`: het contract voor aangepaste extractoren en een wrapper-type voor zakelijke functies.
- `SetHeader`: voegt responsheaders toe en overschrijft de statuscode. `SetCookie`: voegt een cookie toe.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, die een `StreamItem`-frame stuurt.
- `State`, `ApiErr`, `StatusErr`, `Result`: statuscodes, foutdragers, extractorstatus en result-aliassen.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, en `decode_frame_li`: codering/decodering van responsframes, waarbij `FrameRef` de bronbuffer zonder kopie leent.
- `CallLi` en `RpcCfg`: aanvraagbatch met limieten voor het aantal aanroepen, lengte en de grootte van de onbewerkte aanvraagbody.
