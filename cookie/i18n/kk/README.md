[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![лицензия](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Ағылшын](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Жеңілдетілген қытай тілі](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) үшін арналған құрылғы cookie-ақпаратының ортақ бағдарламалық құралы және `DeviceId` экстракторы.

Құрылғы кіру жүйесіне кірмеген жағдайда да тұрақты кездейсоқ сәйкестік алады. Ортақ бағдарламалық құрал сәйкестікті бағыттау алдында анықтайды, шығарылған күні жаңарту аралығынан асып кеткенде оны қайта шығарады және нәтижені экстрактор оқитын сұрау атрибуттарына жазып қояды.

## Негізгі мүмкіндіктер

- Бір ғана `i` cookie-ақпараты қолданылады. Оның мәні 16 байттық идентификатордың толтырылмаған base64url кодтауы мен 3 байттық шығарылған күнінен тұрады және бөліну белгісі жоқ. Мән әрқашан 26 таңбадан тұрады; жаңарту кезінде идентификатордың алдыңғы бөлігі өзгермейді, сондықтан шеткі проксерлер құрылғыны бір бэкэндке бекіте алады.
- Жоқ немесе жарамсыз идентификатор кездейсоқ байттармен алмастырылады. Жоқ немесе бұзылған шығарылған күн идентификаторды сақтап қалады және тек қайта шығаруды іске қосады; соңындағы бұзылу сәйкестікті жоғалтпайды.
- Cookie-ақпараттың жарамдылық мерзімі 400 күн, оған `HttpOnly`, `Secure`, `Path=/` және `Partitioned` белгілері қойылады. Жаңарту аралығы ішінде ол жауап тақырыптарын жазбай қайта пайдаланылады.
- Домен саясаты автоматты eTLD+1, тексерілген тұрақты домен және тек хост режимдерін қолдайды.
- `DeviceId` классы `hio_api_core::Extract` интерфейсін іске асырып, идентификатор мен белгілерді `Ctx::attr` арқылы оқиды; егер ортақ бағдарламалық құрал орнатылмаған болса, жаңа сәйкестік жасалады және клиенттен келген cookie-ақпараттар сенімсіз деп есептеледі.

## Пайдалану

Төмендегі мысал `examples/cookie.rs` файлына сәйкес келеді.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демо-диспетчер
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

Жасалған диспетчер мәнді бизнес-функцияға `Ext<DeviceId>` арқылы өткізеді; `Ext` экстракторға дерекеренцирленеді:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` және `with_tld_level`; `hio_srv::Layer` интерфейсіне сәйкес келеді.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` және `fixed`; атау жарамсыз болса, `CookieErr::BadDomain` қатесін қайтарады.
- `CookieErr`: атау немесе домен жарамсыз болғанда, немесе автоматты eTLD+1 2-ден аз белгіге ие болғанда тасталатын қате.
- `DeviceId`: `bin`, `as_b64`, `is_new` және `is_renew`; `Extract` интерфейсіне сәйкес келеді.
- `DEVICE_ID_LEN`: бастапқы идентификатордың байттық ұзындығы.
