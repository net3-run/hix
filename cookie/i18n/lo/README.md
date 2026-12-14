[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ອັງກິດ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![ຈີນງ່າຍ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ເປັນມິດເດວແວ Cookie ສຳລັບອຸປະກອນ ແລະ ຕົວສະກັດ `DeviceId`.

ອຸປະກອນສາມາດໄດ້ຮັບຕົວລະບຸສຸ່ມທີ່ຄົງທີ່ໄດ້ແມ່ນແຕ່ໃນຂະນະທີ່ຍັງບໍ່ໄດ້ລອກອິນ. ມິດເດວແວຈະແກ້ໄຂຕົວລະບຸກ່ອນການສົ່ງຕໍ່ເສັ້ນທາງ, ສົ່ງຄືນໃໝ່ເມື່ອວັນທີອອກໃບຢັ້ງຢືນຜ່ານໄລຍະເວລາຕໍ່ອາຍຸໄປແລ້ວ, ແລະ ຂຽນຜົນລັບລົງໃນຄຸນສົມບັດຂອງຄຳຮ້ອງຂໍ ເພື່ອໃຫ້ຕົວສະກັດອ່ານໄດ້.

## ຈຸດເດັ່ນຫຼັກ

- ຊູພຽງ Cookie `i` ໜ່ວຍດຽວ, ເຊິ່ງມີຄ່າເປັນການເຂົ້າລະຫັດ base64url ແບບບໍ່ມີການເຕີມຂອງຕົວລະບຸຂະໜາດສິບຫົກໄບ, ຕາມດ້ວຍວັນທີອອກໃບຢັ້ງຢືນສາມໄບ ໂດຍບໍ່ມີຕົວແຍກ. ຄ່າຈະມີຄວາມຍາວຄົງທີ່ 26 ອັກສອນ, ສ່ວນຕົ້ນຂອງຕົວລະບຸຈະບໍ່ປ່ຽນແປງເມື່ອຕໍ່ອາຍຸ, proxy ຂອບເຄືອຈະຖືອຸປະກອນໄວ້ກັບບັກເອນດໂຕດຽວກັນອີງຕາມຄ່ານີ້.
- ຕົວລະບຸຫາຍໄປ ຫຼື ບໍ່ຖືກຕ້ອງ ຈະຖືກແທນດ້ວຍໄບສຸ່ມ. ຖ້າວັນທີອອກໃບຢັ້ງຢືນຫາຍໄປ ຫຼື ຂັດຂວາງ ຈະຍັງຄົງຮັກສາຕົວລະບຸໄວ້ ແລະ ສົ່ງຜົນໃຫ້ສົ່ງຄືນໃໝ່ພຽງຢ່າງດຽວ; ການຂັດຂວາງຢູ່ສ່ວນທ້າຍຈະບໍ່ເຮັດໃຫ້ຕົວລະບຸຫາຍໄປ.
- Cookie ມີອາຍຸ 400 ມື້ ແລະ ມີ `HttpOnly`, `Secure`, `Path=/` ແລະ `Partitioned`. ຖ້າໃຊ້ຊ້ຳພາຍໃນໄລຍະເວລາຕໍ່ອາຍຸ ຈະບໍ່ຂຽນຫົວຂໍ້ຕອບກັບ.
- ນະໂຍບາຍໂດເມນຮອງຮັບໂດເມນຫຼັກອັດຕະໂນມັດ, ໂດເມນຄົງທີ່ທີ່ຜ່ານການກວດສອບແລ້ວ ແລະ ໂໝດສະເພາະ host.
- `DeviceId` ປະຕິບັດ `hio_api_core::Extract`, ອ່ານຕົວລະບຸກັບສັນຍານຜ່ານ `Ctx::attr`; ຖ້າບໍ່ໄດ້ຕິດຕັ້ງມິດເດວແວ ຈະສ້າງຕົວລະບຸໃໝ່ ແລະ ບໍ່ໄວ້ໃຈ Cookie ຈາກລູກຄ້າ.

## ການນຳໃຊ້

ຕົວຢ່າງຕໍ່ໄປນີ້ສອດຄ່ອງກັບ `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ຕົວຢ່າງຜູກແຈກ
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

ຜູກແຈກທີ່ສ້າງຂຶ້ນຈະສົ່ງຄ່າໄປໃຫ້ຟັງຊັນທຸລະກິດຜ່ານ `Ext<DeviceId>`, ໂດຍ `Ext` ຈະດີຣີເຟີເຣັນຊ໌ໄປຍັງຕົວສະກັດ:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## ຕົວຕີ

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ແລະ `with_tld_level`; ປະຕິບັດ `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ແລະ `fixed`; ຖ້າຊື່ບໍ່ຖືກຕ້ອງ ຈະສົ່ງຄືນ `CookieErr::BadDomain`.
- `CookieErr`: ຊື່ ຫຼື ໂດເມນບໍ່ຖືກຕ້ອງ, ຫຼື ຈຳນວນທາງແຍກຂອງໂດເມນຫຼັກອັດຕະໂນມັດໜ້ອຍກວ່າ 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` ແລະ `is_renew`; ປະຕິບັດ `Extract`.
- `DEVICE_ID_LEN`: ຄວາມຍາວເປັນໄບຂອງຕົວລະບຸດັ້ງເດີມ.
