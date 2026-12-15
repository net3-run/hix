# hio_api_core

hio single-core runtime နှင့် [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) မှ streaming batch RPC kernel ကို အခြေခံ၍ [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) အပေါ်တွင် တည်ဆောက်ထားသည်။

PUT request တစ်ခုတည်းတွင် icode ဖြင့် encode လုပ်ထားသော call များစုစည်းမှုတစ်ခုကို သယ်ဆောင်သည်။ server သည် connection ကို လက်ခံထားသော core ပေါ်တွင် subcall အားလုံးကို တစ်ပြိုင်နက် အကောင်အထည်ဖော်ပြီး ပြီးစီးမှုအစဉ်အလိုက် explicitly framed response stream ထဲသို့ results များကို ရေးသွင်းသည်။ call တစ်ခုချင်းစီကလည်း data များကို ဆက်တိုက် push လုပ်နိုင်သည်။ batch တွင် response header များ ရေးသွင်းသော call များ ပါဝင်ပါက header များကို နောက်ဆုံး header ရေးသွင်းသည့် call ပြီးဆုံးသည်အထိ ထိန်းသိမ်းထားပြီးနောက် တစ်ပြိုင်နက်တွင် တွဲဖက်ပို့ဆောင်သည်။

## အဓိက လုပ်ဆောင်ချက်များ

- Request body သည် `CallLi` ဖြစ်သည်။ parallel list များက call sequence number၊ function ID နှင့် icode ဖင့် encode လုပ်ထားသော input argument များကို အသီးသီး ပံ့ပိုးပေးသည်။ decoding လုပ်နေစဉ် ၎င်းတို့၏ length များ ကိုက်ညီမှု၊ call sequence number များ သုညမဟုတ်ပြီး unique ဖြစ်မှု၊ batch count နှင့် byte limit တို့ကို လိုက်နာမှုတို့ကို စစ်ဆေးရမည်။ limit ထက်ကျော်လွန်သော request body ကို columnar decoding က memory allocate လုပ်မီပင် ပယ်ချမည်။
- Response stream သည် HTTP chunked body အတွင်း explicit framing ကို အသုံးပြုသည်။ `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` ဖြစ်သည်။ call sequence number များသည် 1 မှ စတင်ပြီး 0 ကို batch-level protocol error များအတွက် သီးသန့်ထားရှိသည်။ parsing လုပ်ဆောင်မှုသည် transport-layer packet boundary များအပေါ် မှီခိုမည်မဟုတ်ပေ။ variable-length integer များတွင် compact LEB128 ကို အသုံးပြုပြီး integer width ထက်ကျော်လွန်သော သို့မဟုတ် redundant byte များပါသည့် non-minimal encoding များကို protocol error အဖြစ် ပယ်ချမည်။
- Frame parsing သည် payload များကို copy မလုပ်ဘဲ response buffer ကို တိုက်ရိုက် အသုံးပြုသဖြင့် caller များသည် frame များကို ရောက်ရှိလာသည့်အစဉ်အလိုက် ဖတ်ရှုနိုင်သည်။ decoding လုပ်ရာတွင် အောင်မြင်မှုမရှိပါက caller ၏ cursor ကို မရွှေ့တင်းပေ။
- Status code များတွင် success၊ streaming entry၊ stream end၊ business error၊ verification code၊ unauthenticated၊ unauthorized၊ rate-limited၊ function not found၊ invalid input၊ batch limit exceeded၊ internal error နှင့် middleware error တို့ ပါဝင်သည်။
- Error model သည် framework status နှင့် strongly typed business error များကို ခွဲခြားထားသည်။ Business error များကို `?` ဖြင့် အလိုအလျောက် convert လုပ်နိုင်သည်။ Status code များကို မည်သည့် payload မပါဘဲ ပြန်ပို့နိုင်သကဲ့သို့ encoded payload ပါသည့် ပုံစံဖြင့်လည်း ပြန်ပို့နိုင်သည်။ Extractor များမှ ပြန်ပို့သော status ကိုလည်း မည်သည့် business error type အဖြစ်မဆို convert လုပ်နိုင်သည်။
- တစ်ပြိုင်နက် subcall များသည် တစ် batch တည်းအတွင်း request context ကို မျှဝေကြသည်။ Custom extractor များကို type အလိုက် cache လုပ်ထားသည်: subcall များသည် တစ်ပြိုင်နက် တစ်ခုတည်းသော type ကို extract လုပ်သောအခါ `from_ctx` သည် တစ်ကြိမ်သာ run လုပ်ပြီး အခြားများသည် ရလဒ်ကို ပြန်လည်အသုံးပြုရန် စောင့်ဆိုင်းကြသည်။ အမှားများကိုလည်း အလားတူ မျှဝေကြသည်; extraction task ကို cancel လုပ်ပါက စောင့်ဆိုင်းနေသူများသည် အမှားကို ရရှိကြပြီး အဆုံးမရှိ hang နေမည်မဟုတ်ပါ။
- `Ctx::attr` သည် middleware မှ တပ်ဆင်ထားသော request attributes များကို ဖော်ပြပေးသည်၊ ထို့ကြောင့် ပြင်ပ `Extract` implementations များသည် kernel ကို business fields များနှင့် သိရှိရန် မလိုအပ်ဘဲ ဖတ်ရှုနိုင်သည်။ Device cookies၊ verification codes နှင့် trusted client IP များကို [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie)၊ [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) နှင့် [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) တို့က အသီးသီး ပံ့ပိုးပေးသည်။
- Header-write barrier ကို compile time တွင် signature ဖြင့် သတ်မှတ်ထားသည်: batch တွင် header ရေးသားသော calls များ မပါပါက response headers များကို ချက်ချင်း ပို့ဆောင်သည်။ ပါပါက subcall အားလုံးကို ပထမ တစ်ပြိုင်နက် execute လုပ်ပြီး ordinary calls များမှ result frames များကို ထိန်းသိမ်းထားသည်၊ နောက်ဆုံး header ရေးသားသော call ပြီးဆုံးသောအခါ headers များကို ပေါင်းစပ်ပြီး တစ်ခါတည်း release လုပ်သည်။ Barrier ကို call sender ၏ `Drop` ဖြင့် settle လုပ်သဖြင့် header ရေးသားသော call တစ်ခု panic ဖြစ်ပါက cancel လုပ်ပါပါကလည်း headers များကို release လုပ်နိုင်သည်။
- Call တစ်ခုသည် termination frame ပြီးနောက် ပိတ်သိမ်းခံရသည်; နောက်ပိုင်းတွင် ထပ်တလဲလဲ send များကို လျစ်လျူရှုသည်။
- ဆာဗာဘက်မှ streaming interface သည် `StreamTx` မှတစ်ဆင့် entries များကို ဆက်တိုက် ပို့ဆောင်သည်; client တစ်ခုခု disconnect ဖြင့် underlying channel ပိတ်သွားသောအခါ send သည် ချက်ချင်း error ပြန်ပေးသဖြင့် business task သည် exit လုပ်နိုင်သည်။
- State အားလုံးသည် `Rc`၊ `Cell` နှင့် `RefCell` ကို အသုံးပြုသည်; cross-core locks များ၊ atomic operations များ သို့မဟုတ် boxed futures များ မထည့်သွင်းထားပါ။

