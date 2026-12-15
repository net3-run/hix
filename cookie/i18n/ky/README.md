[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Англисче](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Жөнөкөйлөштүрүлгөн кытайча](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) үчүн курилма куки ортомчу программасы жана `DeviceId` экстрактору.

Курилма киргизүүсүз туруктуу кокус идентификация алат. Ортомчу программа идентификацияны жолдоо алдында аныктайт, чыгаруу датасы жаңыртуу аралыгын ашканда кайра чыгарат жана натыйжаны экстрактор окуусу үчүн сурам атрибуттарына жазат.

## Негизги өзгөчөлүктөр

- Бир гана `i` куки колдонулат; мааниси 16 байттык идентификациянын толтурулбаган base64url коддоосуна 3 байттык чыгаруу датасы кошулуп, бөлгүчсүз түзүлөт. Маани дайыма 26 белгиден турат; жаңыртууда идентификациянын префикси өзгөрбөйт, муну колдонуу менен четки проксилер курилманы ошол эле бэкендге беките алышат.
- Жок же жараксыз идентификация кокус байттар менен алмаштырылат. Жок же бузулган чыгаруу датасы идентификацияны сактап калып, кайра чыгарууну гана иштетет; акыркы бөлүгүндөгү бузулуу идентификацияны жоготпойт.
- Куки 400 күндүк жарактуулук мөөнөтүнө ээ жана `HttpOnly`, `Secure`, `Path=/`, `Partitioned` белгилери менен берилет. Жаңыртуу аралыгынын ичинде ал жооп баштыктарын жазбай эле кайра колдонулат.
- Домен саясаты автоматтык eTLD+1ди, текшерилген туруктуу доменди жана хост-гана режимин колдойт.
- `DeviceId` `hio_api_core::Extract` интерфейсин ишке ашырып, идентификацияны жана флагтарды `Ctx::attr` аркылуу окуп алат; ортомчу программа орнотулбаса жаңы идентификация жаратылат жана кардар берген кукилерге ишенбейт.

## Колдонуу

Төмөнкү мисал `examples/cookie.rs` файлына туура келет.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демо диспетчер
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

Жасалган диспетчер маанини бизнес функциясына `Ext<DeviceId>` аркылуу өткөрөт; `Ext` экстракторго айланып, аны ачат:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` жана `with_tld_level`; `hio_srv::Layer` классын ишке ашырат.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` жана `fixed`; аталышы туура эмес болсо, `CookieErr::BadDomain` кайтарат.
- `CookieErr`: аталышы же домен туура эмес болсо, же автоматтык eTLD+1 2ден аз белгиге ээ болсо, пайда болот.
- `DeviceId`: `bin`, `as_b64`, `is_new` жана `is_renew`; `Extract` классын ишке ашырат.
- `DEVICE_ID_LEN`: түз идентификатордун байттык узундугу.
