[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Китайский](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Извлечатель токена повторной попытки капчи из [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

После того как вызов вернул статус капчи, браузер помещает токен проверки в заголовок `c` для повторной попытки. Извлечатель декодирует этот заголовок в `CaptchaToken`; ядру RPC не нужно знать о этом прикладном поле.

## Основные особенности

- Декодирует заголовок `c` как base64url без дополнения; дополнения, посторонние символы и ненулевые хвостовые биты отклоняются.
- При отсутствии заголовка извлекается пустой маркер; если заголовок присутствует, но пуст или некорректен, возвращается `State::ArgsInvalid` — эти два случая различимы.
- `require` возвращает `State::Captcha` при отсутствии токена; эту ошибку статуса можно преобразовать в любой прикладной результат через `?`.
- `CAPTCHA_HEADER` задаёт имя заголовка, что удобно для `allow_header` в CORS и для тестирования.

## Использование

Следующий пример соответствует файлу `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демонстрационный диспетчер
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Прикладная функция: передаёт токен через `?`
async fn verify(ctx: &Ctx) -> Result<Vec<u8>> {
  let token = ctx.extract::<CaptchaToken>().await?;
  Ok(token.require()?.to_vec())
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

Сгенерированный диспетчер передаёт токен в прикладную функцию как `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

При подключении `hio_srv_mw::Cors` используйте `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`, чтобы разрешить заголовок повторной попытки.

## Интерфейс

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` и `require`; реализует `Extract`.
- `CAPTCHA_HEADER`: имя заголовка запроса.
