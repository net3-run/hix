[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Жөнөкөй кытайча](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) модулунун түзмөк Cookie ортомчу коду жана `DeviceId` чыгаруучусу.

Түзмөк кирбеген учурда да туруктуу кокусунан түзүлгөн идентификацияны ала алат. Ортомчу код маршруттоодон мурун идентификацияны талдап, чыгаруу датасы кайра жаңыртуу аралыгынан ашса кайра жөнөтөт жана натыйжаны сурамдын касиеттерине жазып, чыгаруучу окуп алуу үчүн коюп коёт.

## Негизги өзгөчөлүктөр

- Бир гана `i` Cookie колдонулат. Мааниси он алты байттык идентификатордун толтуруусуз base64url коддоштурулушунан жана андан кийинки үч байттык чыгаруу датасынан турат, бөлгүч белги жок. Маани дайыма жыйырма алты белгиден турат; кайра жаңыртууда идентификатордун префикси өзгөрбөйт, ошондуктан четки прокси бир түзмөктү ушул эле арткы серверге байлайт.
- Идентификатор жок же жараксыз болсо кокусунан түзүлгөн байттар менен алмаштырылат. Чыгаруу датасы жок же бузулган болсо идентификатор сакталып, болгону кайра жөнөтүү ишке ашырылат; акыркы бөлүктүн бузулушу идентификацияны жоготконго алып келбейт.
- Cookie төрт жүз күнгө жарактуу, `HttpOnly`, `Secure`, `Path=/` жана `Partitioned` белгилери менен. Кайра жаңыртуу аралыгында кайра колдонулганда жооптун башкаруу бөлүгүнө жазылбайт.
- Домен стратегиясы автоматтык негизги доменди, текшерилген туруктуу доменди жана болгону хостту колдойт.
- `DeviceId` `hio_api_core::Extract` интерфейсин ишке ашырып, `Ctx::attr` аркылуу идентификаторду жана белгилерди окуп алат; ортомчу код байланбаганда жаңы идентификация түзүлүп, кардардын Cookie маалыматына ишенилбейт.

## Колдонуу

Төмөнкү мисал `examples/cookie.rs` файлга туура келет.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Дистрибуторду көрсөтүү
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

Түзүлгөн дистрибутор маанини `Ext<DeviceId>` аркылуу бизнес-функцияга өткөрөт, `Ext` аны чыгаруучуга чейин ачат:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Интерфейстер

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` жана `with_tld_level`; `hio_srv::Layer` интерфейсин ишке ашырат.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` жана `fixed`; аталыш жараксыз болсо `CookieErr::BadDomain` кайтарат.
- `CookieErr`: аталыш же домен жараксыз, же автоматтык негизги домендин белгилеринин саны 2ден аз.
- `DeviceId`: `bin`, `as_b64`, `is_new` жана `is_renew`; `Extract` интерфейсин ишке ашырат.
- `DEVICE_ID_LEN`: түпнуска идентификатордун байттык узундугу.
