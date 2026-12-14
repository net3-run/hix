[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![İngiliscə](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Sadələşdirilmiş çincə](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) üçün cihaz Cookie vasitəçisi və `DeviceId` çıxarıcısı.

Cihazlar daxil olmadan belə sabit təsadüfi identifikator əldə edə bilir. Vasitəçi marşrutlaşdırmadan əvvəl identifikatoru təhlil edir, buraxılış tarixi yeniləmə intervalını keçdikdə onu yenidən göndərir və nəticəni çıxarıcının oxuya biləcəyi şəkildə sorğu atributlarına yazır.

## Əsas xüsusiyyətlər

- Yalnız bir `i` Cookie istifadə olunur; dəyəri on altı bayt identifikatorun doldurulmasız base64url kodlaşdırması və ardınca üç bayt buraxılış tarixindən ibarətdir, ayırıcı simvol yoxdur. Dəyər daim iyirmi altı simvoldur; yeniləmə zamanı identifikator prefiksi dəyişməz, kənar proksi isə buna əsasən bir cihazı eyni arxa ucla bağlayır.
- Identifikator çatışmadıqda və ya qeyri-qanuni olduqda təsadüfi baytlarla əvəz olunur. Buraxılış tarixi çatışmadıqda və ya zədələndikdə identifikator saxlanılır, yalnız yenidən göndərmə baş verir; sonun zədələnməsi identifikatorun itirilməsinə səbəb olmur.
- Cookie-nin etibarlılıq müddəti dörd yüz gündür; `HttpOnly`, `Secure`, `Path=/` və `Partitioned` bayraqlarını daşıyır. Yeniləmə intervalı daxilində təkrar istifadə zamanı cavab başlığı yazılmır.
- Domen siyasəti avtomatik əsas domen, yoxlanmış sabit domen və yalnız host rejimlərini dəstəkləyir.
- `DeviceId` `hio_api_core::Extract`-i həyata keçirir və `Ctx::attr` vasitəsilə identifikatoru və bayraqları oxuyur; vasitəçi qoşulmadıqda yeni identifikator yaradır və müştəri Cookie-sinə etibar etmir.

## İstifadə

Aşağıdakı nümunə `examples/cookie.rs` faylına uyğundur.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Nümayiş paylayıcısı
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

Yaradılan paylayıcı dəyəri `Ext<DeviceId>` vasitəsilə biznes funksiyasına ötürür; `Ext` onu çıxarıcıya dereferans edir:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## İnterfeyslər

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` və `with_tld_level`; `hio_srv::Layer`-i həyata keçirir.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` və `fixed`; ad qeyri-qanuni olduqda `CookieErr::BadDomain` qaytarır.
- `CookieErr`: ad və ya domen qeyri-qanunidirsə, yaxud avtomatik əsas domenin etiket sayı 2-dən azdırsa.
- `DeviceId`: `bin`, `as_b64`, `is_new` və `is_renew`; `Extract`-i həyata keçirir.
- `DEVICE_ID_LEN`: ilkin identifikatorun bayt uzunluğu.
