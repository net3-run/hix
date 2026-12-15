# hio_api_core

በhio የአንድ-ኮር ሩታይም፣ በ[icode](https://atomgit.com/i18n-site/rs/tree/main/icode) ውስጥ ካለ የስትሪሚንግ ባች RPC ከርነል፣ እና በ[hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) ላይ የተገነባ ነው።

አንድ PUT ጥያቄ የicode የተመዘገቡ ጥሪዎችን ባች ይይዛል። ሰርቨሩ ግንኙነቱን የተቀበለው ኮር ላይ ሁሉንም ንዑስ ጥሪዎች በአንድ ጊዜ ያስፈጽማል፣ ውጤቶቹንም በግልጽ-ፍሬም የተዘጋጀ የምላሽ ስትሪም ውስጥ በመጠናቀቂያ ቅደም ተከተል ይጽፋል፤ የተናጠል ጥሪዎችም ዳታን በቀጣይነት ሊያስገቡ ይችላሉ። ባችው የምላሽ ሄደሮችን የሚጽፉ ጥሪዎችን ሲይዝ፣ ሄደሮቹ እስከመጨረሻው ሄደር-ሚጽፈው ጥሪ ያለቅ ድረስ ይጠበቃሉ፣ ከዚያም በአንድነት ይላካሉ።

## ዋና ባህሪያት

- የጥያቄው አካል `CallLi` ነው፤ ትይዩ ዝርዝሮችም በቅደም ተከተል የጥሪውን ቅደም ተከተል ቁጥር፣ የፈንክሽን መለያ እና የicode የተመዘገቡ የእቀዳ አርጉመንቶችን ይሰጣሉ። በመተርጎም ጊዜ ርዝመታቸው እንደሚገጥም፣ የጥሪ ቅደም ተከተል ቁጥሮች ዜሮ አልሆኑ እና ልዩ እንደሆኑ፣ እንዲሁም የባች ብዛትና የባይት ወሰን እንደተከበሩ ይረጋገጣል፤ ከወሰን የሚበልጥ የጥያቄ አካል ከኮሉማር መተርጎም ሜሞሪ ለመመደብ ከመጀመሪያ ይቀናጸፋል።
- የምላሽ ስትሪሙ በHTTP ቹንክድ አካል ውስጥ ግልጽ ፍሬምን ይጠቀማል፦ `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`፤ የጥሪ ቅደም ተከተል ቁጥሮች ከ1 ይጀምራሉ፣ 0 ደግሞ ለባች ደረጃ የፕሮቶኮል ስህተቶች ተቀርጿል። ትንታኔው በትራንስፖርት ደረጃ ላይ ላሉ የፓኬት ወሰኖች ላይ አይመሰረትም፤ ተለዋዋጭ ርዝመት ያላቸው ኢንቲጀሮች ቀላል LEB128ን ይጠቀማሉ፣ ከኢንቲጀር ስፋት የሚበልጡ ወይም ተደጋጋሚ ባይቶችን የሚጠቀሙ ያልተመቹ ኢንኮዲንጎችም እንደ ፕሮቶኮል ስህተቶች ይቀናጸፋሉ።
- የፍሬም ትንታኔ የምላሽ ቡፈሩን በቀጥታ ይወስዳል፣ ፓይሎዶችን ሳይቀዳጅ፤ ይህም ጥያቄ አቀራሪዎች ፍሬሞችን በደረሱበት ቅደም ተከተል እንዲያነቡ ያስችላል። መተርጎም ሲከሽፍ የአቀራሪው ከርሰር አይንቀሳቀስም።
- የስቴታስ ኮዶች ስኬት፣ የስትሪሚንግ ግብዣ፣ የስትሪሚንግ መጨረሻ፣ የንግድ ስህተት፣ የማረጋገጫ ኮድ፣ ያልተረጋገጠ፣ ያልተፈቀደ፣ ፍጥነት የተገደበ፣ ፈንክሽን ማግኘት የተሳነ፣ ተሳስተው የቀረበ እቀዳ፣ የባች ወሰን የተሻገረ፣ ውስጣዊ ስህተት እና የመድረክ ስህተትን ያካትታሉ።
- የስህተት ሞዴሉ የፍሬምወርክ ስቴታስ ከጠንካራ ዓይነት ያላቸው የንግድ ስህተቶች ይለያያል። የንግድ ስህተቶች በ`?` በራሳቸው ሊለወጡ ይችላሉ፤ የስቴታስ ኮዶችም ሳይዘዋ ሊመለሱ ወይም የተመዘገበ ፓይሎድ ሊይዙ ይችላሉ። በኤክስትራክተሮች የሚመለሰው ስቴታስም ወደ ማንኛውም የንግድ ስህተት ዓይነት ሊለወጥ ይችላል።
- በአንድ ባች ውስጥ በአንድ ጊዜ የሚከናወኑ ንዑስ ጥሪዎች የጥያቄውን ዐውድ ይጋራሉ። ራስ-ሰሪ አውጪዎች በዓይነት ይቀመጣሉ፤ ብዙ ንዑስ ጥሪዎች ተመሳሳይ ዓይነትን በአንድ ጊዜ ሲያውጁ፣ `from_ctx` አንድ ጊዜ ብቻ ይሠራል፣ ሌሎቹ ደግሞ ውጤቱን እንደገና ለመጠቀም ይጠብቃሉ። ስህተቶችም በተመሳሳይ መንገድ ይጋራሉ፤ የአውጪው ተግባር ከተሰረዘ፣ የሚጠብቁት ሰዎች ሳይጠፉ ስህተቱን ይቀበላሉ።
- `Ctx::attr` በመሀል-ክፍል የተጫኑ የጥያቄ ባህሪያትን ያጋልጣል፤ ስለዚህ ውጫዊ የ`Extract` አተገባበሮች ሳይፈልጉ ማንኛውንም የንግድ መስክ ለኬርኒሉ ማወቀው ሊያነቡት ይችላሉ። የመሣሪያ ኩኪዎች፣ የማረጋገጫ ኮዶች እና የተማከሉ የደንበኛ IP አድራሻዎች በቅደም ተከተል በ[hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie)፣ [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) እና [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) ይሰጣሉ።
- የሄደር-ጽሕፈት መሰናክል በቅድመ-ተግባር ጊዜ በፊርማ ይለማመዳል፤ ባችው ሄደር-ሚጽፍ ጥሪ ከሌለው፣ የምላሽ ሄደሮች ወዲያውኑ ይላካሉ። ካለ ደግሞ፣ ሁሉም ንዑስ ጥሪዎች መጀመሪያ በአንድ ጊዜ ይከናወናሉ፣ ከመደበኛ ጥሪዎች የሚመጡ የውጤት ፍሬሞች ይይዛሉ፣ የሄደር-ሚጽፍ ጥሪ በመጨረሻ ሲጠናቀቀም ሄደሮቹ ይዋሃዳሉ እና በአንድ ልኬት ይለቀቃሉ። መሰናክሉ የጥሪውን ላኪ `Drop` በግብዓት ሲያደርግ ይጠናቀቃል፤ ስለዚህ የሄደር-ሚጽፍ ጥሪ ቢያስቆጭ ወይም ቢሰረዝም ሄደሮቹ አሁንም ይለቀቃሉ።
- ጥሪው ከተጠናቀቀ ፍሬሙ በኋላ ይዘጋል፤ በኋላ የሚላኩ ተጣውቂ ልኬቶች ይተወዋሉ።
- የሰርቨር ወገን የስትሪሚንግ መገናኛ በ`StreamTx` አማካይነት ግቤቶችን በቀጣይነት ይላካል፤ ደንበኛ ሲቋርጥ ስለሚዘጋ ያለታችንውን ቻናል፣ ልኬቱ ወዲያውኑ ስህተት ይመልሳል፤ ይህም የንግድ ተግባሩን እንዲወጣ ያስችላል።
- ሁሉም ሁኔታዎች `Rc`፣ `Cell` እና `RefCell`ን ይጠቀማሉ፤ በብዙ-ኮር መካከል የሚሠሩ መቆጫዎች፣ አቶሚክ ክዋኔዎች ወይም በሳጥን የተያዙ ፊውቸሮች አይካተቱም።

## አጠቃቀም

ከታች ያለው ምሳሌ `examples/rpc.rs`ን ይወክላል።

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// ዲስፓችሩን ያሳያል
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

// በየባችሩ አንድ ጊዜ የተመዘገበውን ተጠቃሚ ይወስዳል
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

// የንግድ ስህተቶችን ያሳያል
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// የንግድ ተግባር፦ `?` የኤክስትራክተሩን ሁኔታ ወደ `Result<_, BizErr>` ያስተላልፋል
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// የUTF-8 መለኪያን ወደኋላ ይመልሳል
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

`Extract::from_ctx` የክሬትን `Result` ይመልሳል፤ `Ctx::extract` ደግሞ `StatusErr` ይመልሳል። ሁለቱም ለውጦች የንግድ ተግባር `?`ን በመጠቀም ስህተቶቹን በቀጥታ እንዲያስተላልፍ ያስችላሉ፤ `Result<T>` ወይም `Result<T, BizErr>` ይመልስም ሆነ።

## መገኞች

- `RpcHandler`፦ `writes_head` እና `call`፤ የተፈጠረው ኮድ ለእያንዳንዱ የተግባር ቡድን ማስተላለፊያን ይተገብራል።
- `RpcService`፦ `new`፣ `with_cfg`፣ `with_batch_limit`፤ `Handler`ን ይተገብራል እና በተጨማሪ የመድረክ ንብርብሮች ላይ ተደርድሮ በቀጥታ በ`Router::put` ላይ ሊጫን ይችላል።
- `Ctx`፦ `peer`፣ `ip`፣ `attr`፣ `attr_li`፣ `method`፣ `method_str`፣ `version`፣ `path`፣ `target`፣ `query`፣ `head`፣ `header`፣ `body`፣ `extract`።
- `Extract` እና `Ext`፦ ለብጁ ኤክስትራክተሮች ውሎች እና ለንግድ ተግባራት የመያዣ ዓይነት።
- `SetHeader`፦ የምላሽ ራስ መረጃዎችን ይጨምራል እና የሁኔታ ኮዱን ይቀይራል። `SetCookie`፦ ኩኪ ይጨምራል።
- `FrameTx`፦ `send_state`፣ `send_status`፣ `ok`፣ `reply`፣ `reply_stream`፣ `stream_tx`።
- `StreamTx`፦ `StreamItem` ፍሬም የሚልክ `send`።
- `State`፣ `ApiErr`፣ `StatusErr`፣ `Result`፦ የሁኔታ ኮዶች፣ የስህተት መያዣዎች፣ የኤክስትራክተር ሁኔታ እና የውጤት ማጣቀሻዎች።
- `Frame`፣ `FrameRef`፣ `FrameReader`፣ `FrameErr` እና `decode_frame_li`፦ የምላሽ ፍሬም ኢንኮዲንግ/ዲኮዲንግ፤ `FrameRef` ምንም ኮፒ ሳይደረግ የምንጭ ቡፈሩን ይወርሳል።
- `CallLi` እና `RpcCfg`፦ የጥሪ ብዛት፣ ርዝመት እና የጥያቄ ጥቅል መጠንን የሚገድብ የጥያቄ ባች።
