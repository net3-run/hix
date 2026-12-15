# hio_api_core

Bygd på hio-enkeltkjern-runtime og den strømbaserte batch RPC-kjernen frå [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), over [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Ei enkelt PUT-forespørsel ber med seg ein batch med icode-kodede kall. Tjeneren utfører samstundes alle underkalla på kjernen som tok imot tilknytinga og skriv resultata inn i ein eksplisitt ramma svarestrom i fullføringsrekkefølgje; individuelle kall kan òg kontinuerleg sende data. Når batchen inneheld kall som skriv svarhåudar, vert håudane haldne til den siste håudskrīvande kallet er fullført, deretter sendt saman.

## Nokre hovudfunksjonar

- Førespørselsbruket er `CallLi`; paralelle lister gir høvesvis kallrekkefølgjenummer, funksjons-ID og icode-koda inngangsargument; under dekoding, valider at lengdene deira samsvarer, at kallrekkefølgjenummera er nullfrie og unike, og at batch-talet og byte-grensa blir respektert; ein førespørselsbrukt som overstiger grensa vert avvist før kolonnebasert dekoding allokerer minne.
- Svarestromen bruker eksplisitt ramming innan i den HTTP-deldde brukta: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; kallrekkefølgjenummera startar på 1, med 0 reservert for batch-nivå protokollfeil; parsing er ikkje avhengig av pakkegrenser i transportlaget; variabel-lengde heiltal bruker kompakt LEB128, og ikkje-minimal kodingar som overstiger heiltal-breidda eller brukar overflødige byte vert avvist som protokollfeil.
- Rammeanalysering låner svarebufren direkte utan å kopiere lastar, noko som gjer at kallarar kan lese ramar i ankomstrekkefølgje. Ved ein dekodingsfeil vert peikaren til kallararen ikkje framover flytta.
- Statuskode dekkjar suksess, strøminngå, strømslutt, næringsfeil, verifiseringskode, ikkje-autentisert, ikkje-autorisert, hastigheitsbegrensa, funksjon ikkje funne, ugyldig inngang, batch-grensa overstige, intern feil, og mellomlager-feil.
- Feilmodellen skil rammeverk-status frå sterkt typa næringsfeil. Næringsfeil kan bli automatskilt med `?`; statuskodar kan returnerast nakne eller med ein koda last. Status returnert av ekstraktarar kan òg skiftast over til kva som helst næringsfeil-type.
- Samtidige delkall innanfor same batch deler forespørselskonteksten. Eigne ekstraktorar blir bustra etter type: når fleire delkall ekstraherer same type samstundes, blir `from_ctx` køyrt berre éin gong, medan dei andre ventar på å bruke resultatet på nytt. Feil blir òg delte; dersom ekstraheringsoppgåva blir avbroten, får dei som ventar, feilen i staden for å sitje fast på ubestemt tid.
- `Ctx::attr` gjer forespørselsattributt montera av mellomvare tilgjengelege, slik at eksterne `Extract`-implementeringar kan lese dei utan at kjernen treng å kjenne til forretningsfelt. Einingssmuler, verifikasjonskodar og IP-adresser til stolelege klientar blir stilte til rådvelde av høvesvis [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) og [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Sperringa for skriving av hovud blir markert ved kompilering ut frå signatur: dersom batchen ikkje inneheld nokon kall som skriv hovud, blir responshovuda sende med ein gong. Dersom han gjer det, blir alle delkall først køyrde samstundes, resultatrammer frå vanlege kall blir haldne tilbake, og når det siste kallet som skriv hovud er ferdig, blir hovuda slått saman og sende i eitt oppgjer. Sperringa blir løyst ved `Drop` for kallsendingaren, så hovuda blir likevel sende sjølv om eit hovudskrivkall panikker eller blir avbroten.
- Eit kall blir lukka etter avslutningsrama si; seinare dupliserte sendingar blir ignorerte.
- Strømegrensesnittet på tenarsida sender kontinuerleg oppføringar via `StreamTx`; når ein klientfrakobling lukkar den underliggjande kanalen, returnerer sendinga straks ein feil, slik at forretningsoppgåva kan avsluttast.
- All tilstand bruker `Rc`, `Cell` og `RefCell`; det blir ikkje innført lås mellom kjernar, atomære operasjonar eller innkassa framtider.

## Bruk

Dømet nedanfor svarar til `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Visar dispatcharen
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

// Hentar inn den innlogga brukaren éin gong per batch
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

// Syner forretningsfeil
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Forretningsfunksjon: `?` fører ekstraktorstatus vidare til `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Speglar tilbake ein UTF-8-parameter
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

`Extract::from_ctx` returnerer resultatet frå crate-en; `Ctx::extract` returnerer `StatusErr`. Begge omformingane gjer at ein forretningsfunksjon kan bruke `?` til å føre feil vidare direkte, uansett om ho returnerer `Result<T>` eller `Result<T, BizErr>`.

## Grensesnitt

- `RpcHandler`: `writes_head` og `call`; generert kode implementerer distribusjon for kvar funksjonsgruppe.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementerer `Handler` og kan monterast direkte på `Router::put` med ytterlegare middleware-lag stabla ovanå.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` og `Ext`: kontrakten for eiga definerte ekstraktorar og ein innpakningstype for forretningsfunksjonar.
- `SetHeader`: legg til svarhovud og overskriv statuskoden. `SetCookie`: legg til ein informasjonskapsel.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, som sender ein `StreamItem`-ramme.
- `State`, `ApiErr`, `StatusErr`, `Result`: statuskodar, feilbelegg, ekstraktorstatus og resultataliasar.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` og `decode_frame_li`: koding/dekoding av svarrammer, der `FrameRef` lånar kjeldebufferen utan kopiering.
- `CallLi` og `RpcCfg`: batch med forespurnader med grenser for talet på kall, lengd og storleiken på den rå forespurnadsbodyen.
