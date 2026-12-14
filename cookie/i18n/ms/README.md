[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Bahasa Cina Ringkas](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) perantara Cookie peranti dan pencabut `DeviceId`.

Peranti boleh memperoleh identiti rawak yang stabil walaupun tanpa log masuk. Perantara menyelesaikan identiti sebelum penghalaan laluan, mengeluarkan semula apabila tarikh penerbitan melebihi selang pembaharuan, dan menulis hasil ke dalam atribut permintaan untuk dibaca oleh pencabut.

## Ciri-ciri teras

- Hanya menggunakan satu Cookie `i`; nilainya ialah kod base64url tanpa padding bagi pengenal pasti enam belas byte, diikuti oleh tarikh penerbitan tiga byte, tanpa pemisah. Nilai ditetapkan kepada dua puluh enam aksara; awalan pengenal pasti tidak berubah semasa pembaharuan, membolehkan proxy tepi menetapkan satu peranti kepada backend yang sama.
- Apabila pengenal pasti tiada atau tidak sah, gantikan dengan byte rawak. Apabila tarikh penerbitan tiada atau rosak, kekalkan pengenal pasti dan hanya picu pengeluaran semula; kerosakan bahagian ekor tidak akan mengakibatkan kehilangan identiti.
- Tempoh sah Cookie ialah empat ratus hari, dengan `HttpOnly`, `Secure`, `Path=/` dan `Partitioned`. Penggunaan semula dalam selang pembaharuan tidak menulis header respons.
- Kaedah nama domain menyokong domain induk automatik, nama domain tetap yang telah disahkan, dan mod host sahaja.
- `DeviceId` melaksanakan `hio_api_core::Extract`, membaca pengenal pasti dan bendera melalui `Ctx::attr`; apabila perantara tidak dipasang, jana identiti baharu dan tidak mempercayai Cookie klien.

## Penggunaan

Contoh di bawah sepadan dengan `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstrasi pengedar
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

Pengedar yang dijana menggunakan `Ext<DeviceId>` untuk menghantar nilai kepada fungsi perniagaan; `Ext` akan dilewatkan kepada pencabut:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Antara muka

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` dan `with_tld_level`; melaksanakan `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` dan `fixed`; apabila nama tidak sah, kembalikan `CookieErr::BadDomain`.
- `CookieErr`: nama atau nama domain tidak sah, atau bilangan label domain induk automatik kurang daripada 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` dan `is_renew`; melaksanakan `Extract`.
- `DEVICE_ID_LEN`: panjang byte bagi pengenal pasti asal.
