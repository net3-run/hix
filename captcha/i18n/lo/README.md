[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![ລິຂະສິດ](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ພາສາອັງກິດ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![ພາສາຈີນແບບງ່າຍ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

ຕົວດຶງຂໍ້ມູນຢັ້ງຢືນເພື່ອລອງເຮັດໃໝ່ການກວດສອບເພື່ອໃຊ້ໃນ [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

ຫຼັງຈາກທີ່ການເອີ້ນສົ່ງຄືນສະຖານະກວດສອບແລ້ວ, ບໂຣເຈີຈະລອງເຮັດໃໝ່ໂດຍໃຊ້ຂໍ້ມູນຢັ້ງຢືນໃນເສັ້ນຫົວຂໍ້ `c`. ຕົວດຶງຈະແກ້ໄຂເສັ້ນຫົວຂໍ້ນັ້ນໃຫ້ເປັນ `CaptchaToken`, ດັ່ງນັ້ນນິ້ວຄີ້ RPC ຈຶ່ງບໍ່ຈຳເປັນຕ້ອງຮູ້ເລື່ອງຂໍ້ມູນທາງທຸລະກິດຂໍ້ນີ້.

## ຄຸນສົມບັດຫຼັກ

- ແກ້ໄຂເສັ້ນຫົວຂໍ້ `c` ໃນຮູບແບບ base64url ທີ່ບໍ່ມີການເພີ່ມຕົວເຕັມ, ໂດຍຈະປະຕິເສດການເພີ່ມຕົວເຕັມ, ຕົວອັກສອນທີ່ບໍ່ກ່ຽວຂ້ອງ ແລະ ບິດຕອນທ້າຍທີ່ບໍ່ແມ່ນສູນ.
- ເມື່ອບໍ່ມີເສັ້ນຫົວຂໍ້, ການດຶງຂໍ້ມູນຈະໃຫ້ຄ່າສັນຍາລັກ none; ເມື່ອມີເສັ້ນຫົວຂໍ້ແຕ່ເປັນວ່າງເປົ່າ ຫຼື ຜິດຮູບແບບ, ຈະສົ່ງຄືນ `State::ArgsInvalid` — ສອງກໍລະນີນີ້ສາມາດແຍກອອກຈາກກັນໄດ້.
- `require` ຈະສົ່ງຄືນ `State::Captcha` ເມື່ອບໍ່ມີຂໍ້ມູນຢັ້ງຢືນ; ຂໍ້ຜິດພາດສະຖານະນີ້ສາມາດປ່ຽນເປັນຜົນລັບທາງທຸລະກິດໃດໆໄດ້ໂດຍໃຊ້ `?`.
- CAPTCHA_HEADER ໃຫ້ຊື່ເຊີງຫົວຂໍ້ສຳລັບໃຊ້ກັບ CORS `allow_header` ແລະໃນການທົດສອບ.

## ການໃຊ້ງານ

ຕົວຢ່າງລຸ່ມນີ້ກົງກັບ `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ຕົວຈັດສັນສຳລັບການສາທິດ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ຟັງຊັນທຸລະກິດ: ສົ່ງຂໍ້ມູນຢັ້ງຢືນຜ່ານ `?`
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

ຕົວຈັດສັນທີ່ສ້າງຂຶ້ນຈະສົ່ງຂໍ້ມູນຢັ້ງຢືນໄປຫາຟັງຊັນທຸລະກິດຜ່ານ `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

ເມື່ອຕິດຕັ້ງ `hio_srv_mw::Cors`, ໃຫ້ໃຊ້ `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ເພື່ອອະນຸຍາດ header ຂໍ້ມູນການຂໍໃຫ້ລອງໃໝ່.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, ແລະ `require`; ປະຕິບັດຕາມ `Extract`.
- `CAPTCHA_HEADER`: ຊື່ຂອງ header ຂໍ້ມູນການຂໍ.
