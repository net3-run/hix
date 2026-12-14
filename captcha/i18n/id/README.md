[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inggris](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Mandarin](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Ekstraktor kredensial percobaan ulang CAPTCHA dari [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Setelah pemanggilan mengembalikan status CAPTCHA, peramban memasukkan kredensial verifikasi ke dalam header `c` untuk mencoba ulang. Ekstraktor mendekode header tersebut menjadi `CaptchaToken`, sehingga inti RPC tidak perlu mengenali bidang bisnis ini.

## Fitur utama

- Mendekode header `c` sebagai base64url tanpa padding, serta menolak padding, karakter tak dikenal, dan bit akhir yang bukan nol.
- Saat header tersebut tidak ada, ekstraktor mengembalikan token kosong; saat header ada tetapi kosong atau tidak valid, ia mengembalikan `State::ArgsInvalid`. Kedua kondisi ini dapat dibedakan.
- `require` mengembalikan `State::Captcha` saat tidak ada kredensial. Kesalahan status ini dapat dikonversi ke hasil bisnis apa pun menggunakan `?`.
- `CAPTCHA_HEADER` menyediakan nama header, sehingga memudahkan penggunaan `allow_header` pada CORS dan pengujian.

## Penggunaan

Contoh berikut sesuai dengan `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstrasi penyalur
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Fungsi bisnis: meneruskan kredensial secara transparan dengan `?`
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

Penyalur yang dihasilkan menyerahkan kredensial ke fungsi bisnis dalam bentuk `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Saat memasang `hio_srv_mw::Cors`, gunakan `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` untuk mengizinkan header permintaan percobaan ulang.

## Antarmuka

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, dan `require`; mengimplementasikan `Extract`.
- `CAPTCHA_HEADER`: nama header permintaan.
