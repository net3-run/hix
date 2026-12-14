# hio_api_core

Cregyn RPC prosesu llif a phoced ar sail rhithredwr un-gryfol hio a [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), wedi'i adeiladu ar ben [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Mae pob cais PUT yn cludo set o alwadau wedi'u codio mewn icode. Ar y gronyn sy'n derbyn y cysylltiad, gweithredir yr holl is-alwadau ar y cyd, ac ysgrifennir y canlyniadau yn y llif ymateb wedi'i fframio'n amlwg yn ôl eu trefl cwblhau; gall un alwad hefyd barhau i anfon data. Os yw'r poced yn cynnwys alwadau sy'n ysgrifennu penodau ymateb, bydd y penodau ymateb yn aros nes bod yr alwad ysgrifennu benodau olaf wedi gorffen cyn eu hanfon i gyd ar unwaith.

## Prif nodweddion

- Mae corff y cais yn `CallLi`; mae'r rhestru cyfochrog yn nodi rhif cyfres yr alwad, rhif y ffwythiant a'r mewnbwn wedi'i godio mewn icode. Wrth ddehongli, gwirir bod y hydion yn cyfateb, bod rhifau cyfres yr alwadau'n wahanol i 0 ac heb ailadrodd, a bod nifer y pocedi a'r terfyn baitiau'n cael eu cadw; gwrthodir corff cais sy'n torri'r terfyn cyn neilltuo cof wrth ddehongli'n golofnol.
- Mae'r llif ymateb yn defnyddio fframiau amlwg `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` o fewn rhaniad blociau HTTP; mae rhifau cyfres yr alwadau'n dechrau o 1, ac mae 0 yn cael ei gadw ar gyfer camgymeriadau protocol ar lefel y poced; nid yw'r dehongliad yn dibynnu ar ymylon torri'r haen drosglwyddo; defnyddir LEB128 cywasgedig ar gyfer cyfanrifau hyd-newidiol, a gwrthodir fel camgymeriad protocol unrhyw godiad nad yw'n fwyaf cyfaint, sy'n torri eangder y cyfanrif neu'n defnyddio byciau gormodol.
- Mae dehongli fframiau yn pwynnu'r bonws ymateb yn uniongyrchol heb gopïo'r llwyth, a gall y galwr ddarllen pob ffram wrth iddynt ddod yn ôl eu trefl cyrraedd; os methu'r dehongliad, ni symudir cwrl y galwr.
- Mae'r codau statws yn cwmpasu llwyddiant, eitemau llif, diwedd llif, camgymeriadau busnes, codau dilysu, heb fewngofnodi, diffyg awdurdod, cyfyngiad cyflymder, ffwythiant heb fod, camgymeriad mewnbwn, poced yn torri'r terfyn, camgymeriad mewnol a chamgymeriad meddalwedd ganolradd.
- Mae'r model camgymeriad yn gwahaniaethu rhwng statws y fframwaith a chamgymeriadau busnes â math cryf; gellir troi camgymeriadau busnes yn awtomatig â `?`, a gall codau statws gael eu dychwelyd yn noeth neu ddod â llwyth wedi'i godio; gellir hefyd droi'r statws a ddychwelir gan yr echdynnydd i unrhyw fath o gamgymeriad busnes.
- Mae is-alwadau cyfochrog yn yr un poced yn rhannu'r cyd-destun cais. Mae echdynnyddion addasol yn storio canlyniadau yn y cwc yn ôl math; pan fydd sawl is-alwad yn echdynnu'r un math ar yr un pryd, dim ond unwaith y gweithredir `from_ctx`, ac mae'r lleill yn aros ac yn ail-ddefnyddio'r canlyniad; mae'r un peth yn digwydd os methu, ac pan ganslir tasg echdynnu, mae'r rhai sy'n aros yn derbyn y camgymeriad yn hytrach na pharhau i fod yn rhwystredig.
- Mae `Ctx::attr` yn datgelu priodweddau'r cais a osodwyd gan y meddalwedd ganolradd, ac mae gweithrediadau `Extract` allanol yn darllen y priodweddau hynny; nid oes angen i'r cregyn adnabod unrhyw feysydd busnes. Mae cwcis dyfeisiau, codau dilysu ac IPau cleientiaid dibynadwy ar gael yn [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) a [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) yn y drefn honno.
- Mae'r rhwystr ysgrifennu benodau wedi'i farcio gan lofnod ar adeg y compiliad: os nad yw'r poced yn cynnwys alwadau ysgrifennu benodau, anfonir y penodau ymateb ar unwaith; os ydynt yn cynnwys alwadau o'r fath, gweithredir yr holl is-alwadau ar y cyd gyntaf, caiff fframiau canlyniadau alwadau arferol eu storio dros dro, ac pan fydd yr alwad ysgrifennu benodau olaf yn gorffen, cyfunir y penodau ymateb a'u rhyddhau i gyd ar unwaith. Mae `Drop` yr anfonwr alwadau yn cwblhau'r rhwystr; hyd yn oed os yw alwad ysgrifennu benodau'n panio neu'n cael ei chael ei chanelu, gellir dal i ryddhau'r penodau ymateb.
- Caiff yr alwad ei chau ar ôl y ffram terfynu, ac mae anfon ychwanegol wedyn yn cael ei anwybyddu.
- Mae rhyngwyneb llif y gweinyddwr yn anfon eitemau'n barhaus drwy `StreamTx`; pan fydd y cleient yn torri a'r sianel isod yn cau, mae'r anfon yn dychwelyd camgymeriad ar unwaith, a gall y tasg fusnes ymadael.
- Mae pob statws yn defnyddio `Rc`, `Cell` a `RefCell`, heb gyflwyno cloeon rhwng gronynnau, gweithrediadau atomig na future wedi'i becynnu.

## Defnydd

Mae'r enghraifft isod yn cyfateb i `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Arddangos y dosbarthwr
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

// Echdynnu'r defnyddiwr sydd wedi mewngofnodi unwaith ym mhob poced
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

// Arddangos camgymeriadau busnes
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Ffwythiant busnes: mae `?` yn trosglwyddo statws yr echdynnydd i `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Ailadroddo un paramedr UTF-8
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

Mae `Extract::from_ctx` yn dychwelyd `Result` y crate, tra bod `Ctx::extract` yn dychwelyd `StatusErr`; mae'r ddau drawsnewidiad yn galluogi ffwythiannau busnes, pa un ai ydynt yn dychwelyd `Result<T>` neu `Result<T, BizErr>`, i ddefnyddio `?` yn uniongyrchol i drosglwyddo'r canlyniad.

## Rhyngwynebau

- `RpcHandler`: `writes_head` a `call`; mae'r cod a gynhyrchir yn gweithredu dosbarthu pob set o ffwythiannau.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; mae'n gweithredu `Handler`, yn cael ei hongian yn uniongyrchol ar `Router::put`, a gellir ychwanegu haenau meddalwedd ganolradd ychwanegol.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` a `Ext`: contract echdynnyddion addasol a mathau pecynnu ar gyfer ffwythiannau busnes.
- `SetHeader`: ychwanegu penodau ymateb a throsi cod statws. `SetCookie`: ychwanegu cwcis.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, i anfon ffram `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: codau statws, casgliadau camgymeriad, statws echdynnydd a chyfystyron canlyniad.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` a `decode_frame_li`: codio a dehongli fframiau ymateb; mae `FrameRef` yn pwynnu'r bonws gwreiddiol heb gopïo.
- `CallLi` a `RpcCfg`: poced y cais, nifer, hyd, a'r terfyn ar gorff y cais gwreiddiol.
