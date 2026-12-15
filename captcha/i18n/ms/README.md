[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Pengekstrai kelayakan percubaan semula captcha untuk [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Setelah panggilan mengembalikkan status captcha, pelayar membuat percubaan semula dengan kelayakan pengesahan dalam header `c`. Pengekstrai tersebut membodek header tersebut kepada `CaptchaToken`, maka teras RPC tidak perlu sedar tentang medan perniagaan ini.

## Ciri-ciri Inti

- Membodek header `c` sebagai base64url tanpa padding, menolak padding, aksara asing, dan bit hujung bukan sifar.
- Apabila header tiada, pengekstrakan menghasilkan penanda none; apabila header wujud tetapi kosong atau tidak sah, ia mengembalikkan `State::ArgsInvalid` — kedua-dua kes ini boleh dibezakan.
- `require` mengembalikkan `State::Captcha` apabila tiada kelayakan; ralat status ini boleh ditukarkan kepada mana-mana keputusan perniagaan melalui `?`.
- `CAPTCHA_HEADER` menyediakan nama header untuk kegunaan dengan CORS `allow_header` dan dalam ujian.

## Penggunaan

Contoh di bawah sepadan dengan `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Pempengagih demo
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Fungsi perniagaan: luluskan kelayakan melalui `?`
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

Pempengagih yang dijana menyerahkan kelayakan kepada fungsi perniagaan melalui `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Semi memuatkan `hio_srv_mw::Cors`, gunakan `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` untuk membenarkan pengepala permintaan cubaan semula.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, dan `require`; melaksanakan `Extract`.
- `CAPTCHA_HEADER`: nama pengepala permintaan.
