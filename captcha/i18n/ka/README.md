[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![лиценция](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ინგლისური](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![სამარტივო ჩინური](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

CAPTCHA-ის გადამოწმების კრედიტალების გამომყოფი [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-ისთვის.

როდესაც მოწოდება CAPTCHA-ს სტატუსს აბრუნებს, ბრაუზერი ხელახლა ცდილობს მოწოდებას გადამოწმების კრედიტალებით `c` ჰედერში. გამომყოფი ამ ჰედერს `CaptchaToken`-ად ახსნის, ამიტომ RPC-ის ბირთვს ამ ბიზნესმინდობის ცოდნა არ სჭირდება.

## ძირითადი შესაძლებლობები

- ახსნის `c` ჰედერს, როგორც შეუვსებელ base64url-ს, და უარყოფს შევსებას, უცხო სიმბოლოებსა და ნულოვანზე განსხვავებულ ბოლო ბიტებს.
- თუ ჰედერი არ არსებობს, გამომოყვანა none მარკერს აბრუნებს; თუ ჰედერი არის, მაგრამ ცარიელი ან არასწორად ფორმატირებულია, აბრუნებს `State::ArgsInvalid`-ს — ეს ორი შემთხვევა ერთმანეთისგან განსხვავდება.
- `require` აბრუნებს `State::Captcha`-ს, როდესაც კრედიტალები არ არსებობს; ამ სტატუსის შეცდომა `?`-ს მეშვეობით ნებისმიერ ბიზნესშედეგად გარდაქმნება შესაძლებელია.
- `CAPTCHA_HEADER` აძლევს ჰედერის სახელს, რომელიც გამოიყენება CORS-ის `allow_header`-თან და ტესტებში.

## გამოყენება

ქვემოთ მოცემული მაგალითები შეესაბამება `examples/captcha.rs`-ს.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// დემო დისპეტჩერი
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ბიზნესფუნქცია: კრედიტალების გადაცემა `?`-ს მეშვეობით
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

გენერირებული დისპეტჩერი კრედიტალებს ბიზნესფუნქციას `Ext<CaptchaToken>`-ს მეშვეობით უგზავნის:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

როდესაც ათავსებთ `hio_srv_mw::Cors`-ს, გამოიყენეთ `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`, რათა დაუშვათ გადმოწერის მოთხოვნის ჰედერი.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` და `require`; ახორციელებს `Extract`-ს.
- `CAPTCHA_HEADER`: მოთხოვნის ჰედერის სახელი.
