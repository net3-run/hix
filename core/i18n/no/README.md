# hio_api_core

Bygget på hios enkeltkjerne-runtime og [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) sin strømbaserte batch-RPC-kjerne, over [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Én enkelt PUT-forespørsel bærer en batch med anrop kodet i icode. Tjeneren utfører alle underanropene parallelt på kjernen som tok imot forbindelsen, og skriver resultatene i ferdighetsrekkefølge inn i en responsstrøm med eksplisitte rammegrenser; et enkelt anrop kan også sende data kontinuerlig. Dersom batchen inneholder anrop som skriver responsheaderen, ventes det med å sende headeren til det siste slikt anrop er ferdig.

## Hovedegenskaper

- Forespørselsinnholdet er `CallLi`. Den parallelle listen oppgir henholdsvis anropsnummer, funksjonsnummer og icode-kodet innparametere. Ved dekoding kontrolleres det at lengdene er konsistente, at anropsnumrene er ikke-0 og ikke gjentatt, samt at batchantall og bytegrense overholdes. Forespørselsinnhold som overskrider grensene, avslås før kolonnebasert dekoding allokerer minne.
- Responsstrømmen bruker eksplisitte rammegrenser i HTTP-blokkinnholdet: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`. Anropsnumrene begynner på 1, mens 0 er reservert for protokollfeil på batchnivå. Parsingen er uavhengig av transportlagets pakkegrenser. Variabelt lange heltall bruker kompakt LEB128; koder som overskrider heltallsbredden eller bruker overflødige byteer i stedet for den mest kompakte formen, avslås som protokollfeil.
- Rammeparsingen låner responsbufferen direkte uten å kopiere nyttelasten, slik at kalleren kan lese ramme for ramme i ankomstrekkefølgen; ved dekodefeil flyttes ikke kallerens markør.
- Tilstandsmerkene dekker suksess, strømelement, strømslutt, forretningsfeil, verifikasjonskode, ikke innlogget, manglende tillatelse, ratebegrensning, ukjent funksjon, feil innparametere, batchgrense overskredet, intern feil og mellomvarefeil.
- Feilmodellen skiller mellom rammeverkstilstander og sterktypede forretningsfeil; forretningsfeil kan konverteres automatisk med `?`, tilstandsmerker kan returneres barre eller med kodet nyttelast, og tilstanden fra ekstraktoren kan også konverteres til vilkårlige forretningsfeiltyper.
- Parallelle underanrop i samme batch deler forespørselskonteksten. Tilpassede ekstraktorer cachelagres etter type: når flere underanrop samtidig ekstraherer samme type, kjøres `from_ctx` bare én gang, mens de øvrige venter og gjenbruker resultatet; ved feil gjenbrukes også dette, og dersom ekstraheringsoppgaven avbrytes, mottar de ventende en feil i stedet for å henge permanent.
- `Ctx::attr` eksponerer forespørselsattributtene som mellomvaren har festet; eksterne `Extract`-implementasjoner leser attributtene ut fra dette, uten at kjernen trenger å kjenne til noen forretningsfelt. Enhetscookies, verifikasjonskoder og pålitelige klient-IP-er finnes henholdsvis i [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) og [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Header-skriverbarrieren markeres med signaturmerker bestemt ved kompilering: Dersom batchen ikke inneholder anrop som skriver header, sendes responsheaderen umiddelbart. Dersom den inneholder slike anrop, utføres først alle underanropene parallelt, mens resultatrammene fra vanlige anrop midlertidig lagres. Når det siste anropet som skriver header er ferdig, slås responsheaderen sammen og sendes i én omgang. Barrieren avvikles via senderens `Drop`, slik at responsheaderen fortsatt sendes selv dersom et anrop som skriver header, utløser en panic eller avbrytes.
- Anropet lukkes etter avslutningsrammen; senere gjentatte sendinger ignoreres.
- Tjenerens strømgrensesnitt sender elementer kontinuerlig via `StreamTx`; dersom klienten bryter forbindelsen og den underliggende kanalen lukkes, returnerer sendingen umiddelbart en feil slik at forretningsoppgaven kan avsluttes.
- All tilstand bruker `Rc`, `Cell` og `RefCell`, uten å innføre låser mellom kjerner, atomære operasjoner eller innpakket `future`.

## Bruk

Følgende eksempel svarer til `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstrasjon av distributør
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

// Hent innlogget bruker én gang per batch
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

// Demonstrasjon av forretningsfeil
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Forretningsfunksjon: `?` sender ekstraktorens tilstand videre til `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Speil tilbake en UTF-8-parameter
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

`Extract::from_ctx` returnerer crate-ens `Result`, mens `Ctx::extract` returnerer `StatusErr`; disse to konverteringene gjør at forretningsfunksjoner, uansett om de returnerer `Result<T>` eller `Result<T, BizErr>`, kan bruke `?` til å sende feilene videre direkte.

## Grensesnitt

- `RpcHandler`: `writes_head` og `call`; generert kode implementerer distribusjonen for hver gruppe funksjoner.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementerer `Handler` og kan festes direkte til `Router::put`, med ytterligere mellomvarelag over.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` og `Ext`: kontrakt for tilpassede ekstraktorer og innpakningstyper for forretningsfunksjoner.
- `SetHeader`: legger til responsheader og overskriver tilstandsmerket. `SetCookie`: legger til cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, sender `StreamItem`-rammer.
- `State`, `ApiErr`, `StatusErr`, `Result`: tilstandsmerker, feilbærere, ekstraktortilstand og aliaser for resultater.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` og `decode_frame_li`: kodning og dekoding av responsrammer; `FrameRef` låner kildebufferen uten kopiering.
- `CallLi` og `RpcCfg`: forespørselsbatcher samt grenser for antall, lengde og det opprinnelige forespørselsinnholdet.
