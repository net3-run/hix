# hio_api_core

ສ້າງຂຶ້ນເທິງ hio single-core runtime ແລະ ເຄື່ອງຈັກ RPC ສະຕຣີມມິງແບບບາດຈາກ [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), ຢູ່ເທິງ [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

ຄຳຮ້ອງຂໍ PUT ໜຶ່ງເອກະລັກຈະພາຫາບາດຂອງການເອີ້ນທີ່ເຂົ້າລະຫັດດ້ວຍ icode. ເຊີບເວີຈະດຳເນີນການເອີ້ນຍ່ອຍທັງໝົດໄປພ້ອມກັນເທິງ core ທີ່ຮັບການເຊື່ອມຕໍ່ ແລະ ຂຽນຜົນລັບລົງໃນສະຕຣີມການຕອບກັບທີ່ມີການກຳນົດໂຄງສ້າງຢ່າງຊັດເຈນຕາມລຳດັບການສຳເລັດ; ການເອີ້ນແຕ່ລະອັນຍັງສາມາດສົ່ງຂໍ້ມູນຢ່າງຕໍ່ເນື່ອງໄດ້. ເມື່ອບາດນັ້ນມີການເອີ້ນທີ່ຂຽນແຖວຫົວຂໍ້ການຕອບກັບ, ແຖວຫົວຂໍ້ຈະຖືກຖ້າໄວ້ຈົນກວ່າການເອີ້ນທີ່ຂຽນແຖວຫົວຂໍ້ອັນສຸດທ້າຍຈະສຳເລັດ, ແລ້ວຈຶ່ງສົ່ງອອກມາພ້ອມກັນ.

## ຄຸນສົມບັດຫຼັກ

- ສ່ວນບໍດີຂອງຄຳຮ້ອງຂໍແມ່ນ `CallLi`; ລິສຕ໌ຂະໜານກັນແຕ່ລະອັນຈະໃຫ້ລຳດັບຂອງການເອີ້ນ, ລະຫັດຟັງຊັນ ແລະ ອາກຸແມນຕ໌ຂໍ້ມູນເຂົ້າທີ່ເຂົ້າລະຫັດດ້ວຍ icode; ໃນຂະນະທີ່ແກ້ໄຂລະຫັດ, ຈະກວດສອບວ່າຄວາມຍາວຂອງພວກມັນກົງກັນ, ລຳດັບຂອງການເອີ້ນບໍ່ເປັນສູນ ແລະ ເປັນເອກະລັກ, ແລະ ຈຳນວນບາດພ້ອມທັງຂີດຈຳກັດໄບຕ໌ຖືກປະຕິບັດຕາມ; ສ່ວນບໍດີຂອງຄຳຮ້ອງຂໍທີ່ເກີນຂີດຈຳກັດຈະຖືກປະຕິເສດກ່ອນທີ່ການແກ້ໄຂລະຫັດແບບແຖວຈະຈັດສັນໜ່ວຍຄວາມຈຳ.
- ສະຕຣີມການຕອບກັບໃຊ້ການກຳນົດໂຄງສ້າງຢ່າງຊັດເຈນພາຍໃນສ່ວນບໍດີແບບ chunked ຂອງ HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; ລຳດັບຂອງການເອີ້ນເລີ່ມຈາກ 1, ໂດຍ 0 ຖືກຈອງໄວ້ສຳລັບຂໍ້ຜິດພາດຂອງໂປຣໂຕຄອລໃນລະດັບບາດ; ການວິເຄາະບໍ່ຂຶ້ນກັບຂອບເຂດຂອງແພັກເກັດໃນຊັ້ນການສົ່ງຂໍ້ມູນ; ຈຳນວນຖ້ວນຄວາມຍາວປ່ຽນແປງໃຊ້ LEB128 ແບບກະທັດຮັດ, ແລະ ການເຂົ້າລະຫັດທີ່ບໍ່ແມ່ນແບບຕ່ຳສຸດເຊິ່ງເກີນຄວາມກວ້າງຂອງຈຳນວນຖ້ວນ ຫຼື ໃຊ້ໄບຕ໌ຊ້ຳຊ້ອນຈະຖືກປະຕິເສດວ່າເປັນຂໍ້ຜິດພາດຂອງໂປຣໂຕຄອລ.
- ການວິເຄາະໂຄງສ້າງຝຣາມໃຊ້ບັບເຟີການຕອບກັບໂດຍກົງໂດຍບໍ່ມີການກັອບປີ້ສ່ວນບໍດີ, ເຮັດໃຫ້ຜູ້ເອີ້ນສາມາດອ່ານຝຣາມຕາມລຳດັບທີ່ມາເຖິງ. ເມື່ອການແກ້ໄຂລະຫັດລົ້ມເຫຼວ, ຄາຣເຊີຂອງຜູ້ເອີ້ນຈະບໍ່ຖືກຍ້າຍໄປ.
- ລະຫັດສະຖານະລວມມີ ສຳເລັດ, ເຂົ້າສູ່ການສະຕຣີມ, ຈົບສະຕຣີມ, ຂໍ້ຜິດພາດທາງທຸລະກິດ, ລະຫັດກວດສອບ, ບໍ່ໄດ້ຮັບການຢືນຢັນຕົວຕົນ, ບໍ່ໄດ້ຮັບອະນຸຍາດ, ຖືກຈຳກັດອັດຕາ, ຫາຟັງຊັນບໍ່ເຫັນ, ຂໍ້ມູນເຂົ້າບໍ່ຖືກຕ້ອງ, ເກີນຂີດຈຳກັດຂອງບາດ, ຂໍ້ຜິດພາດພາຍໃນ ແລະ ຂໍ້ຜິດພາດຂອງ middleware.
- ແບບຈຳລອງຂໍ້ຜິດພາດແຍກສະຖານະຂອງ framework ອອກຈາກຂໍ້ຜິດພາດທາງທຸລະກິດທີ່ມີປະເພດຢ່າງເຂັ້ມງວດ. ຂໍ້ຜິດພາດທາງທຸລະກິດສາມາດປ່ຽນແປງໂດຍອັດຕະໂນມັດດ້ວຍ `?`; ລະຫັດສະຖານະສາມາດສົ່ງກັບໄປໂດຍບໍ່ມີຫຍັງ ຫຼື ມີສ່ວນບໍດີທີ່ເຂົ້າລະຫັດຕິດໄປນຳ. ສະຖານະທີ່ສົ່ງກັບໄປໂດຍ extractors ກໍສາມາດປ່ຽນເປັນປະເພດຂໍ້ຜິດພາດທາງທຸລະກິດໃດໜຶ່ງໄດ້.
- ການເອີ້ນຍ່ອຍພ້ອມກັນພາຍໃນ batch ດຽວກັນຈະແບ່ງປັນ context ຂອງ request. ຕົວສະກັດຂໍ້ມູນທີ່ກຳນົດເອງຈະຖືກ cache ຕາມປະເພດ: ເມື່ອມີການເອີ້ນຍ່ອຍຫຼາຍອັນສະກັດຂໍ້ມູນປະເພດດຽວກັນພ້ອມກັນ, `from_ctx` ຈະຖືກເຮັດວຽກພຽງຄັ້ງດຽວ ແລະ ອັນທີ່ເຫຼືອຈະລໍຖ້າເພື່ອນຳໃຊ້ຜົນທີ່ໄດ້ຮັບ. ການເກີດຂໍ້ຜິດພາດກໍແບ່ງປັນໃນທຳນອງດຽວກັນ; ຖ້າ task ສະກັດຂໍ້ມູນຖືກຍົກເລີກ, ຜູ້ລໍຖ້າຈະໄດ້ຮັບຂໍ້ຜິດພາດນັ້ນ ແທນທີ່ຈະຄ້າງຢູ່ເລື້ອຍໆ.
- `Ctx::attr` ເປີດໃຫ້ເຂົ້າເຖິງ attribute ຂອງ request ທີ່ middleware ໄດ້ຕິດຕັ້ງໄວ້, ເຮັດໃຫ້ຕົວ `Extract` ຈາກພາຍນອກສາມາດອ່ານຂໍ້ມູນເຫຼົ່ານັ້ນໄດ້ ໂດຍທີ່ kernel ບໍ່ຈຳເປັນຕ້ອງຮູ້ກ່ຽວກັບ field ທາງທຸລະກິດໃດໆ. Cookie ຂອງອຸປະກອນ, ລະຫັດກວດສອບ ແລະ IP ຂອງລູກຄ້າທີ່ໄດ້ຮັບຄວາມໄວ້ວາງໃຈຖືກສະໜອງໂດຍ [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) ແລະ [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) ຕາມລຳດັບ.
- ຈຸດຂັດຂວາງການຂຽນ header ຖືກກຳນົດຕອນ compile ຜ່ານ signature: ຖ້າ batch ບໍ່ມີການເອີ້ນທີ່ຂຽນ header, header ຂອງ response ຈະຖືກສົ່ງທັນທີ. ຖ້າມີ, ການເອີ້ນຍ່ອຍທັງໝົດຈະຖືກດຳເນີນພ້ອມກັນກ່ອນ, result frame ຈາກການເອີ້ນທົ່ວໄປຈະຖືກຖ້າໄວ້, ແລະ ເມື່ອການເອີ້ນທີ່ຂຽນ header ອັນສຸດທ້າຍສຳເລັດ, header ຈະຖືກລວມເຂົ້າກັນ ແລະ ສົ່ງອອກພ້ອມກັນໃນຄັ້ງດຽວ. ຈຸດຂັດຂວາງນີ້ຈະຖືກແກ້ໄຂຜ່ານ `Drop` ຂອງ sender ຂອງການເອີ້ນ, ດັ່ງນັ້ນ header ຈະຍັງຄົງຖືກສົ່ງອອກເຖິງແມ່ນວ່າການເອີ້ນທີ່ຂຽນ header ຈະ panic ຫຼືຖືກຍົກເລີກກໍຕາມ.
- ການເອີ້ນຈະຖືກປິດຫຼັງຈາກ termination frame ຂອງມັນ; ການສົ່ງຊ້ຳໃໝ່ທີ່ເກີດຂຶ້ນຕໍ່ຈາກນັ້ນຈະຖືກລະເລີຍ.
- ອິນເຕີເຟດສະຕຣມຝັ່ງເຊີບເວີຈະສົ່ງ entry ຢ່າງຕໍ່ເນື່ອງຜ່ານ `StreamTx`; ເມື່ອລູກຄ້າຕັດການເຊື່ອມຕໍ່ ເຊິ່ງເຮັດໃຫ້ channel ພື້ນຖານຖືກປິດ, ການສົ່ງຈະຄືນຄ່າຂໍ້ຜິດພາດທັນທີ ເພື່ອໃຫ້ task ທາງທຸລະກິດສາມາດອອກຈາກໄດ້.
- state ທັງໝົດໃຊ້ `Rc`, `Cell` ແລະ `RefCell`; ບໍ່ມີການນຳໃຊ້ lock ຂ້າມ core, ການດຳເນີນການແບບ atomic ຫຼື boxed future ເລີຍ.

## ການນຳໃຊ້

ຕົວຢ່າງດ້ານລຸ່ມນີ້ສອດຄ່ອງກັບ `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// ສະແດງໃຫ້ເຫັນເຖິງ dispatcher
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, func_id: u32) -> bool {
    func_id == 2
  }

  async fn call(
    &self,
    ctx: Rc<Ctx>,
    func_id: u32,
    _call_id: u32,
    arg: Vec<u8>,
    tx: FrameTx,
  ) {
    match func_id {
      1 => {
        let _ = tx.reply(echo(&arg)).await;
      }
      2 => {
        SetCookie::new(Rc::clone(&ctx)).set_max("sid", "token");
        let _ = tx.ok(&"ເຂົ້າສູ່ລະບົບແລ້ວ").await;
      }
      3 => {
        let stream = tx.stream_tx::<u32>();
        for item in [1, 2, 3] {
          if stream.send(&item).await.is_err() {
            return;
          }
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      4 => {
        let _ = tx.reply(profile(&ctx).await).await;
      }
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

// ດຶງອອກຜູ້ໃຊ້ທີ່ເຂົ້າສູ່ລະບົບເທື່ອໜຶ່ງຕໍ່ໜຶ່ງຊຸດ
struct AuthUser {
  name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Some(name) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

// ສະແດງໃຫ້ເຫັນຂໍ້ຜິດພາດທາງທຸລະກິດ
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// ຟັງຊັນທຸລະກິດ: `?` ສົ່ງຕໍ່ສະຖານະຂອງຕົວດຶງອອກໄປສູ່ `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// ສົ່ງຄືນພາລາມິເຕີ UTF-8
fn echo(arg: &[u8]) -> Result<String> {
  Ok(from_utf8(arg).unwrap_or_default().to_owned())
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

`Extract::from_ctx` ສົ່ງຄືນ `Result` ຂອງ crate; `Ctx::extract` ສົ່ງຄືນ `StatusErr`. ການປ່ຽນຮູບທັງສອງນີ້ຊ່ວຍໃຫ້ຟັງຊັນທຸລະກິດໃຊ້ `?` ເພື່ອສົ່ງຕໍ່ຂໍ້ຜິດພາດໂດຍກົງ, ບໍ່ວ່າມັນຈະສົ່ງຄືນ `Result<T>` ຫຼື `Result<T, BizErr>`

## ສ່ວນຕໍ່ໄຂ

- `RpcHandler`: `writes_head` ແລະ `call`; ລະຫັດທີ່ສ້າງຂຶ້ນຈະດຳເນີນການຈັດສົ່ງສຳລັບແຕ່ລະກຸ່ມຟັງຊັນ.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; ດຳເນີນການ `Handler` ແລະສາມາດຕິດຕັ້ງໂດຍກົງເທິງ `Router::put` ໂດຍມີຊັ້ນ middleware ເພີ່ມເຕີມຢູ່ເທິງ.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` ແລະ `Ext`: ສັນຍາສຳລັບຕົວດຶງອອກທີ່ກຳນົດເອງ ແລະ ປະເພດ wrapper ສຳລັບຟັງຊັນທຸລະກິດ.
- `SetHeader`: ເພີ່ມເສັ້ນຫົວຂໍ້ການຕອບ ແລະ ປ່ຽນແປງລະຫັດສະຖານະ. `SetCookie`: ເພີ່ມ cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, ເຊິ່ງສົ່ງຟຣູມ `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: ລະຫັດສະຖານະ, ຕົວພາຂໍ້ຜິດພາດ, ສະຖານະຂອງຕົວດຶງອອກ ແລະ ຊື່ເອີ້ນອື່ນຂອງ result.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, ແລະ `decode_frame_li`: ການເຂົ້າລະຫັດ/ຖອດລະຫັດຟຣູມການຕອບ, ເຊິ່ງ `FrameRef` ຍືມບັບເຟີຕົ້ນສະບັບໂດຍບໍ່ມີການຄັດລອກ.
- `CallLi` ແລະ `RpcCfg`: ການຂໍຊຸດຄຳຮ້ອງທຸກທີ່ມີຂໍ້ຈຳກັດກ່ຽວກັບຈຳນວນການເອີ້ນ, ຄວາມຍາວ, ແລະ ຂະໜາດຂອງ body ຄຳຮ້ອງທຸກດິບ.
