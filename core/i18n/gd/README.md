# hio_api_core

Air a thogail air a' run-time aon-chridhe hio agus air cnàimh RPC bhaidse sruthach bho [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), os cionn [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Tha aon iarrtas PUT a' giùlan bhaidse de ghairmean a chaidh an còdachadh le icode. Bidh an frithealaiche a' cur a h-uile fo-ghairm an gnìomh aig an aon àm air a' chridhe a ghabh ris a' cheangal, agus a' sgrìobhadh nan toraidhean a-steach do shruth freagairt le frèam soilleir ann an òrdugh crìochnachaidh; faodaidh gairmean fa leth dàta a phutadh gu leantainneach cuideachd. Ma tha gairmean ann am baidse a sgrìobhas ceann-riaghailtean freagairt, cumaidh e na ceann-riaghailtean gus am crìochnaich an gairm mu dheireadh a sgrìobh ceann-riaghailtean, an uair sin cuiridh e iad uile còmhla.

## Prìomh Fheartan

- Tha bodhaig an iarrtais mar `CallLi`; tha liostaichean co-shìnte a' toirt seachad, fa leth, àireamh sreath a' ghairm, ID an ghnìomh, agus argamaidean a-steach a chaidh an còdachadh le icode; rè de-chòdachadh, dearbhaich gu bheil na fad aca co-ionann, gu bheil àireamhan sreath nan gairmean neo-neoni agus gun ath-aithris, agus gu bheil cunntas a' bhaidse agus crìoch nan bait gan cur an gnìomh; tèid bodhaig iarrtais a tha thairis air a' chrìoch a dhiùltadh mus tèid cuimhne a sgaoileadh airson de-chòdachadh cholbhach.
- Tha an sruth freagairt a' cleachdadh frèamadh soilleir taobh a-staigh bodhaig chunked HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; bidh àireamhan sreath nan gairmean a' tòiseachadh aig 1, le 0 air a ghlèidheadh airson mearachdan pròtacail aig ìre a' bhaidse; chan eil an de-chòdachadh an urra ri crìochan phacaidan aig ìre an t-siostam còmhdhail; cleachdaidh àireamhan slàna fhad-atharraichte LEB128 dlùth, agus tèid còdachaidhean neo-ìos-ghoireasach a tha a' dol thairis air leud an àireimh slàna no a' cleachdadh baitean a bharrachd a dhiùltadh mar mhearachdan pròtacail.
- Tha de-chòdachadh frèam a' gabhail a' bhùfair freagairt gu dìreach gun na pàighidhean a chopaigeadh, a' leigeach do luchd-gairm frèaman a leughadh ann an òrdugh an ruigeadh. Ma thachras fàilligeadh de-chòdachaidh, cha tèid cursor an neach-gairm a ghluasad air adhart.
- Tha còdaichean-staid a' còmhdach soirbheachas, a' tòiseachadh sruthaidh, deireadh sruthaidh, mearachd ghnìomhachais, còd dearbhaidh, neo-earbsach, gun ùghdarras, cuibhrichte a rèir ìre, gnìomh nach deach a lorg, inntrigeadh mì-iomchaidh, crìoch a' bhaidse air a sàrachadh, mearachd a-staigh, agus mearachd meadhan-bathair.
- Tha modal na mearachd a' dèanamh eadar-dhealachadh eadar staid a' fhrèam agus mearachdan gnìomhachais le seòrsa làidir. Faodar mearachdan gnìomhachais a thionndadh gu fèin-obrachail le `?`; faodar còdaichean-staid a thilleadh mar-thà no le pàighidh chòdaichte a thoirt leotha. Faodar staid a thilleas bho tharraingearan a thionndadh cuideachd gu seòrsa mearachd gnìomhachais sam bith.
- Tha fo-ghairmean co-shioncronach taobh a-staigh an aon bhaidse a' roinn co-theacsa an iarrtais. Thèid aonadan-sgoltadh gnàthaichte a chachadh a rèir seòrsa: nuair a sgoltas grunn fho-ghairmean an aon seòrsa aig an aon àm, cha ruith `from_ctx` ach aon turas agus feuchaidh an còrr ri toradh an aonad a chleachdadh a-rithist. Thèid fàilligidhean a roinn san aon dòigh; ma chuirear stad air a' ghnìomh sgoltaidh, gheibh an fheadhainn a tha a' feitheamh an mearachd seach fuireach an sàs gu neo-chrìochnach.
- Tha `Ctx::attr` a' nochdadh feartan an iarrtais a chuir am middleware ris, agus mar sin faodaidh co-dhùnaidhean `Extract` taobh a-muigh an leughadh gun a bhith a' feumachdainn don chridhe fios a bhith aige air raointean gnìomhachais sam bith. Tha briosgaidean inneil, còdan dearbhaidh, agus IPan luchd-ceannach earbsach air an solarachadh le [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha), agus [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) fa leth.
- Tha an bacaidh sgrìobhaidh ceannairr air a chomharrachadh aig àm compaileachaidh tro shoidhne: mura h-eil gairmean a sgrìobhas ceannairr sa bhaidse, thèid ceannairran an fhreagairt a chur sa bhad. Ma tha iad ann, thèid na fo-ghairmean uile a chur an gnìomh gu co-shioncronach an toiseach, thèid fhrèaman toraidh bho ghairmean àbhaisteach a chumail, agus nuair a thig an gairm mu dheireadh a sgrìobhas ceannairr gu crìch, thèid na ceannairran a mheasgachadh agus a leigeil a-mach ann an aon ghluasad. Thèid a' bhacadh a dhearbhadh le `Drop` an neach-sgaoilidh a' ghairm, agus mar sin thèid na ceannairran a leigeil a-mach fiù 's ma thèid gairm a sgrìobhas ceannairr a phanachadh no a chur às.
- Thèid gairm a dhùnadh às dèidh a fhrèam crìochnachaidh; thèid seilbh dùblach às dèidh sin a leigeil seachad.
- Tha eadar-aghaidh sruthaidh taobh an fhrithealaiche a' cur eintreasan a-mach leantainneach tro `StreamTx`; nuair a dhùnas ceangal-sgaoilte an neach-ceannach an t-sianal bunaiteach, thèid mearachd a thilleadh sa bhad leis an t-sgaoileadh, a' leigeil leis a' ghnìomh gnìomhachais falbh.
- Tha a h-uile staid a' cleachdadh `Rc`, `Cell`, agus `RefCell`; chan eil glacadh eadar-chridheach, obrachaidhean atamach, no fùtairean bogsaichte air an toirt a-steach.

