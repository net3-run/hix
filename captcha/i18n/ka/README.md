[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ინგლისური](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![მარტივი ჩინური](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-ის კაპჩას ხელახლა მცდელობის ავტორიზაციის მონაცემთა გამომცემი.

მოწოდებას კაპჩას მდგომარეობის დაბრუნების შემდეგ, ბრაუზერი ვერიფიკაციის მოწმობას `c` თავში ათავსებს და ხელახლა ცდილობს. გამომცემი ამ თავს აკოდირებს `CaptchaToken`-ად, ამიტომ RPC-ის ბირთვს ამ ბიზნესფილდის ცოდნა არ სჭირდება.

## ძირითადი მახასიათებლები

- `c` თავს შევსების გარეშე base64url-ით აკოდირებს; უარყოფს შევსებას, არასტანდარტულ სიმბოლოებსა და არანულ ბოლო ბიტებს.
- თუ ეს თავი არ არის, გამომცემი ცარიელ ნიშნულს აბრუნებს; თუ თავი არსებობს, მაგრამ ცარიელი ან არასწორია, ბრუნდება `State::ArgsInvalid` — ორი შემთხვევა ერთმანეთისგან განსხვავდება.
- `require`, თუ ავტორიზაციის მოწმობა არ არის, ბრუნებს `State::Captcha`-ს; ამ მდგომარეობის შეცდომა `?`-ის მეშვეობით ნებისმიერ ბიზნესშედეგში გადაიქცევა.
- `CAPTCHA_HEADER` თავის სახელწოდებას აძლევს, რაც CORS-ის `allow_header`-ისა და ტესტირებისთვის მოხერხებულია.

## გამოყენება

ქვემოთ მოცემული მაგალითი შეესაბამება `examples/captcha.rs`-ს.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// დემო დისტრიბუტორი
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ბიზნესფუნქცია: `?`-ით ავტორიზაციის მოწმობის გადმოცემა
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

გამოწვეული დისტრიბუტორი ავტორიზაციის მოწმობას `Ext<CaptchaToken>`-ით ბიზნესფუნქციას უსცემს:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors`-ის ამაგრებისას `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` გამოიყენეთ, რომ ხელახლა მცდელობის მოწოდების თავი დაიშვას.

## ინტერფეისი

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` და `require`; ასევე ახორციელებს `Extract`-ს.
- `CAPTCHA_HEADER`: მოწოდების თავის სახელწოდება.
