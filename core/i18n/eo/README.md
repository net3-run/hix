# hio_api_core

Konstruita sur la unukerna rultempo de hio kaj la stria amasa RPC-kerelo de [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), supre de [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Unuopa PUT-peto portas amason de per icode koditaj alvokoj. La servilo samtempe plenumas ĉiujn subalvokojn sur la kerno, kiu akceptis la konekton, kaj skribas la rezultojn en eksplicite kadritan respondfluon laŭ la ordo de kompletigo; individuaj alvokoj ankaŭ povas senĉese puŝi datumojn. Kiam la amaso enhavas alvokojn, kiuj skribas respondajn kapojn, la kapoj estas retenataj ĝis la lasta kaposkriba alvoko finiĝas, kaj poste sendataj kune.

## Ĉefaj Trajtoj

- La korpo de la peto estas `CallLi`; paralelaj listoj respektive provizas la sinsekvon de la alvokoj, la funkciajn ID-ojn kaj la per icode koditajn enirajn argumentojn; dum la malkodado, kontrolu, ke iliaj longoj kongruas, ke la sinsekvaj numeroj de la alvokoj estas nenulaj kaj unuopaj, kaj ke la amasa nombro kaj la bajta limo estas respektataj; superliman petokorpon oni rifuzas antaŭ ol la kolumna malkodado asignas memoron.
- La respondfluo uzas eksplicitan kadrigadon ene de la fragmentita korpo de HTTP: `[uvarint alvoko_id][u8 stato][uvarint pezo_len][pezo_bajtoj]`; la sinsekvaj numeroj de alvokoj komenciĝas ĉe 1, kun 0 rezervita por protokoleraroj je la amasa nivelo; la analizo ne dependas de la paketaj limoj de la transporta tavolo; variolengaj entjeroj uzas kompaktan LEB128, kaj neminimumaj enkodoj, kiuj superas la entjeran larĝecon aŭ uzas redundajn bajtojn, estas rifuzataj kiel protokoleraroj.
- La kadranalizo rekte pruntas la respondan buferon sen kopii la pezojn, permesante al la alvokantoj legi la kadrojn laŭ la alvena ordo. Ĉe malkoda fiasko la kursoro de la alvokanto ne estas antaŭenigata.
- La statokodoj ampleksas sukceson, striban eniron, finon de stribado, komercan eraron, kontrolkodon, neaŭtentigitecon, neaŭtorizitecon, rapideclimitecon, ne trovitan funkcion, malvalidan eniron, superitan amasan limon, internan eraron kaj mezaĵaran eraron.
- La erarmodelo distingas la kadratan staton de la forte tipitaj komercaj eraroj. Komercaj eraroj povas esti aŭtomate konvertataj per `?`; statokodoj povas esti redonataj sen pezilo aŭ porti koditan pezilon. Stato redonita de eltiriloj ankaŭ povas esti konvertata en ajnan tipon de komerca eraro.
- Samtempe farataj subvokoj en la sama grupo dividas la petkontekston. Propriaj eltiriloj estas kaŝmemorataj laŭ tipo: kiam pluraj subvokoj samtempe eltiras la saman tipon, `from_ctx` estas plenumata nur unufoje kaj la ceteraj atendas por reuzi la rezulton. Malsukcesoj ankaŭ estas kundividataj; se la eltira tasko estas nuligita, la atendantoj ricevas la eraron anstataŭ resti senfine blokitaj.
- `Ctx::attr` montras la petajn atributojn instalitajn de mezaĵaro, do eksteraj implementoj de `Extract` povas legi ilin sen ke la kerno devus scii pri iuj komercaj kampoj. Aparataj kukeroj, kontrolkodoj kaj fidindaj klientaj IP-adresoj estas provizataj respektive de [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) kaj [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- La baro por skribado de kaponoj estas markata dum kompilado laŭ la subskribo: se la grupo ne enhavas vokojn skribantajn kaponojn, la respondaj kaponoj estas sendataj tuj. Se ĝi enhavas tiajn, ĉiuj subvokoj unue estas plenumataj samtempe, la rezultaj kadroj de ordinaraj vokoj estas retenataj, kaj kiam la lasta voko skribanta kaponojn finiĝas, la kaponoj estas kunfandataj kaj liberigataj en unu momento. La baro estas solvata per la `Drop` de la sendanto de la voko, do la kaponoj estas liberigataj eĉ se voko skribanta kaponojn panikas aŭ estas nuligita.
- Voko estas fermita post ĝia finita kadro; postaj duobla sendoj estas ignorataj.
- La serverflanka fluinterfaco senĉese sendas enirojn per `StreamTx`; kiam klienta malkonekto fermas la suban kanalon, la sendado tuj redonas eraron, permesante al la komerca tasko eliri.
- Ĉiuj statoj uzas `Rc`, `Cell` kaj `RefCell`; nenaj interkernaj blokoj, atomaj operacioj aŭ skatolitaj estontecoj estas enkondukitaj.

## Uzado

La jena ekzemplo kongruas kun `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Montras la dissendilon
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

// Ekstraktas la ensalutintan uzanton unufoje por ĉiu partio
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

// Montras negocajn erarojn
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Negoca funkcio: `?` disvastigas la staton de la ekstraktoro al `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Reesendas UTF-8-parametron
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

`Extract::from_ctx` redonas la `Result`-on de la kratejo; `Ctx::extract` redonas `StatusErr`. Ambaŭ konvertoj permesas al negoca funkcio uzi `?` por rekte disvastigi erarojn, ĉu ĝi redonas `Result<T>` aŭ `Result<T, BizErr>`.

## Interfacoj

- `RpcHandler`: `writes_head` kaj `call`; generita kodo efektivigas dispaĉon por ĉiu funkcigrupo.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; efektivigas `Handler` kaj povas esti rekte montita sur `Router::put` kun pliaj mezaĵaj tavoloj apudigitaj supre.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` kaj `Ext`: la kontrakto por propraj ekstraktoroj kaj envolva tipo por negocaj funkcioj.
- `SetHeader`: aldonas respondajn kapon kaj superverŝas la statuskodon. `SetCookie`: aldonas kukon.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, kiu sendas `StreamItem`-kadron.
- `State`, `ApiErr`, `StatusErr`, `Result`: statuskodoj, erarportiloj, stato de la ekstraktoro kaj rezultaj aliasoj.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` kaj `decode_frame_li`: kodado/malkodado de respondaj kadroj, kie `FrameRef` pruntedonas la fontan buferon sen kopio.
- `CallLi` kaj `RpcCfg`: petpartio kun limoj por nombro de alvokoj, longo kaj grandeco de la kruda petokorpo.
