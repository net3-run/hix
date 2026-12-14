# hio_api_core

በ hio ነጠላ-ኮር ራንታይም እና [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) ላይ የተመሠረተ ስትሪሚንግ ባች ማስኬጃ RPC ከርነል፣ በ [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) ላይ የተገነባ።

አንድ PUT ጥያቄ በ icode የተኮዱ ጥሪዎችን ቡድን ይላካል። አገልጋዩ ግንኙነትን በሚቀበለው ኮር ላይ ሁሉንም ንዑስ ጥሪዎች በአብሮነት ያስፈጽማል፤ ውጤቶቹንም በተጠናቀቁበት ቅደም ተከተል ወደ ግልጽ-ፍሬም የምላሽ ስትሪም ይጻፋል፤ አንድ ጥሪም ዳታን በቀጻይነት ሊላክ ይችላል። ባችው የምላሽ ራስን የሚጽፍ ጥሪ ካካተተ፣ ራሱ እስከመጨረሻው የሚጽፍ ጥሪ ድረስ ተጠብቆ በአንድ ጊዜ ይለቀቃል።

## ዋና ባህሪያት

- የጥያቄው አካል `CallLi` ነው፤ የአብሮነት ዝርዝሩም የጥሪ ቅደም ተከተል፣ የፈንክሽን መለያ እና በ icode የተኮዱ የግብዓት መለኪያዎችን በተለየ መልኩ ይሰጣል። በመቃኘት ጊዜ ርዝመቶቹ እንደሚመሳሰሉ፣ የጥሪ ቅደም ተከተሉ 0 እንዳልሆነና እንደማይደጋገም፣ እንዲሁም የባች ብዛትና የባይት ዝግመተ ለውጥ እንደሚጠበቁ ይፈተሻሉ። ከዝግመተ ለውጥ የሚበልጥ የጥያቄ አካል በስንዝ-መቃኘት ሜሞሪ ከመመደቡ በፊት ይገደባል።
- የምላሽ ስትሪሙ በ HTTP ቁርጥራጭ አካል ውስጥ `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` የሚል ግልጽ ፍሬም ይጠቀማል፤ የጥሪ ቅደም ተከተሉ ከ 1 ጀምሯል፣ 0 ደግሞ ለባች-ደረጃ የፕሮቶኮል ስህተት ተቀርጿል። ትንታኔው የትራንስፖርት ሽፈት የፓኬት መከፋፈያን አይጠቀምም። ተለዋዋጭ-ርዝመት ኢንቲጀሮች ቀጭን LEB128ን ይጠቀማሉ፤ ከኢንቲጀር ስፋት የሚበልጡ ወይም ተጨማሪ ባይቶችን የሚጠቀሙ ያልተመቹ ኢንኮዲንጎች እንደ ፕሮቶኮል ስህተት ይገደባሉ።
- የፍሬም ትንታኔው የምላሽ ቡፈሩን በቀጥታ ይጠቀማል፤ ጭነቱን አይቀዳም፣ ጥሪውም ፍሬሞቹን እንደደረሱበት ቅደም ተከተል ማንበብ ይችላል። መቃኘት ሲከሽፍ የጥሪውን ኮርሰር አይንቀሳቅስም።
- የሁኔታ መለያዎች ስኬት፣ ስትሪሚንግ አባል፣ ስትሪም መጨረሻ፣ የንግድ ስህተት፣ የማረጋገጫ ኮድ፣ ያልተገባ፣ ፈቃድ የለም፣ ገደብ ተደርሷል፣ ፈንክሽን የለም፣ የግብዓት ስህተት፣ ባች ዝግመተ ለውጥ ተሻግሯል፣ ውስጣዊ ስህተት እና የመካከለኛ ሽፋን ስህተትን ይሸፍናሉ።
- የስህተት ሞዴሉ የፍሬምወር ሁኔታን ከጠንካራ-ዓይነት የንግድ ስህተት ይለያያል፤ የንግድ ስህተቶች በ `?` በራሳቸው ይለወጣሉ፣ የሁኔታ መለያዎችም በቀጥታ ወይም በተኮደ ጭነት ጋር ሊመለሱ ይችላሉ፤ ከመውሰድ አማራጭ የሚመለሰው ሁኔታም ወደ ማንኛውም የንግድ ስህተት ዓይነት ሊለወጥ ይችላል።
- በአንድ ባች ውስጥ የሚከናወኑት አብሮነት ንዑስ ጥሪዎች የጥያቄውን ዐውድ በጋራ ይጠቀማሉ። ተለዋዋጭ መውሰድ አማራጮች በዓይነታቸው ይቀመጣሉ፤ ብዙ ንዑስ ጥሪዎች በአንድ ጊዜ ተመሳሳይ ዓይነትን ሲወስዱ `from_ctx` አንድ ጊዜ ብቻ ይፈጸማል፣ ሌሎቹ ውጤቱን እስኪጠቀሙ ድረስ ይጠብቃሉ። ስህተት ሲከሽፍም ውጤቱ ይጠቀማሉ፤ የመውሰድ ተግባሩ ሲሰረዝ የሚጠብቁት ስህተትን ይቀበላሉ፣ ሳይቆዩ አይቀሩም።
- `Ctx::attr` መካከለኛ ሽፋኖች የገጠሙትን የጥያቄ ባህሪያት ያጋልጣል፤ ውጫዊ የ `Extract` እውነተኛ ማስፈጸሚያዎችም ባህሪያቱን ከዚህ ይነባሉ፣ ከርነሉም ምንም የንግድ ፊልድን መታወቅ አያስፈልገውም። የመሣሪያ Cookie፣ የማረጋገጫ ኮድ እና የተማከለ የክላየንት IP በቅደም ተከተል በ [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie)፣ [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) እና [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) ይገኛሉ።
- የምላሽ ራስ መጻፍ መሰናክል በቅጽበት ማስተላለፊያ ጊዜ ስልተ ቀርጾ ይመለከታል፤ ባችው የምላሽ ራስን የሚጽፍ ጥሪ ካልያዘ፣ ራሱ ወዲያውኑ ይለቀቃል። የምላሽ ራስን የሚጽፍ ጥሪ ካለ ደግሞ፣ መጀመሪያ ሁሉም ንዑስ ጥሪዎች በአብሮነት ይፈጸማሉ፣ የመደበኛ ጥሪዎች ውጤት ፍሬሞችም ጊዜያዊ ሆነው ይቀመጣሉ፤ የመጨረሻው የምላሽ ራስን የሚጽፍ ጥሪ ሲያበቃ፣ የምላሽ ራሶቹ ይዋሃዳሉና በአንድ ጊዜ ይለቀቃሉ። መሰናክሉን የጥሪ አስተላላፊው `Drop` ያጠናቅቃል፤ የምላሽ ራስን የሚጽፍ ጥሪ panic ሲያደርግ ወይም ሲሰረዝም ራሱ ሊለቀቅ ይችላል።
- ጥሪው የመዝጊያ ፍሬም ከተላከ በኋላ ይዘጋል፤ በኋላ የሚላኩ ዳግም ልኬቶች ይተዋሉ።
- የአገልጋይ ስትሪሚንግ መገናኛ `StreamTx`ን በመጠቀም አባላትን በቀጻይነት ይልካል፤ ደንበኛው ግንኙነት ሲቋርጥና የመሠረቱ ቻናል ሲዘጋ፣ የልኬቱ ተግባር ወዲያውኑ ስህተት ይመልሳል፣ የንግድ ተግባሩም ሊወጣ ይችላል።
- ሁሉም ሁኔታዎች `Rc`፣ `Cell` እና `RefCell`ን ይጠቀማሉ፤ በኮሮች መካከል የሚሠራ መቆለፊያ፣ አቶሚክ ተግባር ወይም የተሸፈነ future አይካተትም።

