[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![እንግሊዝኛ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![ቀላል ቻይንኛ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) የመሣሪያ Cookie መካከለኛ ማሽን እና `DeviceId` አውጪ።

መሣሪያዎች ሳይገቡም የሚቀጥል የዘፈቀደ ማንነት ማግኘት ይችላሉ። መካከለኛው ማሽን ከመንገድ ማስተላለፍ በፊት ማንነቱን ይተነትናል፤ የታተመው ቀን ከዳግም ማውጫ ጊዜ በላይ ሲሆን እንደገና ይልካል፣ ውጤቱንም ለአውጪው እንዲያነበው በጥያቄው ባህሪያት ውስጥ ይጽፋል።

## ዋና ባህሪያት

- አንድ `i` Cookie ብቻ ይጠቀማል፤ እሱም ከአሥራ ስድስት ባይቶች የተወሰነ ማንነት በጥገና የሌለበት base64url ኢንኮዲንግ፣ ከዚያም ሦስት ባይቶች የታተመ ቀን ያካትታል፤ ምንም መለያ አይኖርም። እሱ ሁልጊዜ ሃያ ስድስት ፊደላት ይሆናል፤ የማንነት ፊት ለፊት በዳግም ማውጫ ጊዜ ሳይለወጥ ስለሚቆይ፣ የጠርዝ ፕሮክሲውም አንድን መሣሪያ ወደ ተመሳሳይ የኋላ ሥርዓት ያስገባዋል።
- ማንነት ሲጎድል ወይም ሕገወጥ ሲሆን በዘፈቀደ ባይቶች ይተካል። የታተመው ቀን ሲጎድል ወይም ሲበላሽ ማንነቱ ይቆያል፤ ዳግም ማውጫ ብቻ ይነሳል፣ የመጨረሻው ክፍል መበላሸትም ማንነቱን አያጣም።
- Cookie ለአራት መቶ ቀናት ይሠራል፤ `HttpOnly`፣ `Secure`፣ `Path=/` እና `Partitioned` ይዟል። በዳግም ማውጫ ጊዜ ውስጥ እንደገና ሲጠቀምበት በምላሽ ራስ ላይ አይጻፍም።
- የዶሜይን ፖሊሲው የራስ-ሰር ዋና ዶሜይን፣ የተረጋገጠ ቋሚ ዶሜይን እና የአካባቢ ማሽን ብቻን ይደግፋል።
- `DeviceId` የ`hio_api_core::Extract`ን ይተገብራል፤ `Ctx::attr`ን በመጠቀም ማንነቱን እና ምልክቶቹን ያነባል፤ መካከለኛው ማሽን ሳይገጠም ሲሆን አዲስ ማንነት ይፈጥራል፣ የደንበኛውን Cookieም አይተማመንም።

## አጠቃቀም

ከዚህ በታች ያለው ምሳሌ `examples/cookie.rs`ን ይወክላል።

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// የማከፋፈያ ማሽን ማሳያ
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

የተፈጠረው የማከፋፈያ ማሽን እሱን በ`Ext<DeviceId>` ወደ የንግድ ፈንክሽኖች ያስተላልፋል፤ `Ext` ደግሞ ወደ አውጪው ይገለጣል፦

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## መገናኛዎች

- `CookieI`፦ `new`፣ `with_name`፣ `with_domain`፣ `with_fixed_domain`፣ `with_renew_sec` እና `with_tld_level`፤ `hio_srv::Layer`ን ይተገብራል።
- `CookieDomain`፦ `AUTO_TLD`፣ `HOST_ONLY` እና `fixed`፤ ስሙ ሕገወጥ ሲሆን `CookieErr::BadDomain`ን ይመልሳል።
- `CookieErr`፦ ስሙ ወይም ዶሜይኑ ሕገወጥ ነው፣ ወይም የራስ-ሰር ዋና ዶሜይን ምልክቶች ከ2 ያነሱ ናቸው።
- `DeviceId`፦ `bin`፣ `as_b64`፣ `is_new` እና `is_renew`፤ `Extract`ን ይተገብራል።
- `DEVICE_ID_LEN`፦ የመጀመሪያው ማንነት የባይቶች ርዝመት።
