[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![lisenziya](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![İngiliscə](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Sadələşdirilmiş Çin dili](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) üçün cihaz çərəzi orta qatı və `DeviceId` çıxarıcısı.

Cihaz giriş etmədən belə sabit təsadüfi identifikasiya əldə edir. Orta qat identifikasiyanı yönləndirmədən əvvəl müəyyənləşdirir, buraxılış tarixi yeniləmə intervalını keçdikdə onu yenidən buraxır və nəticəni çıxarıcının oxuması üçün sorğu atributlarına yazır.

## Əsas xüsusiyyətlər

- Tək bir `i` çərəzi istifadə olunur; dəyəri 16 baytlıq identifikasiya və 3 baytlıq buraxılış tarixinin padsız base64url kodlaşdırmasından ibarətdir və ayırıcı simvol yoxdur. Dəyər həmişə 26 simvoldur; identifikasiya prefiksi yeniləmə zamanı dəyişmir, bu da kənar proksilərin cihazı eyni backend-ə bağlamasına imkan verir.
- Yox olan və ya etibarsız identifikasiya təsadüfi baytlarla əvəz olunur. Yox olan və ya zədələnmiş buraxılış tarixi identifikasiyanı qoruyur və yalnız yenidən buraxmağı tetikləyir; son hissədəki zədələnmə identifikasiyanı itirmir.
- Çərəz 400 günlük etibarlılıq müddətinə malikdir və `HttpOnly`, `Secure`, `Path=/` və `Partitioned` atributlarına sahibdir. Yeniləmə intervalı daxilində cavab başlıqları yazılmadan yenidən istifadə olunur.
- Domen siyasəti avtomatik eTLD+1, təsdiqlənmiş sabit domen və yalnız hostu dəstəkləyir.
- `DeviceId` `hio_api_core::Extract` interfeysini həyata keçirir, identifikasiya və bayraqları `Ctx::attr` vasitəsilə oxuyur; orta qat quraşdırılmayıbса yeni identifikasiya yaradılır və müştəri tərəfindən təqdim olunan çərəzlərə etibar edilmir.

## İstifadə

Aşağıdakı nümunə `examples/cookie.rs` faylına uyğundur.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo yönləndirici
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

Yaranan dispatcher, qiyməti biznes funksiyasına `Ext<DeviceId>` vasitəsilə ötürür; `Ext` ekstraktora dereferans edir:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` və `with_tld_level`; `hio_srv::Layer`-i həyata keçirir.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` və `fixed`; ad etibarsız olduqda `CookieErr::BadDomain` qaytarır.
- `CookieErr`: ad və ya domen etibarsız olduqda, və ya avtomatik eTLD+1 2-dən az etiketə malik olduqda yaranır.
- `DeviceId`: `bin`, `as_b64`, `is_new` və `is_renew`; `Extract`-i həyata keçirir.
- `DEVICE_ID_LEN`: ilkin identifikatorun bayt uzunluğu.
