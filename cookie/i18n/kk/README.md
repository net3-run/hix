[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Қытайша (жеңілдетілген)](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) құрамдас бөлімінің құрылғы Cookie аралық бағдарламасы мен `DeviceId` шығарғышы.

Құрылғы тіркелмеген кезде де тұрақты кездейсоқ сәйкестік ала алады. Аралық бағдарлама сәйкестікті талдауды маршрутқа дейін орындайды, жарамдылық күні жаңарту аралығынан асып кетсе, оны қайта жібереді және нәтижені сұрау сипаттарына жазып, шығарғыштың оқуына береді.

## Негізгі ерекшеліктері

- Бир ғана `i` Cookie қолданылады: мәні — он алты байттық идентификатордың толтырмасыз base64url кодтауы, содан кейін үш байттық жарамдылық күні келеді, аражік белгісі жоқ. Мән үнемі жиырма алты таңбадан тұрады; жаңарту кезінде идентификатордың префиксі өзгермейді, сондықтан шеткі прокси құрылғыны осы негізде бірдей артқы серверге бекітеді.
- Идентификатор табылмаса немесе жарамсыз болса, оны кездейсоқ байттармен алмастырады. Жарамдылық күні табылмаса немесе зақымданса, идентификатор сақталып қалады және тек қайта жіберу ғана іске қосылады; соңының зақымдануы сәйкестікті жоғалтпайды.
- Cookie жарамдылық мерзімі — төрт жүз күн; `HttpOnly`, `Secure`, `Path=/` және `Partitioned` белгілері бар. Жаңарту аралығы ішінде қайта пайдалану кезінде жауап басқарушысына жазылмайды.
- Домен саясаты автоматты негізгі доменді, тексерілген бекітілген доменді және тек хост режимін қолдайды.
- `DeviceId` модулі `hio_api_core::Extract` интерфейсін іске асырады және `Ctx::attr` арқылы идентификатор мен белгілерді оқиды; аралық бағдарлама қосылмаған кезде жаңа сәйкестік жасалады және клиент Cookie-іне сенілмейді.

## Пайдалану

Төмендегі мысал `examples/cookie.rs` файлына сәйкес келеді.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Дистрибулятор демонстрациясы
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

Жасалған дистрибулятор мәнді `Ext<DeviceId>` арқылы бизнес-функцияға береді, ал `Ext` оны шығарғышқа дейін дереференциялайды:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Интерфейстер

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` және `with_tld_level`; `hio_srv::Layer` интерфейсін іске асырады.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` және `fixed`; атау жарамсыз болса, `CookieErr::BadDomain` қатесін қайтарады.
- `CookieErr`: атау немесе домен жарамсыз болса, немесе автоматты негізгі доменнің белгілері саны 2-ден аз болса.
- `DeviceId`: `bin`, `as_b64`, `is_new` және `is_renew`; `Extract` интерфейсін іске асырады.
- `DEVICE_ID_LEN`: бастапқы идентификатордың байтпен өлшенген ұзындығы.
