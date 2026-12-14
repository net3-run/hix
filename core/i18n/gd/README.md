# hio_api_core

Cridhe RPC pròiseasaidh-bhataiche sruthach stèidhichte air run-time aon-chridhe hio agus [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), air a thogail os cionn [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Tha gach iarratas PUT a' giùlan bhatach de ghairmean air an còdachadh le icode. Bidh an frithealaiche a' cur a h-uile fo-ghairm an sàs aig an aon àm air a' chridhe a ghabhas a' cheangal, agus a' sgrìobhadh nan toraidhean ann an sreath fhreagairt le frèamachadh soilleir a rèir òrdugh chrìochnaidh; faodaidh gairm aon-ghnìomhach dàta a phutadh gu leantainneach cuideachd. Nuair a tha gairm a sgrìobhas ceann fhreagairt am broinn a' bhataich, thèid an ceann fhreagairt a chumail gus an crìochnaich an gairm sgrìobhaidh-ceann mu dheireadh, an uair sin thèid a chur a-mach uile còmhla.

## Prìomh fheartan

- Is e `CallLi` susbaint an iarratas; tha an liosta co-shìnte a' toirt seachad àireamh an gairm, àireamh a' ghnìomha agus paramadairean a-steach air an còdachadh le icode. Nuair a thèid an de-chòdachadh, thèid dearbhadh gu bheil na fad co-ionann, gun a bhith àireamh gairm 0 no dùbailte, agus gun a bhith os cionn uachdar a' bhataich no nan bìosan; tèid susbaint iarrtais a bhios os cionn nan crìochan a dhiùltadh mus tèid cuimhne a roinn airson de-chòdachadh colbh.
- Cleachdaidh sreath fhreagairt structar frèamachaidh soilleir `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` taobh a-staigh bloigean HTTP; tòisichidh àireamhan nan gairmean aig 1, agus tha 0 air a ghlèidheadh airson mhearachdan pròtacail aig ìre a' bhataich; chan eil an de-phàrsachadh an urra ri crìochan pacaideadh an t-sreath-tionndaidh; cleachdar LEB128 dlùth airson shlànu-àireamhan le fad-atharrachaidh, agus tèid còdachaidhean nach eil a' freagairt leud an t-slànu-àireimh no a bhios a' cleachdadh bhìosan neo-riatanach a dhiùltadh mar mhearachdan pròtacail.
- Bidh de-phàrsachadh nan frèamaichean a' gabhail buar an bhufair fhreagairt gu dìreach, gun an luchd-obrach a chopaigeadh; faodaidh an neach-gairm na frèamaichean a leughadh aon às dèidh a chèile a rèir òrdugh ruigsinneachd; mura tèid an de-chòdachadh gu soirbheachail, cha tèid clàr-amais an neach-gairm a ghluasad.
- Tha na còdan-staid a' còmhdach soirbheachas, earrann sruthach, deireadh srutha, mearachd ghnìomhachais, dearbhadh, gun logadh a-steach, gun chead, cuingealachadh reata, gnìomh nach eil ann, mearachd paramadairean a-steach, batach os cionn crìoche, mearachd bhroinn agus mearachd meadhan-bathair.
- Tha modal na mearachd a' dèanamh eadar-dhealachadh eadar staid a' fhrèim agus mearachdan gnìomhachais làidir-taibhseil; faodar mearachdan gnìomhachais a thionndadh gu fèin-obrachail le `?`, agus faodar còdan-staid a thilleadh air an làimh no le luchd-obrach air an còdachadh; faodar staid a thilleas an t-susbaint-ghairm a thionndadh cuideachd gu seòrsa mearachd gnìomhachais sam bith.
- Tha na fo-ghairmean co-shìnte am broinn an aon bhataich a' co-roinn co-theacsa an iarratas. Thèid extractors gnàthaichte a ghlaodh a rèir seòrsa; nuair a bhios grunn fho-ghairmean a' dèanamh extraction den aon seòrsa aig an aon àm, thèid `from_ctx` a chur an gnìomh aon turas a-mhàin, agus feuchaidh an còrr ris an toradh ath-chleachdadh; thèid an aon rud a dhèanamh ma thèid e mì-fhulangach, agus ma chuirear stad air obair an extractor, gheibh na feutairean mearachd seach cumail nan suidhe gu bràth.
- Tha `Ctx::attr` a' nochdadh feartan iarrtais a chaidh a chleachdadh leis na meadhan-bhathair; faodaidh coileanaidhean `Extract` taobh a-muigh na feartan sin a leughadh, gun fheum airson a' chridhe eòlas sam bith a bhith aige air fiùilichean gnìomhachais. Tha Cookie inneil, dearbhadh agus IP neach-cleachdaidh earbsach air an cur an sàs ann an [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) agus [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) fa leth.
- Tha barricade nan ceann-sgrìobhaidh air a chomharrachadh le comharra aig àm compailidh: mura h-eil gairm a sgrìobhas ceann am broinn a' bhataich, thèid an ceann fhreagairt a chur a-mach sa bhad; ma tha gairm den leithid ann, thèid a h-uile fo-ghairm a chur an sàs aig an aon àm an toiseach, thèid frèamaichean toraidh nan gairmean àbhaisteach a chumail an dàrna taobh, agus nuair a thig an gairm sgrìobhaidh-ceann mu dheireadh gu crìch, thèid na ceann-freagairt aonachadh agus an cur a-mach uile còmhla. Thèid an barricade a choileanadh le `Drop` an neach-sgaoilidh gairm; fiù 's ma thèid panic a dhèanamh air gairm sgrìobhaidh-ceann no ma chuirear stad oirre, thèid an ceann fhreagairt a chur a-mach fhathast.
- Thèid an gairm a dhùnadh às dèidh a' fhrèam crìochnachaidh; thèid seallaidhean dùbailte às dèidh sin a leigeil seachad.
- Bidh eadar-aghaidh sruthach an fhrithealaiche a' cur earrannan a-mach gu leantainneach tro `StreamTx`; nuair a bhrisidh an neach-ceannach a' cheangal agus a dhùinidh an t-sianal bunaiteach, thèid mearachd a thilleadh sa bhad, agus faodaidh obair a' ghnìomhachais falbh.
- Cleachdar `Rc`, `Cell` agus `RefCell` airson a h-uile staid; chan eil glacadh eadar-chridhe, obrachaidhean atamach no future bogsaichte air an toirt a-steach.

## Cleachdadh

Tha an eisimpleir a leanas a' freagairt ri `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Deuchainn air an sgaoileadair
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

// Dèan extraction air an neach-cleachdaidh logaichte aon turas gach batach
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

// Deuchainn air mearachd gnìomhachais
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Gnìomh gnìomhachais: gluaisidh `?` staid an extractor gu `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Ath-ghabhail paramadair UTF-8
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

Thilleas `Extract::from_ctx` `Result` a' chrate, agus thilleas `Ctx::extract` `StatusErr`; leigidh an dà thionndadh seo le gnìomhan gnìomhachais, ge bith an till iad `Result<T>` no `Result<T, BizErr>`, `?` a chleachdadh gus an mearachd a ghluasad air adhart.

## Eadar-aghaidhean

- `RpcHandler`: `writes_head` agus `call`; thèid sgaoileadh gach buidheann de ghnìomhan a choileanadh le còd a chaidh a ghineadh.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; coileanaidh e `Handler`, agus faodar a chur gu dìreach ri `Router::put`, le sreathan meadhan-bathair a' leantainn air adhart.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` agus `Ext`: cùmhnant extractors gnàthaichte agus seòrsaichean còmhdach airson gnìomhan gnìomhachais.
- `SetHeader`: cuir ceann fhreagairt ris agus sgrìobh thairis air a' chòd-staid. `SetCookie`: cuir Cookie ris.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, gus frèam `StreamItem` a chur.
- `State`, `ApiErr`, `StatusErr`, `Result`: còdan-staid, luchd-obrach mearachd, staid an extractor agus ainmean-altail airson toraidhean.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` agus `decode_frame_li`: còdachadh is de-chòdachadh frèamaichean freagairt; tha `FrameRef` a' gabhail seilbh air a' bhufer thùsail gun chopaigeadh.
- `CallLi` agus `RpcCfg`: bataichean iarrtais agus crìochan airson àireamh, fad agus susbaint thùsail an iarratas.