## အသုံးပြုပုံ

အောက်ပါဥပမာသည် `examples/rpc.rs` နှင့် ကိုက်ညီသည်။

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// dispatcher ကို ပြသသည်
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

// ဝင်ရောက်သုံးစွဲသူကို တစ်ခါတည်း ဖော်ထုတ်ပေးသည်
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

// စီးပွားရေး အမှားများကို ဖော်ပြသည်
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// စီးပွားရေးလုပ်ဆောင်ချက်: `?` သည် extractor အခြေအနေကို `Result<_, BizErr>` သို့ ပို့ဆောင်သည်
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// UTF-8 parameter ကို ပြန်လည်ပို့သည်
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

`Extract::from_ctx` သည် crate ၏ `Result` ကို ပြန်ပေးသည်။ `Ctx::extract` သည် `StatusErr` ကို ပြန်ပေးသည်။ နှစ်ခုလုံးသော conversion များသည် စီးပွားရေးလုပ်ဆောင်ချက်တစ်ခုအား `?` ဖြင့် အမှားများကို တိုက်ရိုက်ပို့ဆောင်နိုင်ခွင့်ပြုသည်၊ ပြန်ပေးသည်သား `Result<T>` ဖြစ်စေ `Result<T, BizErr>` ဖြစ်စေ။

## interfaces

- `RpcHandler`: `writes_head` နှင့် `call`။ code ထုတ်ယူမှုဖြင့် function group တစ်ခုစီအတွက် dispatch ကို အကောင်အထည်ဖော်သည်။
- `RpcService`: `new`၊ `with_cfg`၊ `with_batch_limit`။ `Handler` ကို အကောင်အထည်ဖော်ပြီး `Router::put` ပေါ်တွင် တိုက်ရိုက်တပ်ဆင်နိုင်သည်၊ အပေါ်တွင် middleware layer များ ထပ်တိုးသတ်မှတ်နိုင်သည်။
- `Ctx`: `peer`၊ `ip`၊ `attr`၊ `attr_li`၊ `method`၊ `method_str`၊ `version`၊ `path`၊ `target`၊ `query`၊ `head`၊ `header`၊ `body`၊ `extract`။
- `Extract` နှင့် `Ext`: ကိုယ်ပိုင် extractor များအတွက် contract နှင့် စီးပွားရေးလုပ်ဆောင်ချက်များအတွက် wrapper type။
- `SetHeader`: response header များကို ထပ်တင်ပြီး status code ကို ပြန်သတ်မှတ်သည်။ `SetCookie`: cookie တစ်ခုကို ထပ်တင်သည်။
- `FrameTx`: `send_state`၊ `send_status`၊ `ok`၊ `reply`၊ `reply_stream`၊ `stream_tx`။
- `StreamTx`: `send`၊ `StreamItem` frame တစ်ခုကို ပို့ဆောင်သည်။
- `State`၊ `ApiErr`၊ `StatusErr`၊ `Result`: status code များ၊ error carrier များ၊ extractor status နှင့် result alias များ။
- `Frame`၊ `FrameRef`၊ `FrameReader`၊ `FrameErr` နှင့် `decode_frame_li`: response frame encoding/decoding၊ `FrameRef` သည် source buffer ကို zero copy ဖြင့် borrow လုပ်သည်။
- `CallLi` နှင့် `RpcCfg`: call count၊ length နှင့် raw request body size အပေါ် limit သတ်မှတ်ထားသော request batch။
