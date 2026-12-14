# hio_api_core

Strøymande batch-RPC-kjerne bygd på hio sitt einkjernet kjøringsmiljø og [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), oppsett over [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Eitt enkelt PUT-forespurnad bær med seg ein batch av icode-koda anrop. Tenaren køyrer alle del-anropa samstundes på kjernen som tok imot tilkoplinga, og skriv resultata i den eksplisitt ramma responsstrøyma i den rekkjefølgja dei er ferdige; eitt enkelt anrop kan òg halde fram med å sende data. Dersom batchen inneheld anrop som skriv responshovudet, blir hovudet haldt tilbake til det siste slike anropet er ferdig, og så sendt samla.

## Hovudtrekk

- Førespurnadsinnhaldet er `CallLi`, og dei parallelle listene oppgjev høvesvis anropsnummer, funksjonsnummer og icode-koda inndata. Ved dekoding blir det sjekka at lengdene stemmar, at anropsnumra ikkje er 0 og ikkje går att, og at batch-talet og bytegrensa er overhaldne. Innhald som overskrider grensene, blir avvist før minnet blir alloka under lista-dekodinga.
- Responsstrøyma brukar eksplisitt ramma `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` i HTTP-blokkinnhaldet. Anropsnumra byrjar på 1, medan 0 er reservert for protokollfeil på batchnivå. Parsinga er ikkje avhengig av pakkegrenser på transportlaget. Variabellange heiltal brukar kompakt LEB128; kodingar som overskrider heiltalsbreidda eller som har overflødige byte (ikkje-minimale kodingar) blir avviste som protokollfeil.
- Rammeparsinga lånar responsbufferten direkte utan å kopiere nyttelasta, slik at anroparen kan lese rammene éin etter éin i den rekkjefølgja dei kjem. Ved dekodingsfeil blir markøren til anroparen ikkje flytta.
- Statuskodane dekkjar suksess, strøymelement, strøyme slutt, forretningsfeil, verifikasjonskode, ikkje innlogga, manglande løyve, ratebegrensing, ufunnen funksjon, feil inndata, batchgrense overskriden, intern feil og mellomvarefeil.
- Feilmodellen skil mellom rammeverkstatus og sterkt typa forretningsfeil. Forretningsfeil kan konverterast automatisk med `?`, statuskodar kan returnerast i rå form eller med koda nyttelast, og statusen som ekstraktoren returnerer kan konverterast til kva som helst forretningsfeiltype.
- Samstundes kjøyrte del-anrop i same batch deler førespurnadssamanhengen. Eigne ekstraktorar blir bufrerte etter type: når fleire del-anrop ekstraherer same type samstundes, blir `from_ctx` berre køyrd éin gong, medan dei andre ventar og gjenbrukar resultatet. Feil blir òg gjenbruke; dersom ekstraheringsoppgåva blir avbroten, får dei som ventar, feilen i staden for å bli hengande.
- `Ctx::attr` gjev tilgang til førespurnadseigenskapane som mellomvaren har festa. Eksterne `Extract`-implementasjonar les eigenskapane på denne måten, utan at kjernen treng å kjenne til nokon forretningsfelt. Einings-Cookie, verifikasjonskode og IP-adresser for pålitelege klientar finst høvesvis i [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) og [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Hovudskrive-sperren er merkt med signaturar frå kompileringstida: dersom batchen ikkje inneheld anrop som skriv hovudet, blir responshovudet sendt med ein gong. Dersom det finst slike anrop, blir først alle del-anropa køyrde samstundes, resultatrammene frå vanlege anrop blir bufrerte mellombels, og når det siste anropet som skriv hovudet, er ferdig, blir responshovuda samla og sende i éin omgang. Sperren blir avvikla av `Drop` på anropssendaren, og responshovudet blir likevel sendt dersom eit hovudskrive-anrop panikkar eller blir avbrote.
- Anropet blir lukka etter avslutningsramma, og seinare gjenkommande sendingar blir ignorerte.
- Tenestrøymet interfacet sender element kontinuerleg via `StreamTx`. Dersom klienten koplar frå og den underliggjande kanalen blir lukka, returnerer sendinga straks ein feil, slik at forretningsoppgåva kan avsluttast.
- Alle statusar brukar `Rc`, `Cell` og `RefCell`, utan å innføre lås mellom kjernar, atomære operasjonar eller innpakka futures.

## Bruk

Dømet nedanfor svarar til `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Døme på distribuering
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

// Hent innlogga bruker éin gong per batch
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

// Døme på forretningsfeil
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Forretningsfunksjon: `?` fører ekstraktorstatusen vidare til `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Spele tilbake ein UTF-8-parameter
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

`Extract::from_ctx` returnerer crate si `Result`, medan `Ctx::extract` returnerer `StatusErr`. Omformingane på begge stader gjer at forretningsfunksjonar, uansett om dei returnerer `Result<T>` eller `Result<T, BizErr>`, kan bruke `?` for å føre feila direkte vidare.

## Interfett

- `RpcHandler`: `writes_head` og `call`, implementert av generert kode for distribuering av kvar funksjonsgruppe.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementerer `Handler`, kan festast direkte til `Router::put`, og det kan leggjast ytterlegare mellomvarelag over.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` og `Ext`: Kontrakt for eigne ekstraktorar og innpakningstypar for forretningsfunksjonar.
- `SetHeader`: Legg til responshovud og overskriv statuskode. `SetCookie`: Legg til Cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, sender `StreamItem`-rammer.
- `State`, `ApiErr`, `StatusErr`, `Result`: Statuskode, feilcontainer, ekstraktorstatus og alias for resultat.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` og `decode_frame_li`: Koding og dekoding av responsrammar, der `FrameRef` lånar kjeldebufferten utan kopiering.
- `CallLi` og `RpcCfg`: Førespurnadsbatchar og grenser for tal, lengd og det opphavlege førespurnadsinnhaldet.
