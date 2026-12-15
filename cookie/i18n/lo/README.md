[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![ລິຂະສິດ](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ພາສາອັງກິດ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![ພາສາຈີນແບບງ່າຍ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

ມິດເວີແວຣຄຸກກີ້ຂອງອຸປະກອນ ແລະ ເຄື່ອງສະກັດ `DeviceId` ສຳລັບ [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

ອຸປະກອນຈະໄດ້ຮັບຕົວລະບຸສຸ່ມທີ່ຄົງທີ່ເຖິງແມ່ນບໍ່ໄດ້ລົງຊື່ເຂົ້າ. ມິດເວີແວຣຈະແກ້ໄຂຕົວລະບຸກ່ອນການສົ່ງຕໍ່, ອອກຕົວລະບຸໃໝ່ເມື່ອວັນທີອອກກຳນົດຜ່ານຊ່ວງເວລາການຕໍ່ອາຍຸ, ແລະ ຂຽນຜົນລັບລົງໃນຄຸນສົມບັດຂອງຄຳຮ້ອງຂໍເພື່ອໃຫ້ເຄື່ອງສະກັດອ່ານ.

## ຄຸນສົມບັດຫຼັກ

- ໃຊ້ຄຸກກີ້ `i` ພຽງໜ່ວຍດຽວ, ໂດຍມີຄ່າເປັນການເຂົ້າລະຫັດ base64url ແບບບໍ່ເພີ່ມເຕີມຂອງຕົວລະບຸຂະໜາດ 16 ໄບດຕາມດ້ວຍວັນທີອອກຂະໜາດ 3 ໄບ, ໂດຍບໍ່ມີຕົວແຍກ. ຄ່າດັ່ງກ່າວຈະມີ 26 ອັກສອນສະເໝີ; ຄ່າເລີ່ມຕົ້ນຂອງຕົວລະບຸຈະບໍ່ປ່ຽນແປງເມື່ອຕໍ່ອາຍຸ, ເຮັດໃຫ້พร็อกຊີທີ່ຢູ່ຕາມຂອບເຄືອຂ່າຍສາມາດຜູກອຸປະກອນໄວ້ກັບເບື້ອງຫຼັງດຽວກັນໄດ້.
- ຖ້າຕົວລະບຸຫາຍໄປ ຫຼື ບໍ່ຖືກຕ້ອງ, ຈະຖືກແທນທີ່ດ້ວຍໄບສຸ່ມ. ຖ້າວັນທີອອກຫາຍໄປ ຫຼື ສຳເລັດເສຍ, ຕົວລະບຸຈະຍັງຄົງຢູ່ ແລະ ຈະກະຕຸ້ນໃຫ້ອອກຕົວລະບຸໃໝ່ເທົ່ານັ້ນ; ການສຳເລັດເສຍຢູ່ສ່ວນທ້າຍຈະບໍ່ເຮັດໃຫ້ຕົວລະບຸຫາຍໄປ.
- ຄຸກກີ້ມີໄລຍະເວລາໃຊ້ງານ 400 ມື້ ໂດຍມີ `HttpOnly`, `Secure`, `Path=/`, ແລະ `Partitioned`. ໃນຊ່ວງເວລາການຕໍ່ອາຍຸ, ມັນຈະຖືກນຳໃຊ້ຄືນໂດຍບໍ່ຂຽນຫົວຂໍ້ຂອງການຕອບກັບ.
- ນະໂຍບາຍໂດເມນຮອງຮັບ eTLD+1 ແບບອັດຕະໂນມັດ, ໂດເມນຄົງທີ່ທີ່ໄດ້ຮັບການກວດສອບ, ແລະ ໂດເມນທີ່ເປັນຊື່ເຮັດໂສດ.
- `DeviceId` ປະຕິບັດຕາມ `hio_api_core::Extract`, ອ່ານຕົວລະບຸ ແລະ ແຜງໝາຍຜ່ານ `Ctx::attr`; ເມື່ອມິດເວີແວຣບໍ່ໄດ້ຕິດຕັ້ງ, ຈະສ້າງຕົວລະບຸໃໝ່ ແລະ ຄຸກກີ້ທີ່ລູກຄ້າສົ່ງມາຈະບໍ່ຖືກເຊື່ອຖື.

## ການນຳໃຊ້

ຕົວຢ່າງຕໍ່ໄປນີ້ສອດຄ່ອງກັບ `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ຕົວຈັດສັນສຳລັບສາທິດ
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

ຕົວ dispatcher ທີ່ສ້າງຂຶ້ນຈະສົ່ງຄ່າໄປຍັງຟັງຊັນທຸລະກິດຜ່ານ `Ext<DeviceId>`; `Ext` ຈະ dereference ໄປຫາ extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, ແລະ `with_tld_level`; ປະຕິບັດ `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, ແລະ `fixed`; ສົ່ງຄືນ `CookieErr::BadDomain` ເມື່ອຊື່ບໍ່ຖືກຕ້ອງ.
- `CookieErr`: ຖືກຍົກຂຶ້ນເມື່ອຊື່ ຫຼື domain ບໍ່ຖືກຕ້ອງ, ຫຼື eTLD+1 ອັດຕະໂນມັດມີ labels ໜ້ອຍກວ່າ 2 ລາຍການ.
- `DeviceId`: `bin`, `as_b64`, `is_new`, ແລະ `is_renew`; ປະຕິບັດ `Extract`.
- `DEVICE_ID_LEN`: ຄວາມຍາວເປັນ byte ຂອງຕົວລະບຸດິບ.
