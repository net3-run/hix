[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware cookie peranti dan pengekstrak `DeviceId` untuk [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Peranti memperoleh identiti rawak yang stabil walaupun tanpa log masuk. Middleware menyelesaikan identiti sebelum penghantaran laluan, mengeluarkan semula apabila tarikh terbit melebihi selang pembaharuan, dan menulis keputusan ke dalam atribut permintaan untuk dibaca oleh pengekstrak.

## Ciri Teras

- Satu cookie `i` digunakan, dengan nilai kodan base64url tanpa padan bagi penegetap 16-bait diikuti tarikh terbit 3-bait, tanpa pemisah. Nilai sentiasa 26 aksara; awalan penegetap kekal tidak berubah pada pembaharuan, membolehkan proxy tepi mengikat peranti ke backend yang sama.
- Penegetap yang tiada atau tidak sah digantikan dengan bait rawak. Tarikh terbit yang tiada atau rosak mengekalkan penegetap dan hanya mencetuskan pengeluaran semula; kerosakan di hujung tidak memudarkan identiti.
- Cookie ini mempunyai tempoh saiz 400 hari dengan `HttpOnly`, `Secure`, `Path=/`, dan `Partitioned`. Dalam selang pembaharuan, ia digunakan semula tanpa menulis pengepala respons.
- Dasar domain menyokong eTLD+1 automatik, domain tetap yang disahkan, dan hos sahaja.
- `DeviceId` melaksanakan `hio_api_core::Extract`, membaca penegetap dan bendera melalui `Ctx::attr`; apabila middleware tidak dipasang, identiti baharu dijana dan cookie yang disumbangkan oleh klien tidak dipercayai.

## Penggunaan

Contoh di bawah sepadan dengan `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Penyalur demo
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

Dispatcher yang dijana menghantar nilai kepada fungsi perniagaan melalui `Ext<DeviceId>`; penyahrujukan `Ext` menghasilkan extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, dan `with_tld_level`; melaksanakan `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, dan `fixed`; mengembalikkan `CookieErr::BadDomain` apabila nama tidak sah.
- `CookieErr`: dibangkitkan apabila nama atau domain tidak sah, atau eTLD+1 automatik mempunyai lebih sedikit daripada 2 label.
- `DeviceId`: `bin`, `as_b64`, `is_new`, dan `is_renew`; melaksanakan `Extract`.
- `DEVICE_ID_LEN`: panjang bait pengecam mentah.
