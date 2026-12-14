[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inggris](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Tionghoa Sederhana](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware Cookie perangkat dan ekstraktor `DeviceId` dari [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Perangkat dapat memperoleh identitas acak yang stabil bahkan tanpa login. Middleware mengurai identitas sebelum perutean, mengirim ulang Cookie jika tanggal penerbitan telah melewati interval perpanjangan, lalu menulis hasilnya ke atribut permintaan agar dapat dibaca oleh ekstraktor.

## Fitur utama

- Hanya menggunakan satu Cookie `i`, nilainya berupa enkodean base64url tanpa padding untuk pengenal 16 byte, diikuti tanggal penerbitan 3 byte, tanpa pemisah. Nilai selalu terdiri dari 26 karakter; awalan pengenal tetap tidak berubah saat perpanjangan, sehingga proxy tepi dapat mengikat satu perangkat ke backend yang sama.
- Jika pengenal hilang atau tidak sah, diganti dengan byte acak. Jika tanggal penerbitan hilang atau rusak, pengenal tetap dipertahankan dan hanya memicu pengiriman ulang; kerusakan pada bagian akhir tidak menyebabkan kehilangan identitas.
- Cookie berlaku selama 400 hari, dengan atribut `HttpOnly`, `Secure`, `Path=/`, dan `Partitioned`. Selama interval perpanjangan, nilai yang sama digunakan kembali tanpa menulis ulang header respons.
- Strategi domain mendukung domain utama otomatis, domain tetap yang telah diverifikasi, dan mode hanya host.
- `DeviceId` mengimplementasikan `hio_api_core::Extract`, membaca pengenal dan flag melalui `Ctx::attr`; jika middleware belum dipasang, identitas baru dibuat tanpa mempercayai Cookie dari klien.

## Penggunaan

Contoh berikut sesuai dengan `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstrasi dispatcher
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

Dispatcher yang dihasilkan meneruskan nilai ke fungsi bisnis melalui `Ext<DeviceId>`, di mana `Ext` akan melakukan dereferensi ke ekstraktor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Antarmuka

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, dan `with_tld_level`; mengimplementasikan `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, dan `fixed`; mengembalikan `CookieErr::BadDomain` jika nama tidak sah.
- `CookieErr`: Nama atau domain tidak sah, atau jumlah label domain utama otomatis kurang dari 2.
- `DeviceId`: `bin`, `as_b64`, `is_new`, dan `is_renew`; mengimplementasikan `Extract`.
- `DEVICE_ID_LEN`: Panjang byte pengenal asli.
