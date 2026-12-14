# hio_api_core

hio ၏ single-core runtime နှင့် [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) ၏ streaming batch RPC kernel ကို အခြေခံ၍ [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) ပေါ်တွင် တည်ဆောက်ထားသည်။

PUT တောင်းဆိုမှုတစ်ကြိမ်သို့ icode ဖြင့် encode လုပ်ထားသော call များအစုတစ်စုကို ပါဝင်စေသည်။ ဆာဗာဘက်တွင် connection ကို လက်ခံထားသော core ပေါ်၌ sub-call အားလုံးကို တစ်ပြိုင်နက် execute လုပ်ပြီး ပြီးဆုံးသည့်အစီအစဉ်အတိုင်း result များကို explicit framing ရှိသော response stream ထဲသို့ write လုပ်သည်။ call တစ်ခုတည်းကလည်း data များကို ဆက်တိုက် push လုပ်နိုင်သည်။ Batch တစ်ခုတွင် response header ရေးသွင်းသည့် call ပါဝင်ပါက နောက်ဆုံး header-write call ပြီးဆုံးသည်အထိ စောင့်ဆိုင်းပြီးမှ header များကို တစ်ကြိမ်တည်း ထုတ်ပေးသည်။

## အဓိက လက္ခဏာများ

- Request body သည် `CallLi` ဖြစ်ပြီး parallel list တွင် call sequence number၊ function ID နှင့် icode ဖြင့် encode လုပ်ထားသော input parameters များကို သီးခြားဖော်ပြထားသည်။ Decode လုပ်စဉ်တွင် length တူညီမှု၊ call sequence သည် 0 မဟုတ်ခြင်းနှင့် ထပ်တူမရှိခြင်း၊ batch count နှင့် byte limit တို့ကို verify လုပ်သည်။ Limit ကို ဖောက်ဖျက်သော request body ကို columnar decode မှ memory allocate လုပ်မီတွင်ပင် reject လုပ်ထားသည်။
- Response stream သည် HTTP chunked body အတွင်း `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` ဟူသော explicit framing ကို အသုံးပြုသည်။ Call sequence သည် 1 မှ စတင်ပြီး 0 ကို batch-level protocol error အတွက် reserve ထားသည်။ Parsing သည် transport layer ၏ packet boundary များအပေါ် မဝှီခိုပေ။ Variable-length integers များတွင် compact LEB128 ကို အသုံးပြုပြီး integer width ထက် ကျော်လွန်ခြင်း သို့မဟုတ် redundant bytes များပါဝင်သော non-minimal encoding များကို protocol error အဖြစ် reject လုပ်သည်။
- Frame parsing သည် response buffer ကို တိုက်ရိုက် borrow လုပ်ပြီး payload ကို မကူးယူပေ။ Caller သည် ရောက်ရှိလာသည့်အစီအစဉ်အတိုင်း frame တစ်ခုချင်းဖြတ် ဖတ်နိုင်သည်။ Decode ပြစ်မှားပါက caller ၏ cursor ကို မရွှေ့ပေ။
- Status code များတွင် success၊ streaming item၊ stream end၊ business error၊ captcha code၊ logged out၊ permission denied၊ rate limit exceeded၊ function not found၊ input parameter error၊ batch limit exceeded၊ internal error နှင့် middleware error တို့ ပါဝင်သည်။
- Error model သည် framework state နှင့် strongly-typed business error ကို ခွဲခြားထားသည်။ Business error များကို `?` ဖြင့် အလိုအလျောက် convert လုပ်နိုင်ပြီး status code ကို bare အဖြစ် ပြန်ပို့နိုင်သကဲ့သို့ encoded payload နှင့်အတူလည်း ပြန်ပို့နိုင်သည်။ Extractor မှ ပြန်ပို့သော state ကိုလည်း business error အမျိုးအစား မည်သည့်အမျိုးအစားသို့မဆို convert လုပ်နိုင်သည်။
- Batch တစ်ခုတည်းအတွင်း တစ်ပြိုင်နက် execute လုပ်သော sub-call များသည် request context ကို မျှဝေသည်။ Custom extractor များကို type အလိုက် cache လုပ်ထားပြီး sub-call အများအပြားက type တစ်ခုတည်းကို တစ်ပြိုင်နက် extract လုပ်သည့်အခါ `from_ctx` ကို တစ်ကြိမ်တည်းသာ execute လုပ်ပြီး ကျန်များကို စောင့်ဆိုင်းကာ result ကို reuse လုပ်စေသည်။ ပြစ်မှားပါကလည်း ထို result ကို reuse လုပ်ပြီး extraction task ကို cancel လုပ်သွားပါက waiting side များသည် အမြဲတမ်း hang ဖြစ်နေခြင်းမရှိဘဲ error ကို ရရှိကြသည်။
- `Ctx::attr` သည် middleware များ တပ်ဆင်ထားသော request attributes များကို expose လုပ်ပေးသည်။ ပြင်ပ `Extract` implementation များသည် ယင်းအပေါ် အခြေခံ၍ attributes များကို ဖတ်နိုင်သဖြင့် kernel သည် business field များကို သိရှိထားရန် မလိုအပ်ပေ။ Device Cookie၊ captcha code နှင့် trusted client IP တို့ကို အသီးသီး [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie)၊ [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) နှင့် [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) တို့တွင် ထားရှိသည်။
- Write-head barrier ကို compile-time signature ဖြင့် သတ်မှတ်ထားသည်။ Batch တစ်ခုတွင် header-write call မပါဝင်ပါက response header ကို ချက်ချင်း ထုတ်ပေးသည်။ ထို call များ ပါဝင်ပါက sub-call အားလုံးကို ဦးစွာ တစ်ပြိုင်နက် execute လုပ်ပြီး သာမန် call များ၏ result frames များကို ယာယီသိမ်းထားသည်။ နောက်ဆုံး header-write call ပြီးဆုံးသည့်အခါ response header များကို merge လုပ်ပြီး တစ်ကြိမ်တည်း ထုတ်ပေးသည်။ Barrier ကို call sender ၏ `Drop` မှ settle လုပ်သဖြင့် header-write call တွင် panic ဖြစ်သွားသည် သို့မဟုတ် cancel လုပ်လိုက်သည်ဖြစ်စေ response header ကို ထုတ်ပေးနိုင်ဆဲ ဖြစ်သည်။
- Call သည် termination frame ပြီးနောက် ပိတ်သိမ်းသွားပြီး နောက်ပိုင်းတွင် ထပ်တလဲလဲ ပို့ဆောင်မှုများကို ignore လုပ်ထားသည်။
- ဆာဗာဘက်ရှိ streaming interface သည် `StreamTx` မှတစ်ဆင့် items များကို ဆက်တိုက်ပို့ဆောင်သည်။ Client ဘက်တွင် connection ပြတ်သွား၍ underlying channel ပိတ်သိမ်းသွားပါက send လုပ်မှုသည် ချက်ချင်း error ပြန်ပို့ပေးသဖြင့် business task များကို exit လုပ်နိုင်သည်။
- State အားလုံးတွင် `Rc`၊ `Cell` နှင့် `RefCell` တို့ကိုသာ အသုံးပြုထားပြီး cross-core lock၊ atomic operation သို့မဟုတ် boxed future များကို မထည့်သွင်းထားပေ။

