[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Bahasa Inggris](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Tionghoa Sederhana](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware cookie perangkat dan ekstraktor `DeviceId` untuk [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)

Sebuah perangkat memperoleh identitas acak yang stabil bahkan tanpa masuk. Middleware mengidentifikasi identitas sebelum perutean, menerbitkannya kembali ketika tanggal penerbitan melebihi interval pembaruan, dan menulis hasilnya ke atribut permintaan agar dapat dibaca oleh ekstraktor.

## Fitur Inti

- Digunakan satu cookie `i`, dengan nilai berupa enkoding base64url tanpa padding dari pengidentifikasi 16 byte yang diikuti oleh tanggal penerbitan 3 byte, tanpa pemisah. Nilainya selalu 26 karakter; awalan pengidentifikasi tetap tidak berubah saat pembaruan, memungkinkan proxy tepi untuk mengikat perangkat ke backend yang sama.
- Pengidentifikasi yang hilang atau tidak valid diganti dengan byte acak. Tanggal penerbitan yang hilang atau rusak mempertahankan pengidentifikasi dan hanya memicu penerbitan ulang; kerusakan di bagian akhir tidak menyebabkan kehilangan identitas.
- Cookie ini memiliki periode validitas 400 hari dengan `HttpOnly`, `Secure`, `Path=/`, dan `Partitioned`. Dalam interval pembaruan, cookie ini digunakan kembali tanpa menulis header respons.
- Kebijakan domain mendukung eTLD+1 otomatis, domain tetap yang divalidasi, dan hanya host.
- `DeviceId` mengimplementasikan `hio_api_core::Extract`, membaca pengidentifikasi dan flag melalui `Ctx::attr`; ketika middleware tidak dipasang, identitas baru dibuat dan cookie yang disediakan klien tidak dipercaya.

## Penggunaan

Contoh berikut sesuai dengan `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo dispatcher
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

Dispatcher yang dihasilkan meneruskan nilai ke fungsi bisnis melalui `Ext<DeviceId>`; `Ext` menunjuk ke extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, dan `with_tld_level`; mengimplementasikan `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, dan `fixed`; mengembalikan `CookieErr::BadDomain` ketika nama tidak valid.
- `CookieErr`: dipicu ketika nama atau domain tidak valid, atau eTLD+1 otomatis memiliki kurang dari 2 label.
- `DeviceId`: `bin`, `as_b64`, `is_new`, dan `is_renew`; mengimplementasikan `Extract`.
- `DEVICE_ID_LEN`: panjang byte dari pengidentifikasi mentah.
