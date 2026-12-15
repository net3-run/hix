[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![lisans](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![İngilizce](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Basitleştirilmiş Çince](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) için cihaz çerezi orta katmanı ve `DeviceId` çıkarıcısı.

Bir cihaz, oturum açmadan bile kararlı rastgele bir kimlik alır. Orta katman, yönlendirmeden önce kimliği çözer; ihraç tarihi yenileme aralığını aştığında kimliği yeniden düzenler ve sonucu çıkarıcının okuyabilmesi için istek niteliklerine yazar.

## Temel Özellikler

- Tek bir `i` çerezi kullanılır; değeri, 16 baytlık bir tanımlayıcının dolgusuz base64url kodlamasının ardından 3 baytlık bir ihraç tarihini içerir ve ayraç kullanılmaz. Değer her zaman 26 karakterdir; tanımlayıcı öneki yenilemede değiştirilmez, bu da uç vekillerin cihazı aynı arka uca sabitlemesine olanak tanır.
- Eksik veya geçersiz bir tanımlayıcı rastgele baytlarla değiştirilir. Eksik veya bozuk bir ihraç tarihi tanımlayıcıyı korur ve yalnızca yeniden düzenlemeyi tetikler; sonda oluşan bozulma kimliği kaybettirmez.
- Çerezin 400 günlük geçerlilik süresi vardır ve `HttpOnly`, `Secure`, `Path=/` ile `Partitioned` özniteliklerini içerir. Yenileme aralığı içinde yanıt başlıkları yazılmadan yeniden kullanılır.
- Alan adı politikası otomatik eTLD+1'i, doğrulanmış sabit bir alan adını ve yalnızca ana makine modunu destekler.
- `DeviceId`, `hio_api_core::Extract` uygulamasını uygular; tanımlayıcıyı ve bayrakları `Ctx::attr` üzerinden okur. Orta katman yüklenmemişse yeni bir kimlik üretilir ve istemci tarafından sağlanan çerezlere güvenilemez.

## Kullanım

Aşağıdaki örnek `examples/cookie.rs` dosyasına karşılık gelir.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo dağıtıcı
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

Oluşturulan dağıtıcı, değeri `Ext<DeviceId>` aracılığıyla işlevsel fonksiyona iletir; `Ext`, çıkarıcıya dereference edilir:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ve `with_tld_level`; `hio_srv::Layer` arayüzünü uygular.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ve `fixed`; ad geçersiz olduğunda `CookieErr::BadDomain` döndürür.
- `CookieErr`: ad veya alan adı geçersiz olduğunda ya da otomatik eTLD+1'in 2'den az etiketi olduğunda tetiklenir.
- `DeviceId`: `bin`, `as_b64`, `is_new` ve `is_renew`; `Extract` arayüzünü uygular.
- `DEVICE_ID_LEN`: ham tanımlayıcının bayt uzunluğu.