## Cleachdadh

Tha an eisimpleir gu h-ìosal a' freagairt ri `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// A' taisbeanadh an dìreachadair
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

// A' toirt a-mach an neach-cleachdaidh logaichte aon uair gach buidheann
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

// A' sealltainn mhearachdan gnìomhachais
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Gnìomh gnìomhachais: tha `?` a' sgaoileadh staid an t-susbaint-tharraing gu `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// A' toirt air ais paramadair UTF-8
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

A' tilleadh `Extract::from_ctx` `Result` a' chrate; a' tilleadh `Ctx::extract` `StatusErr`. Leigidh an dà iompachadh le gnìomh gnìomhachais `?` a chleachdadh gus mearachdan a sgaoileadh gu dìreach, ge bith an till e `Result<T>` no `Result<T, BizErr>`.

## Eadar-aghaidhean

- `RpcHandler`: `writes_head` agus `call`; nì an còd a chaidh a ghineadh dìreachadh airson gach buidheann ghnìomhan.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; nì e `Handler` agus faodar a chur suas gu dìreach air `Router::put` le sreathan meadhanachaidh a bharrachd air an tacaibh os a chionn.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` agus `Ext`: a' chùmhnant airson susbaint-tharraingean gnàthaichte agus seòrsa còmhdach airson gnìomhan gnìomhachais.
- `SetHeader`: a' cur ri ceannasan an fhreagairt agus a' sgrìobhadh thairis air an staid-chòd. `SetCookie`: a' cur ri bhiastag.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, a chuireas seachad frèam `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: còdan-staid, giùladairean mearachd, staid an t-susbaint-tharraing, agus ainmean-altail airson toraidhean.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, agus `decode_frame_li`: sgrìobhadh agus de-chòdachadh frèaman freagairt, far a bheil `FrameRef` a' fàgail bhon bhufair thùsail gun chòpiadh.
- `CallLi` agus `RpcCfg`: buidheann iarrtasan le crìochan air àireamh nan gairmean, fad, agus meud bodhaig an iarrtais thùsail.
