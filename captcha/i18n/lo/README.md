[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![ຈີນ ສຳຫຼຸດ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

ຕົວດຶງຂໍ້ມູນຮັບຮູ້ການລອງໃຊ້ຄຳຢັ້ງຢືນຂອງ [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

ຫຼັງຈາກການເອີ້ນໃຊ້ສົ່ງຄືນສະຖານະຄຳຢັ້ງຢືນແລ້ວ, ໂບຣາວເຊີຈະນຳເອົາຂໍ້ມູນຮັບຮູ້ການຢັ້ງຢືນໄປໄວ້ໃນຮູບຫົວ `c` ເພື່ອລອງໃຊ້ໃໝ່. ຕົວດຶງຂໍ້ມູນຈະດີໂຄດຮູບຫົວນີ້ເປັນ `CaptchaToken`, ໂດຍທີ່ໂຕແກນ RPC ບໍ່ຈຳເປັນຕ້ອງຮູ້ຈັກຟີລດ້ານວິຊາການນີ້.

## ຈຸດເດັ່ນຫຼັກ

- ດີໂຄດຮູບຫົວ `c` ໃນຮູບແບບ base64url ທີ່ບໍ່ມີການເຕີມ, ໂດຍປະຕິເສດການເຕີມ, ອັກຂະຫຼະທີ່ບໍ່ກົງກັນ ແລະ ບິດທ້າຍທີ່ບໍ່ແມ່ນສູນ.
- ຖ້າບໍ່ມີຮູບຫົວນີ້, ຈະດຶງຂໍ້ມູນເປັນແທັກເວັງ; ຖ້າຮູບຫົວມີຢູ່ແຕ່ເປັນເວັງ ຫຼື ບໍ່ຖືກຕ້ອງ, ຈະສົ່ງຄືນ `State::ArgsInvalid`, ເຊິ່ງສາມາດແຍກສອງກໍລະນີນີ້ອອກຈາກກັນໄດ້.
- ເມື່ອບໍ່ມີຂໍ້ມູນຮັບຮູ້, `require` ຈະສົ່ງຄືນ `State::Captcha`; ຂໍ້ຜິດພາດສະຖານະນີ້ສາມາດປ່ຽນເປັນຜົນລັບດ້ານວິຊາການໃດໜຶ່ງໄດ້ໂດຍໃຊ້ `?`.
- `CAPTCHA_HEADER` ໃຫ້ຊື່ຂອງຮູບຫົວ, ເຊິ່ງເອື້ອອຳນວຍໃຫ້ CORS ໃຊ້ `allow_header` ແລະ ໃນການທົດສອບ.

## ການນຳໃຊ້

ຕົວຢ່າງຕໍ່ໄປນີ້ກົງກັບ `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ຕົວຢ່າງຕົວແຈກຈ່າຍ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ຟັງຊັນດ້ານວິຊາການ: ໃຊ້ `?` ເພື່ອສົ່ງຕໍ່ຂໍ້ມູນຮັບຮູ້ໂດຍກົງ
async fn verify(ctx: &Ctx) -> Result<Vec<u8>> {
  let token = ctx.extract::<CaptchaToken>().await?;
  Ok(token.require()?.to_vec())
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new().put("/rpc", RpcService::new(Api));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

ຕົວແຈກຈ່າຍທີ່ສ້າງຂຶ້ນຈະສົ່ງຂໍ້ມູນຮັບຮູ້ໄປໃຫ້ຟັງຊັນດ້ານວິຊາການໃນຮູບ `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

ເມື່ອຕິດຕັ້ງ `hio_srv_mw::Cors`, ໃຫ້ໃຊ້ `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ເພື່ອອະນຸຍາດຮູບຫົວຂອງຄຳຮ້ອງຂໍທີ່ລອງໃຊ້ໃໝ່.

## ໜ້າຕ່າງຕໍ່ລອງ

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ແລະ `require`; ປະຕິບັດ `Extract`.
- `CAPTCHA_HEADER`: ຊື່ຂອງຮູບຫົວຂອງຄຳຮ້ອງຂໍ.