## አጠቃቀም

የሚከተለው ምሳሌ ከ `examples/rpc.rs` ይገባል።

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// የማከፋፈያ ማሳያ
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

// በእያንዳንዱ ባች የተገባውን ተጠቃሚ አንድ ጊዜ ይወስዳል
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

// የንግድ ስህተት ማሳያ
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// የንግድ ፈንክሽን፦ `?` የመውሰድ አማራጩን ሁኔታ ወደ `Result<_, BizErr>` ያስተላልፋል
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// አንድን UTF-8 መለኪያ ይመልሳል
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

`Extract::from_ctx` የክሬይትን `Result` ይመልሳል፣ `Ctx::extract` ደግሞ `StatusErr` ይመልሳል፤ እነዚህ ሁለት ለውጦች የንግድ ፈንክሽኖች `Result<T>` ወይም `Result<T, BizErr>` ቢመልሱም በ `?` በቀጥታ ሊያስተላልፉት ያስችላቸዋል።

## መገናኛዎች

- `RpcHandler`፦ `writes_head` እና `call`፤ የእያንዳንዱን የፈንክሽን ቡድን ማከፋፈል የሚፈጠረው ኮድ ይፈጽማል።
- `RpcService`፦ `new`፣ `with_cfg` እና `with_batch_limit`፤ `Handler`ን ይተገብራል፣ በቀጥታ `Router::put` ላይ ይገጠማል፣ የመካከለኛ ሽፋን ንብርብሮችንም መጨመር ይቻላል።
- `Ctx`፦ `peer`፣ `ip`፣ `attr`፣ `attr_li`፣ `method`፣ `method_str`፣ `version`፣ `path`፣ `target`፣ `query`፣ `head`፣ `header`፣ `body`፣ `extract`።
- `Extract` እና `Ext`፦ የተለዋዋጭ መውሰድ አማራጮች ውሎች እና ለንግድ ፈንክሽኖች የሚውሉ የማሸፈኛ ዓይነቶች።
- `SetHeader`፦ የምላሽ ራስን ይጨምራል እና የሁኔታ መለያን ይተካል። `SetCookie`፦ Cookie ይጨምራል።
- `FrameTx`፦ `send_state`፣ `send_status`፣ `ok`፣ `reply`፣ `reply_stream`፣ `stream_tx`።
- `StreamTx`፦ `send`፣ `StreamItem` ፍሬም ይልካል።
- `State`፣ `ApiErr`፣ `StatusErr`፣ `Result`፦ የሁኔታ መለያዎች፣ የስህተት ጭነቶች፣ የመውሰድ አማራጭ ሁኔታዎች እና የውጤት ስያሜዎች።
- `Frame`፣ `FrameRef`፣ `FrameReader`፣ `FrameErr` እና `decode_frame_li`፦ የምላሽ ፍሬም ኢንኮዲንግና ዲኮዲንግ፤ `FrameRef` የምንጭ ቡፈሩን ያለማቅዳት ይጠቀማል።
- `CallLi` እና `RpcCfg`፦ የጥያቄ ባች፣ ብዛት፣ ርዝመት እና የመጀመሪያው የጥያቄ አካል ዝግመተ ለውጥ።
