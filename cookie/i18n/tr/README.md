[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![İngilizce](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Basitleştirilmiş Çince](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) cihaz Cookie ara katmanı ve `DeviceId` çıkarıcısı.

Cihazlar oturum açmadan da istikrarlı bir rastgele kimlik elde edebilir. Ara katman, yönlendirmeden önce kimliği ayrıştırır; yayınlanma tarihi yenileme aralığını aştığında kimliği yeniden yazar ve sonucu, çıkarıcının okuyabilmesi için istek özniteliklerine yazar.

## Temel özellikler

- Yalnızca tek bir `i` Cookie kullanılır; değeri, on altı baytlık tanımlayıcının doldurmasız base64url kodlaması, ardından üç baytlık yayınlanma tarihi ve ayırıcı karakter içermez. Değer sabit olarak yirmi altı karakterdir. Tanımlayıcı ön eki yenileme sırasında değişmez; bu sayede uç ağ geçitleri bir cihazı aynı arka uca sabitler.
- Tanımlayıcı eksik veya geçersizse rastgele baytlarla değiştirilir. Yayınlanma tarihi eksik veya bozuksa tanımlayıcı korunur, yalnızca yeniden yazma tetiklenir; sonda hasar kimliğin kaybolmasına yol açmaz.
- Cookie'nin geçerlilik süresi dört yüz gündür; `HttpOnly`, `Secure`, `Path=/` ve `Partitioned` özniteliklerini içerir. Yenileme aralığı içinde yeniden kullanıldığında yanıt başlığı yazılmaz.
- Alan adı politikaları otomatik ana alan adını, doğrulanmış sabit alan adını ve yalnızca ana makineyi destekler.
- `DeviceId`, `hio_api_core::Extract` arayüzünü uygular; `Ctx::attr` üzerinden tanımlayıcıyı ve bayrakları okur. Ara katman yüklenmemişse yeni kimlik oluşturur ve istemci Cookie'lerine güvenmez.

## Kullanım

Aşağıdaki örnek `examples/cookie.rs` dosyasına karşılık gelir.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dağıtıcı gösterimi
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

Oluşturulan dağıtıcı, değeri `Ext<DeviceId>` aracılığıyla işlevsel fonksiyona iletir; `Ext`, çıkarıcıya referansını çözer:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Arayüz

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ve `with_tld_level`; `hio_srv::Layer` arayüzünü uygular.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ve `fixed`; ad geçersizse `CookieErr::BadDomain` döndürür.
- `CookieErr`: Ad veya alan adı geçersiz, ya da otomatik ana alan adının etiket sayısı 2'den az.
- `DeviceId`: `bin`, `as_b64`, `is_new` ve `is_renew`; `Extract` arayüzünü uygular.
- `DEVICE_ID_LEN`: Orijinal tanımlayıcının bayt uzunluğu.
