[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

ለ[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) የመሣሪያ ኩኪ መካከለኛ ማሽን እና `DeviceId` አውጪ።

አንድ መሣሪያ ሳይመዘገብም የማይለወጥ የዘፈቀደ ማንነት ያገኛል። መካከለኛው ማሽን ማንነቱን ከመንገድ ከመረጡ በፊት ይፈታል፣ የታተመበት ቀን ከመልሶ ማውጣት ክፍለ ጊዜ በሚበልጥ ጊዜ እንደገና ያውጣዋል፣ ውጤቱንም አውጪው ሊያነበው በጥያቄ ባህሪያት ውስጥ ይጽፋል።

## ዋና ባህሪያት

- አንድ `i` ኩኪ ይጠቀማል፤ እሴቱም 16-ባይት መለያ ከ3-ባይት የታተመበት ቀን በኋላ የተከተለው፣ ምንም የማከፋፈያ ምልክት ሳይኖር በፓድ ሳይደረግ የተደረገ የbase64url ኢንኮዲንግ ነው። እሴቱ ሁልጊዜ 26 ፊደላት ነው፤ መለያው ፕሬፊክስ በመልሶ ማውጣት ጊዜ ሳይለወጥ ስለሚቆይ፣ የኤጅ ፕሮክሲዎች አንድን መሣሪያ ከተመሳሳይ የኋላ ማሽን ጋር ሊያስተካክሉ ይችላሉ።
- የሌለ ወይም የማይሆን መለያ በዘፈቀደ ባይቶች ይተካል። የሌለ ወይም የተበላሸ የታተመበት ቀን መለያውን ይጠብቃል፣ መልሶ ማውጣትን ብቻ ያነሳሳል፤ በመጨረሻው የሆነ ብልሽት ማንነቱን አያጣም።
- ኩኪው 400 ቀናት የሚቆይ ተግባራዊነት አለው፣ እንዲሁም `HttpOnly`፣ `Secure`፣ `Path=/` እና `Partitioned` ይዟል። በመልሶ ማውጣት ክፍለ ጊዜ ውስጥ የምላሽ ራስን ሳይጽፍ እንደገና ይጠቀማል።
- የዶሜይን ፖሊሲው የራስ-ሰር eTLD+1፣ የተረጋገጠ ቋሚ ዶሜይን እና ሆስት-ብቻን ይደግፋል።
- `DeviceId` የ`hio_api_core::Extract`ን ይተገብራል፤ መለያውን እና ፍሌጎቶቹን በ`Ctx::attr` አማካይነት ያነባል፤ መካከለኛው ማሽን ሲጫነው ከሌለ አዲስ ማንነት ይፈጠራል፣ ደንበኛው የሰጠቸው ኩኪዎችም አይታመኑም።

## አጠቃቀም

የሚከተለው ምሳሌ `examples/cookie.rs`ን ይወክላል።

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// የምሳሌ ማስተላለፊያ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match ctx.extract::<DeviceId>().await {
      Ok(device) => {
        let _ = tx.ok(&device.as_b64()).await;
      }
      Err(err) => {
        let _ = tx.send_state(err.0, err.1).await;
      }
    }
  }
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new()
      .put("/rpc", RpcService::new(Api))
      .layer(CookieI::new().with_domain(CookieDomain::AUTO_TLD));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

የተፈጠረው ዲስፓችር እሴቱን በ`Ext<DeviceId>` አማካይነት ወደ የንግድ ፈንክሽኑ ያስተላልፋል፤ `Ext` ወደ ኤክስትራክተሩ ይደረግሳል፦

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`፣ `with_name`፣ `with_domain`፣ `with_fixed_domain`፣ `with_renew_sec` እና `with_tld_level`፤ `hio_srv::Layer`ን ይተግብራል።
- `CookieDomain`: `AUTO_TLD`፣ `HOST_ONLY` እና `fixed`፤ ስሙ ሲያልቀር `CookieErr::BadDomain`ን ይመልሳል።
- `CookieErr`: ስሙ ወይም ዶሜኑ ሲያልቀር፣ ወይም የራስ-ሰር eTLD+1 ከ2 ላቤሎች በታች ሲኖር ይነሳል።
- `DeviceId`: `bin`፣ `as_b64`፣ `is_new` እና `is_renew`፤ `Extract`ን ይተግብራል።
- `DEVICE_ID_LEN`: የጥራት መለያው የባይት ርዝመት።
