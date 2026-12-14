# hio_api_core

La RPC-kerno por flua amasprilaborado, bazita sur la unukerna tempaĵo hio kaj [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), konstruita sur [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Unuopa PUT-peto portas amason de vokoj koditaj per icode. La servilo samtempe plenumas ĉiujn subvokojn sur la kerno, kiu akceptis la konekton, kaj skribas la rezultojn laŭ la finofina ordo en eksplicite kadrigitan respondfluon; unuopa voko ankaŭ povas senĉese puŝi datumojn. Se la amaso enhavas vokojn por skribi respondajn kapon, la responda kapo estas sendita kune nur post la fino de la lasta tia voko.

## Ĉefaj trajtoj

- La petokorpo estas `CallLi`; la paralela listo aparte indikas la vokosekvon, funkcian numeron kaj la enirajn parametrojn koditajn per icode. Dum malkodado oni kontrolas, ke la longo kongruas, ke la vokosekvaj numeroj estas ne-nulaj kaj senripetaj, kaj ke la amasa nombro kaj la bajta supro ne estas superataj; petokorpoj, kiuj superas tiujn limojn, estas rifuzataj antaŭ ol la kolumna malkodado asignas memoron.
- La responda fluo en la HTTP-bloka korpo uzas eksplicitajn kadrojn `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; la vokosekvaj numeroj komenciĝas ĉe 1, kaj 0 estas rezervita por protokoleraroj je amasa nivelo. La analizo ne dependas de la dividaĵaj limoj de la transporta tavolo. Varilongaj entjeroj uzas kompaktan LEB128; kodadoj, kiuj superas la entjeran larĝon aŭ uzas superfluajn batojn, estas rifuzataj kiel protokoleraroj.
- La kadra analizo rekte pruntas la respondan buferon sen kopii la pezaĵon, kaj la vokanto povas legi kadrojn unu post alia laŭ ilia alveno; se malkodado malsukcesas, la kursoro de la vokanto ne estas movata.
- La statokodoj ampleksas sukceson, fluajn elementojn, finon de fluo, komercajn erarojn, kontrolkodon, nealogitecon, mankon de rajtoj, limigon, neekzistantan funkcion, erarajn enirajn parametrojn, amasan superlimon, internajn erarojn kaj erarojn de meztavoloj.
- La erara modelo distigas inter kadraj statoj kaj forte tipe difinitaj komercaj eraroj; komercaj eraroj povas esti aŭtomate konvertitaj per `?`, kaj statokodoj povas esti resendataj senŝate aŭ kun kodita pezaĵo. Ankaŭ la stato resendita de eltirilo povas esti konvertita en ajnan komercan erartipon.
- Samamasaj samtempaj subvokoj dividas la petokontekston. Personigitaj eltiriloj estas buferitaj laŭ tipo; kiam pluraj subvokoj samtempe eltiras la saman tipon, nur unu `from_ctx` estas plenumata, kaj la ceteraj atendas kaj reuzas la rezulton; ankaŭ malsukceso estas reuzata, kaj kiam eltira tasko estas nuligita, la atendantoj ricevas eraron anstataŭ resti senfine suspenditaj.
- `Ctx::attr` malkaŝas la petajn atributojn alŝutitajn de meztavoloj, por ke eksteraj implementoj de `Extract` povu legi ilin, kaj la kerno ne bezonas koni iujn ajn komercajn kampojn. Aparataj kukeroj, kontrolkodoj kaj fidindaj IP-adresoj de klientoj troviĝas respektive en [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) kaj [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- La barilo por skribo de kapon estas markita per kompilaĵa subskribo: se la amaso ne enhavas skrib-kapajn vokojn, la responda kapo estas sendita tuj; se ĝi enhavas tiajn vokojn, ĉiuj subvokoj estas unue plenumataj samtempe, la rezultaj kadroj de ordinaraj vokoj estas provizore konservataj, kaj kiam la lasta skrib-kapa voko finiĝas, la responda kapo estas kunmetita kaj sendita en unu fojo. La barilon likvidas la `Drop`-metodo de la sendanto de voko; eĉ se skrib-kapa voko panikas aŭ estas nuligita, la responda kapo ankoraŭ estas sendata.
- La voko estas fermita post la ĉesiga kadro, kaj postaj ripetaj sendoj estas ignorataj.
- La flua interfaĉo de la servilo senĉese sendas elementojn per `StreamTx`; kiam la kliento malkonektas kaj la suba kanalo fermentiĝas, la sendado tuj redonas eraron, kaj la komerca tasko povas eliri.
- Ĉiuj statoj uzas `Rc`, `Cell` kaj `RefCell`, sen enkonduki interkernajn ŝlosilojn, atomajn operaciojn aŭ pakitajn future-ojn.

## Uzo

La jena ekzemplo kongruas al `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstrado de distribuilo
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

// Unufoje eltiri la ensalutintan uzanton por ĉiu amaso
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

// Demonstrado de komerca eraro
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Komerca funkcio: `?` trapasigas la staton de la eltirilo al `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Reesendi unu UTF-8-parametron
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

`Extract::from_ctx` redonas la `Result` de la kratejo, dum `Ctx::extract` redonas `StatusErr`; tiuj du konvertoj ebligas, ke komercaj funkcioj — ĉu ili redonas `Result<T>` aŭ `Result<T, BizErr>` — povu rekte uzi `?` por trapasi la eraron.

## Interfaĉoj

- `RpcHandler`: `writes_head` kaj `call`; generita kodo efektivigas la distribuadon por ĉiu grupo de funkcioj.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; efektivigas `Handler` kaj povas esti rekte alŝutita al `Router::put`, kun pliaj meztavolaj tavoloj aldonitaj poste.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` kaj `Ext`: kontrakto por personigitaj eltiriloj kaj envolva tipo por komercaj funkcioj.
- `SetHeader`: aldonas respondajn kapon kaj supermetas statokodon. `SetCookie`: aldonas kukeron.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, sendas kadron de tipo `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: statokodo, erara enhavilo, stato de eltirilo kaj aliaso por rezulto.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` kaj `decode_frame_li`: kodado kaj malkodado de respondaj kadroj; `FrameRef` pruntas la fontan buferon sen kopiado.
- `CallLi` kaj `RpcCfg`: petamaso kaj limoj por nombro, longo kaj la origina petokorpo.
