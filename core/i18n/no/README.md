# hio_api_core

Bygget på hio-single-core-runtime og streaming-batch-RPC-kjernen fra [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), oppå [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

En enkelt PUT-forespørsel overfører en batch med icode-kodede anrop. Serveren utfører samtlige underanrop samtidig på kjernen som tok imot tilkoblingen, og skriver resultatene inn i en eksplisitt innrammet responsstrøm i ferdigstillingsrekkefølge; enkeltanrop kan også kontinuerlig sende ut data. Når batchen inneholder anrop som skriver responsheaders, holdes headerne tilbake til det siste header-skrivende anropet er ferdig, hvorpå de sendes samlet.

## Hovedfunksjoner

- Forespørselsinnholdet er `CallLi`; parallelle lister angir henholdsvis sekvensnummer for anropet, funksjons-ID og icode-kodede inndata; under dekoding valideres det at lengdene stemmer, at sekvensnumrene er ulik null og unike, og at batchantallet og bytegrensen overholdes; et forespørselsinnhold som overskrider grensen avslås før den kolonnebaserte dekodingen allokerer minne.
- Responsstrømmen bruker eksplisitt innramming innenfor den chunkede HTTP-kroppen: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; sekvensnumre for anrop starter ved 1, mens 0 er reservert for protokollfeil på batchnivå; paringen er ikke avhengig av transportlagets pakkegrenser; variabelt lange heltall bruker kompakt LEB128, og ikke-minimale kodinger som overskrider heltallsbredden eller bruker overflødige byteer avslås som protokollfeil.
- Rammeparingen låner responsbufferen direkte uten å kopiere nyttelaster, slik at anropere kan lese rammene i ankomstrekkefølge. Ved dekodingsfeil flyttes ikke anroperens markør fremover.
- Statuskoder dekker suksess, streamingoppstart, slutt på strøm, forretningsfeil, verifikasjonskode, uautentisert, uautorisert, ratebegrenset, funksjon ikke funnet, ugyldige inndata, batchgrense overskredet, intern feil og mellomvarefeil.
- Feilmodellen skiller mellom rammeverksstatus og sterkt typede forretningsfeil. Forretningsfeil kan automatisk konverteres med `?`; statuskoder kan returneres alene eller bære en kodet nyttelast. Status returnert av ekstraktorer kan også konverteres til enhver forretningsfeiltype.
- Samtidige underanrop innenfor samme batch deler forespørselskonteksten. Egne ekstraktorer lagres i cache etter type: når flere underanrop ekstraherer samme type samtidig, kjøres `from_ctx` bare én gang, og de andre venter på å gjenbruke resultatet. Feil deles også; hvis ekstraksjonsoppgaven avbrytes, mottar ventende feilen i stedet for å henge i det uendelige.
- `Ctx::attr` eksponerer forespørselsattributter som er montert av middleware, slik at eksterne `Extract`-implementasjoner kan lese dem uten at kjernen trenger å kjenne til forretningsfelt. Enhetsskjermer, verifikasjonskoder og tillit til klient-IP-er leveres av [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha), og [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) henholdsvis.
- Hode-skrivebarrieren er merket ved kompileringstidspunktet ved signatur: hvis batchen ikke inneholder hode-skriveanrop, sendes responsens hoder umiddelbart. Hvis den gjør det, utføres alle underanrop først samtidig, resultatruter fra vanlige anrop holdes, og når det siste hode-skriveanropet avsluttes, slås hodene sammen og frigjøres i ett slag. Barrieren blir avsluttet ved `Drop` av anropsavsenderen, slik at hoder fortsatt frigjøres selv om et hode-skriveanrop panikker eller avbrytes.
- Et anrop lukkes etter sin avslutningsramme; etterfølgende dupliserte sendinger ignoreres.
- Server-side streaminggrensesnitt sender kontinuerlig poster via `StreamTx`; når en klient kobler fra og lukker den underliggende kanalen, returnerer sendingen en feil umiddelbart, slik at forretningsoppgaven kan avsluttes.
- All state bruker `Rc`, `Cell`, og `RefCell`; ingen kjerne-overskridende låser, atomære operasjoner eller boksede fremtidsutsikter er introdusert.

## Bruk

Eksemplet nedenfor svarer til `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Viser dispatcheren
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
        Ekstraherer den innloggede brukeren én gang per batch.
      }
      _ => {
        Sender status til State::MissFunc.
      }
    }
  }
}

// Ekstraherer den innloggede brukeren én gang per batch.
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

// Viser forretningsfeil
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Forretningsfunksjon: `?` overfører ekstraktorstatus til `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Svarer med en UTF-8-parameter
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

`Extract::from_ctx` returnerer kretsens `Result`; `Ctx::extract` returnerer `StatusErr`. Begge konverteringene lar en forretningsfunksjon bruke `?` til å vidersende feil direkte, enten den returnerer `Result<T>` eller `Result<T, BizErr>`.

## Grensesnitt

- `RpcHandler`: `writes_head` og `call`; generert kode implementerer dispatch for hver funksjonsgruppe.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementerer `Handler` og kan monteres direkte på `Router::put` med ytterligere middleware-lag over.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` og `Ext`: kontrakten for tilpassede ekstraktorer og en omslutningstype for forretningsfunksjoner.
- `SetHeader`: legger til svarhoder og overskriver statuskoden. `SetCookie`: legger til en cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, som sender en `StreamItem`-ramme.
- `State`, `ApiErr`, `StatusErr`, `Result`: statuskoder, feilbærere, ekstraktorstatus og resultataliaser.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, og `decode_frame_li`: svarramme-koding/avkoding, der `FrameRef` låner kildebufferen med null kopiering.
- `CallLi` og `RpcCfg`: forespørselsbatch med begrensninger på antall anrop, lengde og størrelse på råforespørselskropp.