## အသုံးပြုပုံ

အောက်ပါ example သည် `examples/rpc.rs` နှင့် ကိုက်ညီသည်။

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Distributor ဥပမာပြချက်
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

// Batch တစ်ခုစီတွင် logged-in user ကို တစ်ကြိမ်တည်း extract လုပ်သည်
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

// Business error ဥပမာပြချက်
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Business function: `?` သည် extractor state ကို `Result<_, BizErr>` သို့ ဖြောင့်တိုက် pass-through လုပ်သည်
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// UTF-8 parameter တစ်ခုကို echo ပြန်ပို့သည်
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

`Extract::from_ctx` သည် crate ၏ `Result` ကို ပြန်ပေးပြီး `Ctx::extract` သည် `StatusErr` ကို ပြန်ပေးသည်။ ဤ conversion နှစ်ခုကြောင့် business function များသည် `Result<T>` သို့မဟုတ် `Result<T, BizErr>` မည်သည့်အမျိုးအစားကိုပင် ပြန်ပေးပါက `?` ဖြင့် တိုက်ရိုက် pass-through လုပ်နိုင်သည်။

## API

- `RpcHandler`: `writes_head` နှင့် `call`၊ generated code က function group တစ်ခုချင်းစီအတွက် dispatch ကို implement လုပ်သည်။
- `RpcService`: `new`၊ `with_cfg` နှင့် `with_batch_limit`၊ `Handler` ကို implement လုပ်ထားပြီး `Router::put` တွင် တိုက်ရိုက် mount လုပ်နိုင်သကဲ့သို့ middleware layer များကိုလည်း ဆက်လက် stack လုပ်နိုင်သည်။
- `Ctx`: `peer`၊ `ip`၊ `attr`၊ `attr_li`၊ `method`၊ `method_str`၊ `version`၊ `path`၊ `target`၊ `query`၊ `head`၊ `header`၊ `body` နှင့် `extract`။
- `Extract` နှင့် `Ext`: custom extractor contract နှင့် business function များအတွက် wrapper type။
- `SetHeader`: response header များကို append လုပ်ခြင်းနှင့် status code ကို override လုပ်ခြင်း။ `SetCookie`: Cookie များကို append လုပ်ခြင်း။
- `FrameTx`: `send_state`၊ `send_status`၊ `ok`၊ `reply`၊ `reply_stream` နှင့် `stream_tx`။
- `StreamTx`: `send`၊ `StreamItem` frame ကို ပို့ဆောင်ခြင်း။
- `State`၊ `ApiErr`၊ `StatusErr` နှင့် `Result`: status code၊ error carrier၊ extractor state နှင့် result alias များ။
- `Frame`၊ `FrameRef`၊ `FrameReader`၊ `FrameErr` နှင့် `decode_frame_li`: response frame များ၏ encode/decode လုပ်ဆောင်ချက်များ၊ ယင်းတို့အနက် `FrameRef` သည် source buffer ကို zero-copy ဖြင့် borrow လုပ်သည်။
- `CallLi` နှင့် `RpcCfg`: request batch နှင့် count၊ length၊ raw request body limit။
