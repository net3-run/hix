# hio_api

ເຄື່ອງມືຮາກຖານແບບເອກະພາບສຳລັບ HTTP (HTTP/1.1, HTTP/2, HTTP/3), ການເກັບ cache ຄັດສະເນດແບບໄດນາມິກ, ແລະ ການປະມວນຜົນແບບກຸ່ມຜ່ານ streaming ທີ່ສ້າງຂຶ້ນເທິງ thread-local async runtime ຂອງ hio ແລະ codec ແບບ columnar binary ຂອງ [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

ທຸກຄຳຮ້ອງ RPC ຈະໃຊ້ PUT ເປັນເອກະພາບ; ຂໍ້ມູນເຂົ້າ, ຂໍ້ມູນອອກ, ແລະ ຂໍ້ຜິດພາດທາງທຸລະກິດ ທັງໝົດຈະຖືກ encode ດ້ວຍ icode. ຄຳຮ້ອງດຽວສາມາດຮອງຮັບການເອີ້ນໃຊ້ພ້ອມກັນແບບ multiplexed ແລະ ການດັນຂໍ້ມູນແບບ streaming ຈາກຝັ່ງ server, ພ້ອມທັງ enum ແບບ incremental ແລະ ໂມດູນການເອີ້ນໃຊ້ຈາກຝັ່ງ browser ຈະຖືກສ້າງອັດຕະໂນມັດຜ່ານການ scan ທີ່ອີງຕາມຂໍ້ກຳນົດ (convention) ເທົ່ານັ້ນ ໂດຍບໍ່ໃຊ້ macro.

## ເປົ້າໝາຍການອອກແບບ

- ເຊີເວີຫຼາຍໂປຣໂຕຄອລແບບເອກະພາບ: HTTP/1.1 ຖືກໃຫ້ເປັນຄ່າດື່ມ, ໃນຂະນະທີ່ TLS, HTTP/2 (QUIC ທີ່ພັດທະນາເອງຢ່າງເຕັມທີ່), ແລະ HTTP/3 ຖືກເປີດໃຊ້ງານຕາມຄວາມຕ້ອງການຜ່ານ features, ເຊິ່ງສະແດງອອກເປັນ abstraction ທີ່ສອດຄ່ອງກັນຂອງການໂຍກ route ແລະ ການຕອບກັບແບບ streaming.
- ພື້ນຖານບໍ່ມີ lock ແບບ thread-local: ສືບທອດແບບຈຳລອງ event-loop ສະເພາະແຕ່ລະ core ຂອງ hio; ເສັ້ນທາງ hot ບໍ່ມີ lock ຂ້າມ core, ການດຳເນີນການ atomic, ຫຼື ການຫໍ່ dynamic-dispatch, ແລະ ຂະບວນ middleware ຖືກ monomorphized ໃນຂັ້ນຕອນ compile.
- ການປະມວນຜົນແບບກຸ່ມ ແລະ ການ streaming ແບບ multiplex: ຮອງຮັບການຕິດ middleware ທີ່ເປັນເອກະລາດເທິງ routes. ການເອີ້ນໃຊ້ routes ເດີມັນພ້ອມກັນຈະຖືກຈັບຄູ່ເຂົ້າໃນ PUT ດຽວ; ເຊີເວີຈະດຳເນີນການພ້ອມກັນ ແລະ ຂຽນຄືນຕາມລຳດັບທີ່ສຳເລັດຜ່ານການ streaming ທີ່ມີ frame ກຳນົດຢ່າງຊັດເຈນ, ພ້ອມທັງຮອງຮັບການ push ຈາກເຊີເວີຢ່າງຕໍ່ເນື່ອງສຳລັບການເອີ້ນໃຊ້ດຽວ.
- ກົນໄກ write-head barrier: ຫຸນເກີນເອີດໂຄດຈະກວດສອບ interface signatures ໃນຂັ້ນຕອນ compile ເພື່ອຊອກຫາ SetCookie ຫຼື SetHeader ແລະ ສ້າງ RpcHandler::writes_head. ເຊີເວີຈະລັງເລື່ອການ flush response headers ຈົນກວ່າການເອີ້ນໃຊ້ write-head ທັງໝົດສຳເລັດ, ຈາກນັ້ນລວມ headers ເຂົ້າກັນ ແລະ ຕໍ່ເສັ້ນ streaming output ຕໍ່.
- cache ແບບໄດນາມິກບໍ່ມີ lock ໃນ core ດຽວ: ໂຫຼດຕາມຄວາມຕ້ອງການໂດຍອີງໃສ່ SNI ແລະ ລວມ request ທີ່ເຂົ້າມາພ້ອມກັນ, ຮອງຮັບການແບ່ງປັນ wildcard ແລະ callbacks ເມື່ອໝົດອາຍຸ. ຕົວຢ່າງ cache ດຽວກັນຈະອອກທັງການຕັ້ງຄ່າເຊີເວີ TCP ແລະ QUIC ຕາມ ALPN ຕາມລຳດັບ.
- ການເກີນເອີດໂຄດແບບອີງໃສ່ຂໍ້ກຳນົດລ້ວນ ແລະ ບໍ່ມີ macro: ໃຊ້ການ parse ສີນຕັກສຸດ Rust ເພື່ອກວດສອບໄດເຣັກທໍີຂໍ້ກຳນົດ ແລະ ຟັງຊັນ async ທີ່ເປີດສາທາລະນະ, ຮັກສາລາຍການຟັງຊັນໄວ້ເທື່ອລະສ່ວນດ້ວຍ ID ທີ່ບໍ່ນຳໃຊ້ຊ້ຳ ແລະ dispatcher, ພ້ອມທັງສ້າງ JS modules ທີ່ສາມາດ tree-shake ໄດ້ ແລະ ການປະກາດ type ເຕັມ ຕາມຄວາມຕ້ອງການ ເຊິ່ງສອດຄ່ອງກັບ [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- ການຈັດກຸ່ມອັດຕະໂນມັດແບບລຽບງ່າຍ ແລະ ການລອງໃໝ່ CAPTCHA: ໂຣຕິນຂອງເບຣາວເຊີຈະຈັດກຸ່ມ microtask ໂດຍອັດຕະໂນມັດຕາມແຕ່ລະເສັ້ນທາງ; ການເອີ້ນສະຕຣີມຢູ່ຝັ່ງເຊີບເວີຈະຖືກສົ່ງແຍກຕ່າງຫາກ ແລະ ຮອງຮັບການຍົກເລີກ. ເມື່ອລະຫັດສະຖານະ CAPTCHA ຖືກກະຕຸ້ນ, ໜ້າຕ່າງປັອບອັບຈະບໍ່ຖືກລວມເຂົ້າກັນ—ແຕ່ລະການເອີ້ນຈະຖືກລອງໃໝ່ເປັນເອກະລາດ ໂດຍຂໍ້ມູນຢັ້ງຢືນຈະຖືກສົ່ງຄືນຜ່ານຮີດເດີຂອງຄຳຮ້ອງຂໍ.
- ການເລີ່ມໃໝ່ແບບບໍ່ຂັດຂວາງ ແລະ ການປິດໂຕແບບສະຫງົບ: ປະສານລະບົບສັນຍານ ShutdownFlag ສຳລັບການປິດຢ່າງຄ່ອຍເປັນຄ່ອຍໄປ, ແລະ ສະໜອງຂັ້ນຕອນການເລີ່ມໃໝ່ແບບຮ້ອນທີ່ບໍ່ເຮັດໃຫ້ເກີດການສູນເສຍແພັກເກັດເທິງ Linux ໂດຍປະສານງານກັບ systemd, ກວມເອົາການຍ້າຍຜ່ານ TCP ແລະ ການກຳນົດເສັ້ນທາງ QUIC ໃນລະດັບ kernel ໂດຍອີງໃສ່ການເຂົ້າລະຫັດ DCID.

## ການຈັດລຽງໂມດູນ

ພື້ນທີ່ວຽກນີ້ມີພຽງຊຸດ RPC ໃນລະດັບເທິງເທົ່ານັ້ນ:

- core (hio_api_core): ເຄີເນລການປະມວນຜົນແບບກຸ່ມດ້ວຍສະຕຣີມທີ່ອີງໃສ່ icode, ກຳນົດການຈັດ
- cookie (hio_api_cookie): ເຄື່ອງມືກາງ Cookie ຂອງອຸປະກອນ ແລະ ຜູ້ສະກັດ DeviceId; Cookie i ໜ່ວຍດຽວພາຫາຜູ້ລະບຸທີ່ມີຄວາມຍາວຄົງທີ່ ແລະ ວັນທີອອກ.
- captcha (hio_api_captcha): ຜູ້ສະກັດຂໍ້ມູນຮັບຮອງການລອງໃຊ້ Captcha ໃໝ່, ໂດຍຖອດລະຫັດ base64url ທີ່ບໍ່ມີການເຕີມເສີມໃນຫົວຂໍ້ c.
- gen (hio_api_gen / hio-api-gen): ເຄື່ອງມື CLI ສຳລັບການສະແກນໄຊຕາກຳ Rust ແລະ ການສ້າງລະຫັດ ທີ່ວິເຄາະຂໍ້ມູນເຂົ້າຜ່ານ clap_args ແລະ ຜະລິດ Func enum ທີ່ມີຄວາມໝັ້ນຄົງແບບຄ່ອຍເປັນຄ່ອຍໄປ, ຜູ້ຈັດສົ່ງຝ່າຍເຊີບເວີ, ໂມດູນໂຄເດັກຝ່າຍໜ້າ, ແລະ ການປະກາດປະເພດ.
- js: ເວລາເຮັດວຽກຝ່າຍເບຣົາເຊີ _.js, ທີ່ສະໜອງຄิวກຳລັງເຊື່ອມກັນໂດຍອັດຕະໂນມັດແບບ microtask, ການວິເຄາະເຟຣມແບບສະຕຣີມ, ການລອງໃຊ້ Captcha ໃໝ່ແບບເປັນເອກະລາດ, ແລະ ຫຸກສຳລັບລະຫັດສະຖານະ.

## ປະສົດສະບາຍຂອງຝ່າຍຫຼັງ

### ການກຳນົດອິນເຕີເຟດແບບອີງໃສ່ຂໍ້ຕົກລົງລ້ວນ ແລະ ບໍ່ໃຊ້ແມໂຄໂຣ

ໂດຍປະຕິບັດຕາມຂໍ້ຕົກລົງໂຟລເດີຂອງ [hpc](https://github.com/i18n-site/hpc), ຊັບໂມດູນສາທາລະນະພາຍໃຕ້ໂຟລເດີຫຼັກຈະຖືກສະແກນ ແລະ ສອດຄ່ອງກັບກຸ່ມເສັ້ນທາງ; ແຟງຊັນ async ສາທາລະນະພາຍໃນຊັບໂມດູນຈະຖືກເປີດໃຊ້ໂດຍກົງເປັນອິນເຕີເຟດ ໂດຍບໍ່ຈຳເປັນຕ້ອງໃຊ້ແອນໂຕເຕຊັນ procedural-macro ກັບແຟງຊັນທຸລະກິດ.

ຕົວຢ່າງ, ການຈັບຄູ່ໂຟລເດີເປັນດັ່ງນີ້:

- pub mod pub_api ໃນ api/mod.rs ຖືກເປີດໃຊ້ເປັນໂມດູນການຈັດສົ່ງ gen::pub_api
- pub async fn signin ໃນ api/auth.rs ຖືກເປີດໃຊ້ເປັນອິນເຕີເຟດພາຍໃຕ້ກຸ່ມນັ້ນ.

ພາລາມິເຕີຈະຖືກຈັດປະເພດໂດຍອັດຕະໂນມັດຕາມປະເພດໃນຂະນະວິເຄາະໄຊຕາກຳ:

- ພື້ນຖານ ແລະ ເຄື່ອງມືຂອງເຟມເວີກ, ເຊິ່ງລວມມີ &Ctx, SetCookie, SetHeader, ແລະ StreamTx, ຈະບໍ່ຖືກລວມເຂົ້າໃນລາຍການພາລາມິເຕີຝ່າຍໜ້າ.
- ຕົວສະກັດຖືກປະກາດຢ່າງເປັນເອກະພາບຜ່ານ Ext, ຕົວຢ່າງ Ext(user): Ext<AuthUser>; ປະເພດທຸລະກິດໃຊ້ເສັ້ນທາງເຕັມ, ຕົວຢ່າງ Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, ເຊິ່ງຖືກສະກັດໂດຍອັດຕະໂນມັດໂດຍ context ດ້ານເຊີບເວີ.
- ພາລາມິເຕີທີ່ເຫຼືອທັງໝົດຖືກຈັບຄູ່ກັບຂໍ້ມູນເຂົ້າຂອງການເອີ້ນໃນດ້ານໜ້າຕາມລຳດັບການປະກາດ, ໂດຍຂໍ້ມູນທັງໝົດຖືກສົ່ງເປັນ icode.

ຕົວຢ່າງຟັງຊັນທຸລະກິດ:

```rust
use hio_api_core::{Ext, Result, SetCookie, State, StreamTx};
use icode::{Decode, Encode};

#[derive(Encode, Decode)]
ໂຄງສ້າງ User {
  id: u64,
  name: String,
}

#[derive(Encode, Decode)]
ເອນຸມ SigninErr {
  BadPassword,
  Locked,
}

// ການເອີ້ນແບບດຽວ: ຫຼີກລ່ຽງພາລາມິເຕີທຳມະດາທີສອງເມື່ອບໍ່ຈຳເປັນຕ້ອງໃຊ້ປະເພດຂໍ້ຜິດພາດທີ່ກຳນົດເອງ.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// ຕົວສະກັດທີ່ກຳນົດເອງ ແລະ ຂໍ້ຜິດພາດທຸລະກິດທີ່ມີປະເພດແຂງ.
ຟັງຊັນ profile ແບບ async {
  user: Ext<AuthUser>,
  ip: Ext<hio_srv_mw::Ip>,
) -> Result<User, SigninErr> {
  let _ = ip;
  Ok(User {
    id: user.id,
    name: user.name,
  })
}

// ອິນເຕີເຟສ Write-head: ຖືກກຳນົດເປັນ true ໃນ writes_head ທີ່ສ້າງຂຶ້ນເມື່ອ signature ມີ SetCookie ຫຼື SetHeader
ຟັງຊັນ signin ແບບ async {
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // ສົ່ງຄືນລະຫັດສະຖານະ CAPTCHA ພ້ອມກັບຂໍ້ມູນສຳລັບການທ້າທາຍທີ່ເລືອກໄດ້.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // ຂໍ້ຜິດພາດທຸລະກິດຖືກປ່ຽນເປັນຟຣຳຂໍ້ຜິດພາດທີ່ມີປະເພດແຂງໂດຍອັດຕະໂນມັດຜ່ານ ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// ການສົ່ງຂໍ້ມູນແບບສະຕຣີມມິງດ້ານເຊີບເວີ: ສົ່ງຂໍ້ມູນຢ່າງຕໍ່ເນື່ອງຜ່ານ StreamTx.
ຟັງຊັນ complete ແບບ async {
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // ເມື່ອລູກຄ້າຕັດການເຊື່ອມຕໍ່, send ຈະສົ່ງຄືນຂໍ້ຜິດພາດ; ອອກທັນທີ ແລະ ປ່ອຍໜ້າທີ່ດ້ານເທິງ.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### ຕົວສະກັດ ແລະ ການເກັບຄ່າໄວ້ໃນກຸ່ມ

ການເອີ້ນທີ່ເກີດຂຶ້ນພ້ອມກັນໃນກຸ່ມດຽວກັນຈະແບ່ງປັນ context ຂອງການຮ້ອງຂໍ Ctx. ເມື່ອຕົວສະກັດທີ່ກຳນົດເອງດຳເນີນການຕາມ Extract ແລ້ວ, ມັນຈະຖືກເກັບໄວ້ໃນ context ຂອງ thread ໃນກຸ່ມນັ້ນໂດຍໃຊ້ TypeId, ເຊິ່ງຊ່ວຍປ້ອງກັນບໍ່ໃຫ້ການເອີ້ນຍ່ອຍທີ່ເກີດຂຶ້ນພ້ອມກັນຫຼາຍຄັ້ງສຳຫຼວດສະຖານະການລອກອິນ ຫຼື ຖານຂໍ້ມູນຊ້ຳຊ້ອນ.

```rust
use hio_api_core::{Ctx, Extract, Result, State};

ໂຄງສ້າງ AuthUser {
  id: u64,
  name: String,
}

impl Extract ສຳລັບ AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // ຍົກເລີກການເອີ້ນຍ່ອຍປັດຈຸບັນໂດຍກົງດ້ວຍລະຫັດສະຖານະຂອງເຟຣມເວີກ.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### ສິ່ງກີດຂວາງການຂຽນຫົວໜ້າ ແລະ ການດຳເນີນງານພ້ອມກັນ

ຫົວໜ້າຂອງການຕອບກັບ HTTP ຕ້ອງຖືກສົ່ງກ່ອນສ່ວນຂໍ້ມູນອັນທຳອິດ; ຖ້າບໍ່ດັ່ງນັ້ນ ເຊີບເວີຈະບໍ່ສາມາດສົ່ງ Set-Cookie ໄດ້ອີກ.

ຕົວສ້າງລະຫັດຈະຜະລິດ RpcHandler::writes_head(&self, func_id: u32) -> bool ໂດຍອີງໃສ່ລັກສະນະຄຳລະຫັດຂອງຟັງຊັນທຸລະກິດ; ເຊີບເວີຈະປ່ຽນໂໝດອອກຂໍ້ມູນຂຶ້ນກັບວ່າຊຸດມີການເອີ້ນ write-head ຫຼືບໍ່:

- ສຳລັບຊຸດທຳມະດາທີ່ບໍ່ມີອິນເຕີເຟດ write-head, ເມດເວີແວຣ໌ຊັ້ນນອກສຸດຈະຟລັດຊ໌ຫົວໜ້າຂອງການຕອບກັບ HTTP ທັນທີຫຼັງຈາກຂຽນລົງ; ການເອີ້ນຍ່ອຍຈະດຳເນີນງານພ້ອມກັນ ແລະ ຂຽນຟຣຳກັບຄືນຕາມລຳດັບການສຳເລັດ.
- ເມື່ອຊຸດມີອິນເຕີເຟດ write-head, ການເອີ້ນຍ່ອຍທັງໝົດຍັງຄົງເລີ່ມດຳເນີນງານພ້ອມກັນ, ແຕ່ການຟລັດຊ໌ຫົວໜ້າຂອງການຕອບກັບ HTTP ຈະຖືກຫຼຸດລົງຈົນກວ່າການເອີ້ນ write-head ທັງໝົດຈະສຳເລັດ; ຟຣຳຈາກການເອີ້ນທຳມະດາທີ່ສຳເລັດກ່ອນຈະຖືກຈັດເກັບໄວ້ໃນບັບເຟີໜ່ວຍຄວາມຈຳ. ເມື່ອການເອີ້ນ write-head ອັນສຸດທ້າຍສຳເລັດ ຫຼື ອອກກ່ອນກຳນົດ, ຫົວໜ້າຂອງການຕອບກັບຈະຖືກລວມເຂົ້າກັນ ແລະ ສົ່ງທັນທີ, ບັບເຟີຈະຖືກລຶບ, ແລະ ການສົ່ງຂໍ້ມູນແບບສະຕຣີມໂດຍກົງຈະດຳເນີນຕໍ່.

### ການກຳນົດເສັ້ນທາງ, ເມດເວີ

ການແບ່ງທາງ (Routing) ໃຊ້ການສ້າງໂຄງສ້າງແບບ generic ດ້ວຍຮູບແບບສາຍລຳໄຫ່ (chain-based), ຮອງຮັບການມີຢູ່ຮ່ວມກັນຂອງທາງ HTTP ເບື້ອງຕົ້ນ ແລະ ທາງແບບກຸ່ມ batch-processing; ທຸກທາງ ແລະ middleware ຖືກ monomorphize ໃນເວລາ compile, ບໍ່ມີ overhead ຂອງ dynamic dispatch. ຊັ້ນ (Layers) ໝັ້ງຈາກພາຍໃນໄປຫາພາຍນອກ ຕາມລຳດັບການສະແດງແຈ້ງ; ຊັ້ນທີ່ສະແດງແຈ້ງຕາມລັບຈະຢູ່ດ້ານນອກ ແລະ ຮັບຄຳຖາມກ່ອນ.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // ກຸ່ມເສດຖາ: ຕິດຕັ້ງ middleware Cookie ສຳລັບຈຳລອງ identity ຂອງອຸປະກອນ
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // ກຸ່ມ Auth: ເລືອກຕິດຕັ້ງ middleware ທີ່ເອກະລາດໄວ້ກ່ອນລວມເຂົ້າໃນທາງຫຼັກ
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // ທາງ HTTP ເປັນປົກກະຕິ.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // middleware ດ້ານນອກທີ່ໃຊ້ຮ່ວມກັນ.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // ຄຸກກີ້ອຸປະກອນຂ້າມຕົ້ນສະບັບຕ້ອງເປີດໃຊ້ຂໍ້ມູນຮັບຮອງຢ່າງຊັດເຈນ
        .with_credential(true)
        // ຫົວຂໍ້ການລອງໃໝ່ captcha ຕ້ອງມີການລະບຸໃນບັນດາອະນຸມັດຢ່າງຊັດເຈນ
        .allow_header(CAPTCHA_HEADER),
    )
    .layer(BodyLimit::new(1024 * 1024))
    .layer(TraceLog::new());

  Server::bind("0.0.0.0:443")?
    .with_tls(tls_cfg)
    .with_ctrl_c()
    .serve(app)
    .await
}
```

ຕົວເຈາະຂອງ hio_srv::Server ທີ່ເປັນພື້ນຖານໃຫ້ຈຸດເຂົ້າທີ່ຜູ້ຂັບຂີ່ກຳນົດຢ່າງຊັດເຈນຄື Server::on(core, addr) ແລະ Server::with_listener(listener); ເມື່ອເປີດໃຊ້ຟີເຈີ h3, with_alt_svc ແລະ serve_h3(app, h3_cfg) ຈະເຮັດໃຫ້ສາມາດໃຫ້ບໍລິການ HTTP/1.1, HTTP/2 ແລະ HTTP/3 ເທິງພອດດຽວກັນພ້ອມກັນ ໂດຍແບ່ງປັນການກຳນົດເສັ້ນທາງ, ເມດເວີແລຣ ແລະ ສັນຍານການປິດໂຕດຽວກັນ.

### ເມດເວີແລຣ ແລະ ເຄື່ອງມືຂໍ້ມູນການຂໍ

ຖືກກະກຽມຈາກ [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) ແລະ [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) ໃຫ້ເປັນເມດເວີແລຣ ແລະ ຕົວດຶງຂໍ້ມູນຊັ້ນ thread-local. Device Cookies ສະໜອງໂດຍ `hio_api_cookie`, ເມດເວີແລຣ HTTP ເອົາໄວ້ໃຊ້ທົ່ວໄປໂດຍ `hio_srv_mw` ແລະ ຂໍ້ມູນຮັບຮອງ captcha ໂດຍ `hio_api_captcha`:

- CookieI: ໃຊ້ຄຸກກີ້ i ດຽວທີ່ມີຄ່າເປັນລະຫັດລະບຸອຸປະກອນ 16 ໄບ ບວກກັບວັນທີອອກທີ່ກຳນົດຄົງທີ່ 4 ຕົວອັກສອນ; ເມື່ອບໍ່ມີ ຫຼື ຮູບແບບບໍ່ຖືກຕ້ອງ, ຈະສ້າງໄບສຸ່ມຂຶ້ນ ແລະ ສົ່ງໃນຮູບແບບ base64url-encoded ພ້ອມຄຸນສົມບັດ HttpOnly, Secure, Path=/, Partitioned ແລະ ໄລຍະເວລາໝົດອາຍຸສູງສຸດ 400 ມື້.
- ການຕໍ່ອາຍຸອັດຕະ�
- ນະໂຍບາຍ Domain: ຕັ້ງຄ່າເລີ່ມຕົ້ນເປັນ CookieDomain::AUTO_TLD ເຊິ່ງດຶງດູດປ້າຍ public-suffix ສ່ວນທ້າຍຈາກ Host ຂອງ request (ສາມາດປັບໄດ້ຜ່ານ with_tld_level); ຍັງຮອງຮັບ CookieDomain::fixed ສຳລັບ domain ທີ່ກຳນົດຄົງທີ່ ແລະ CookieDomain::HOST_ONLY ເພື່ອຈຳກັດຂອບເຂດໃຫ້ຢູ່ກັບ Host ປັດຈຸບັນ.
- RealIp: ຕາມຄວາມເປັນຫຼັກ proxy headers ຈະບໍ່ຖືກເຊື່ອຖື; ຫຼັງຈາກເອີ້ນ .trusted(), ທີ່ຢູ່ແທ້ຈິງຂອງລູກຄ້າຈະຖືກກຳນົດຕາມລຳດັບຄວາມຖ້ວຍ CF-Connecting-IP, X-Real-IP, X-Forwarded-For, ແລະ ຈະກັບໄປໃຊ້ທີ່ຢູ່ການເຊື່ອມຕໍ່ຂອງ peer ເມື່ອບໍ່ມີ header ໃດກົງກັນ ຫຼື ຍັງບໍ່ໄດ້ເປີດໃຊ້ການເຊື່ອຖື.
- CaptchaToken: ອ່ານຂໍ້ມູນຮັບຮອງ captcha ໃນຮູບແບບ base64url ຈາກ retry header c ແລະ ເອົາມັນເຂົ້າໄປໃນ context ເພື່ອກວດສອບກັບ API.
- Cors: ຮອງຮັບ CorsOrigin::Any, CorsOrigin::Echo ແລະ CorsOrigin::Fixed; ຕັດໄຂ້ຄຳຮ້ອງຂໍ OPTIONS preflight ໂດຍອັດຕະໂນມັດ ແລະ ສົ່ງຄືນ 204; ໂດຍຄ່າເລີ່ມຕົ້ນອະນຸຍາດພຽງ content-type ເທົ່ານັ້ນ, ແລະ ເພີ່ມ captcha header ເຂົ້າໄປຜ່ານ allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: ກວດສອບຂໍ້ຈຳກັດຄວາມຍາວໄບຕ໌ຂອງ request body ໃນຂັ້ນຕອນ middleware ແລະ ສົ່ງຄືນ 413 Payload Too Large ເມື່ອເກີນຂໍ້ຈຳກັດ.
- TraceLog: ເມື່ອເປີດໃຊ້ log target ແບບ Info ທີ່ກ່ຽວຂ້ອງ, ຈະບັນທຶກ method, path, status code, peer address ແລະ ລັກສະນະເວລາເປັນໄມໂຄຣວິນາທີຂອງແຕ່ລະຄຳຮ້ອງຂໍ.

## ໂປຣໂຕຄອລ Wire ແລະ ລະຫັດສະຖານະ

### ການຈັດຮູບແບບຄຳຮ້ອງຂໍ ແລະ ການຕອບກັບ

method ຂອງຄຳຮ້ອງຂໍຖືກກຳນົດຄົງທີ່ເປັນ PUT; body ແມ່ນ CallLi ດຽວທີ່ຖືກເຂົ້າລະຫັດດ້ວຍ icode:

- id_li: ລາຍການຂອງໝາຍເລກລຳດັບການເອີ້ນ; ໝາຍເລກລຳດັບຈະບໍ່ຊ້ຳກັນພາຍໃນ batch ດຽວກັນ.
- func_li: ລາຍການຂອງຄ່າ ordinal ແບບ enum ຂອງ function
- arg_li: ລາຍການຂອງ payload ໄບຕ໌ທີ່ຖືກເຂົ້າລະຫັດດ້ວຍ icode ສຳລັບ arguments ທີ່ກ່ຽວຂ້ອງ

ການຕອບກັບຈະສົ່ງຄືນ HTTP 200, ໂດຍໃຊ້ການຈັດຮູບແບບອີງຕາມຄວາມຍາວຢ່າງຊັດເຈນພາຍໃນ HTTP/1.1 Transfer-Encoding: chunked ຫຼື ໄສ້ເສັ້ນ DATA ຂອງ HTTP/2 ແລະ HTTP/3; ການແຍກສ່ວນບໍ່ຂຶ້ນກັບຂອບເຂດການແບ່ງຂໍ້ມູນຂອງຊັ້ນການສົ່ງຂໍ້ມູນ:

```text
[uvarint call_id
```

ໃນບັດດຽວກັນ, call_id ຕ່າງໆຖືກຂຽນກັບຄືນຕາມລຳດັບການສຳເລັດຕົວຈິງ; ເອນດ໌ພອຍສະຕຣີມມິງຝັ່ງເຊີເວີສົ່ງຟຣເຢມ StreamItem ຫຼາຍອັນຕິດຕໍ່ກັນສຳລັບ call_id ແທ້ດຽວ, ຕາມດ້ວຍຟຣເຢມ StreamEnd ຫຼື ຟຣເຢມຂໍ້ຜິດພາດ. ເມື່ອ call_id ເທົ່າກັບ 0, ມັນຊີ້ບອກເຖິງຂໍ້ຜິດພາດດ້ານເຟຣມມິງໃນລະດັບບັດ ເຊັ່ນ: ການດີໂຄດລົ້ມເຫຼວ, ຄ່ານັບເກີນຂອບເຂດ ຫຼື ຂະໜາດເກີນຂີດຈຳກັດ.

### ຄຳນິຍາມລະຫັດສະຖານະ

ການສະແດງຜົນພື້ນຖານໃຊ້ u8 ສຳລັບສະຖານະຂອງແຕ່ລະການເອີ້ນ; ເຟຣມເວີກຳນົດຄວາມໝາຍດັ່ງຕໍ່ໄປນີ້ໄວ້:

- Ok: ການເອີ້ນແບບ unary ສຳເລັດ; payload ແມ່ນ icode ໃບຍເຕ໌ຂອງຄ່າທີ່ສົ່ງກັບ
- StreamItem: ຂໍ້ມູນສະຕຣີມມິງໜຶ່ງໜ່ວຍ; payload ແມ່ນ icode ໃບຍເຕ໌ຂອງປະເພດຂໍ້ມູນ
- StreamEnd: ການສະຕຣີມມິງສຳເລັດຢ່າງປົກກະຕິ; payload ເປັນເປົ່າ
- Err: ສົ່ງຄືນຂໍ້ຜິດພາດຈາກຊັ້ນທຸລະກິດ; payload ແມ່ນ icode ໃບຍເຕ໌ຂອງປະເພດຂໍ້ຜິດພາດຂອງເອນດ໌ພອຍ
- Captcha: ຕ້ອງການການກວດສອບຄວາມເປັນມະນຸດ; payload ແມ່ນຂໍ້ມູນຄວາມທ້າທາຍ captcha ທີ່ເປັນຕາມການເລືອກ
- NeedSignin: ຍັງບໍ່ໄດ້ລົງຊື່ເຂົ້າ ຫຼື ເຊຊັ່ນໝົດອາຍຸ
- NoPermission: ສິດບໍ່ພຽງພໍ
- RateLimit: ການຈຳກັດອັດຕາຖືກເຮັດໃຫ້ເຮັດວຽກ
- MissFunc: ບໍ່ພົບລຳດັບຂອງຟັງຊັນ ຫຼື ຟັງຊັນດັ່ງກ່າວຖືກຍົກເລີກການໃຊ້ງານແລ້ວ
- ArgsInvalid: ລົ້ມເຫຼວໃນການດີໂຄດ request body, ອາກູແມນຕ໌ຂາເຂົ້າ ຫຼື request header ຂອງ captcha.
- BatchLimit: ຈຳນວນການເອີ້ນ ຫຼື ຂະໜາດ payload ຕໍ່ບັດໜຶ່ງເກີນຂີດຈຳກັດ
- Internal: ຂໍ້ຜິດພາດພາຍໃນເຊີເວີທີ່ບໍ່ຄາດຄິດ
- MiddlewareErr: ເມດເວີແວຣ໌ປະຕິເສດ ຫຼື ດຳເນີນການບໍ່ສຳເລັດ

### ກົນໄກການລອງໃໝ່ Captcha

ເມື່ອການເອີ້ນຍ່ອຍຫຼາຍຄັ້ງພ້ອມກັນກະຕຸ້ນ Captcha ໃນເວລາດຽວກັນ, ຝ່າຍໜ້າຈະບໍ່ລວມການແຈ້ງເຕືອນ captcha ເຂົ້າກັນ; ແຕ່ຈະເອີ້ນຟັງຊັນ captcha ແບບ asynchronous ທີ່ຜູ້ໃຊ້ລົງທະບຽນໄວ້ແຍກຕ່າງຫາກສຳລັບແຕ່ລະ call_id, ແລ້ວຈຶ່ງສົ່ງຄືນຄຳສັ່ງ PUT ຄັ້ງດຽວທີ່ພາພາສະໜາມຢືນຢັນແບບ base64url ໃນ HTTP request header `c` ໄປຍັງເຊີບເວີໂດຍກົງ.

## ການສ້າງຮູບແບບລະຫັດ ແລະ ການພັດທະນາແບບຄ່ອຍເປັນຄ່ອຍໄປ

### ການສະແກນ ແລະ ຂໍ້ຕັ້ງ CLI

ເຄື່ອງມື CLI ຈະວິເຄາະຂໍ້ຕັ້ງຜ່ານ clap_args ແລະ ສະແກນໂມດູນ ແລະ ຟັງຊັນສາທາລະນະພາຍໃຕ້ໄດເຣັກທໍຣີແຫ່ງແຫຼ່ງຂໍ້ມູນທີ່ກຳນົດ:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- ຂໍ້ຕັ້ງແບບຕາມຕຳແໜ່ງ: ເສັ້ນທາງໄປຫາໄດເຣັກທໍຣີແຫ່ງແຫຼ່ງຂໍ້ມູນ Rust API (ທີ່ມີ mod.rs ຫຼື lib.rs).
- --rs: ໄດເຣັກທໍຣີຜົນລັບສຳລັບ enum, ການຜູກເຊື່ອມ route ແລະ ຕົວຈັດສົ່ງທີ່ສ້າງຂຶ້ນໃນ Rust
- --js: ໄດເຣັກທໍຣີຜົນລັບສຳລັບ codec ຝ່າຍໜ້າ, ຟັງຊັນ endpoint ແລະ ການປະກາດປະເພດທີ່ສ້າງຂຶ້ນ
- --runtime: ເສັ້ນທາງການນຳເຂົ້າສຳລັບ runtime ຝ່າຍໜ້າໃນຮູບແບບທີ່ສ້າງຂຶ້ນ; ຄ່າເລີ່ມຕົ້ນແມ່ນ ./_.js
- --icode-pkg: ຊື່ package ສຳລັບການນຳເຂົ້າ runtime ພື້ນຖານ icode ໃນຮູບແບບທີ່ສ້າງຂຶ້ນ; ຄ່າເລີ່ມຕົ້ນແມ່ນ @i18n.site/icode.
- --bigint-type: ຈັບຄູ່ alias ປະເພດທີ່ກຳນົດກັບ codec BigInt (u64n ຫຼື i64n); ຮອງຮັບຄ່າທີ່ແຍກດ້ວຍຈຸລະພາກ ຫຼື ແຜນເປັນຟລາກຊ້ຳ.

### ການສ້າງ enum ທີ່ໝັ້ນຄົງແບບຄ່ອຍເປັນຄ່ອຍໄປ ແລະ ສະຕຣັກຂໍ້ຕັ້ງ

ໃນແຕ່ລະການສະແກນ, ຈະອ່ານໄຟລ໌ທີ່ສ້າງໄວ້ກ່ອນໜ້ານີ້ກ່ອນ ແລະ ຈັດລຳດັບຕົວເລກຕາມຊື່ຄົບຖ້ວນຂອງຟັງຊັນ; ຟັງຊັນໃໝ່ຈະໄດ້ຮັບຕົວເລກລຳດັບຕໍ່ໄປ, ຟັງຊັນທີ່ຖືກລຶບຈະຍັງຄົງຮັກສາຕົວເລກຂອງມັນໄວ້ເປັນຕົວຢືນຢູ່ໃນຄອມເມັ້ນ ເຊິ່ງຈະບໍ່ຖືກນຳມາໃຊ້ໃໝ່, ແລະ ຟັງຊັນທີ່ຖືກເອົາຄືນໃໝ່ທີ່ມີຊື່ດຽວກັນຈະຍັງຄົງໃຊ້ຕົວເລກເດີມຂອງມັນ, ເພື່ອຮັບປະກັນຄວາມສອດຄ່ອງຂອງໂປຣໂຕຄອລລະຫວ່າງເວີຊັນຕ່າງໆໃນລະຫວ່າງການປ່ອຍແບບ gray release ແລະ ການເລີ່ມໃໝ່ແບບ hot restart:

```rust
// ຢ່າແກ້ໄຂ, ສ້າງໂດຍ hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

ສຳລັບຂໍ້ຕັ້ງຂອງຟັງຊັນທຸລະກິດ (ຍົກເວັ້ນພາລາມິເຕີຂອງ framework), ການກຳນົດຕໍ່ໄປນີ້ຈະຖືກນຳໃຊ້ໂດຍອັດຕະໂນມັດ:

- ບໍ່ມີຂໍ້ຕັ້ງທຸລະກິດ: ສົ່ງ payload ແປງໂດຍກົງ; ບໍ່ມີການສ້າງ struct.
- ມີຂໍ້ຕັ້ງທຸລະກິດພຽງໜຶ່ງໂຕທີ່ເປັນ struct ທີ່ຜູ້ໃຊ້ກຳນົດໄວ້ແລ້ວ: ໃຊ້ struct ນັ້ນໂດຍກົງ.
- ພາລາມິເຕີອິນພຸດແບບ scalar, container ຫຼື enum ໜຶ່ງໂຕ, ຫຼື ຟັງຊັນທີ່ມີຫຼາຍພາລາມິເຕີ, ຈະສ້າງ input struct ແບບ hidden ໃນໄຟລ໌ທີ່ສ້າງຂຶ້ນໂດຍອັດຕະໂນມັດ ເພື່ອພາ metadata icode ແລະ ຄົມມັນຕິທີ່ຕາມຫຼັງ, ເຮັດໃຫ້ສາມາດເພີ່ມພາລາມິເຕີທາງເລືອກເຂົ້າໄປທາງທ້າຍໄດ້ງ່າຍໃນພາຍຫຼັງ ໂດຍບໍ່ທຳລາຍຄວາມສອດຄ່ອງກັບລູກຄ້າເກົ່າ.
- ຖ້າຟັງຊັນທຸລະກິດຮັບປະມາດຖານເປັນ &str ຫຼື &[u8], ໂຄງສ້າງປະມາດຖານທີ່ຖືກສ້າງຂຶ້ນຈະພາພາລາມິເຕີຊ່ວງຊີວິດໄປໂດຍອັດຕະໂນມັດ ແລະ ຍືມຂໍ້ມູນຈາກບັບເບີກຂໍ້ຮ້ອງຂໍດ້ວຍການແກ້ໄຂທີ່ບໍ່ມີການກັບຄືນຂໍ້ມູນ; ປະມາດຖານປະເພດ Option ທີ່ຕິດກັນຢູ່ທ້າຍຈະຖືກແນະນຳດ້ວຍເຄື່ອງໝາຍຄ່າເລີ່ມຕົ້ນ icode ໂດຍອັດຕະໂນມັດ.

### ການຕິດຕາມ ແລະ ການກວດສອບຄວາມສາມາດເຂົ້າເຖິງຂອງປະເພດ

ຕົວສະແກນເລີ່ມຈາກປະເພດອິນເຕີເຟດຮາກທີ່ແຕ່ລະເສັ້ນທາງເປີດໃຊ້ ແລະ ຕິດຕາມລົງຜ່ານປະມາດຖານ, ຄ່າສົ່ງຄືນ, ຂໍ້ມູນ StreamTx, ແລະ ຂໍ້ຜິດພາດທຸລະກິດ ເພື່ອຕິດຕາມໂຄງສ້າງ, ເອັນຢູມ, ແລະ ຄອນໄຊອັນປະເພດທີ່ຖືກນຳມາໃຊ້ຂ້າມໂມດູນ ແລະ ທົ່ວທັງພື້ນທີ່ວຽກ:

- ມີພຽງປະເພດທີ່ສາມາດເຂົ້າເຖິງໄດ້ຈາກອິນເຕີເຟດເທົ່ານັ້ນທີ່ຖືກສ້າງຂຶ້ນ; ໂຄງສ້າງຂໍ້ມູນສ່ວນຕົວພາຍໃນຈະບໍ່ຖືກເປີດໃຊ້ສຳລັບຟຣອນເອນ.
- ໂຄງສ້າງທົ່ວໄປຈະຖືກແປງເປັນປະເພດສະເພາະຕາມປະມາດຖານປະເພດຂອງອິນເຕີເຟດ; ຄອນໄຊອັນປະເພດຈະຖືກແກ້ໄຂຢ່າງຊື່ໆ.
- ແອທຣິບູດການຂ້າມ ແລະ ຄ່າເລີ່ມຕົ້ນ
- ສຳລັບປະເພດຈຳນວນເຕັມທີ່ຕ້ອງການຄວາມແມ່ນຍຳຮູບແບບ 64 ບິດເຕັມ, --bigint-type ຈະແຈກຈ່າຍອັນລາສທີ່ກຳນົດໄວ້ໄປຫາ BigInt codec ເພື່ອຫຼີກລ່ຽງການສູນເສຍຄວາມແມ່ນຍຳຈາກຕົວເລກເຄື່ອນຄວາມແມ່ນຍຳສອງຄ່າຂອງເບຣວເຊີ.
- ຖ້າປະເພດແປງໄດ້ທີ່ສາມາດເຂົ້າເຖິງໄດ້ບໍ່ມີ derive icode Encode ຫຼື Decode, ຂັ້ນຕອນການສະແກນຈະລາຍງານຂໍ້ຜິດພາດພ້ອມທາງໄຟລ໌ທີ່ແນ່ນອນ.

### ໂຄງສ້າງຜະລິດຕະພັນ JS ແລະ ການສົ່ງຕໍ່ຄອມເມັ້ນ

ອີງຕາມເຕັກນິກການຄອມພາຍລະບົບສະຖຽນຂອງ [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), ການສ້າງໂຄດຝັ່ງໜ້າຖືກດຳເນີນດ້ວຍ Rust ລ້ວນໆ ໂດຍບໍ່ຕ້ອງອາໄສ runtime Node ຫື່ມ Bun ທາງໂຮສ:

- Structs ແລະ tuples ຍັງຄົງຮັກສາການສະແດງຜົນແບບແຖວຕາມຕຳແໜ່ງທີ່ກະທັດຮັດໄວ້; ໃນເວລາຄອມພາຍ, ຄອມບິເນເຕີທາງທຳມະຊາດທີ່ຖືກໃຊ້ຊ້ຳຊ້າຍຈະຖືກດຶງອອກໄປໄວ້ໃນ _e.js ແລະ _d.js ທີ່ແບ່ງປັນກັນ; ປະເພດທີ່ມີລັກສະນະສັນຍານເສັ້ນທາງດຽວກັນຈະຖືກສົ່ງອອກຄືນໂດຍອັດຕະໂນມັດເພື່ອນຳໃຊ້ຊຶ່ງກັນ, ເຮັດໃຫ້ bundler ສາມາດຕັດຕອນບໍ່ຈຳເປັນອອກໄດ້ຕາມຄວາມຕ້ອງການ.
- ອັບເຈັກຄ່າຄົງທີ່ດັດຊະນີຟີລດ໌ຈະຖືກສ້າງຊື່ພ້ອມກັບແຕ່ລະ struct, ຮອງຮັບທັງການແຍກສ່ວນແບບແຖວ ແລະ ການເຂົ້າເຖິງຟີລດ໌ດ້ວຍຊື່ຜ່ານຄ່າຄົງທີ່ດັດຊະນີ, ໂດຍບໍ່ມີຄ່າໃຊ້ຈ່າຍເພີ່ມຈາກການຫໍ່ອັບເຈັກເລັ່ງ.
- ເອນູມທີ່ບໍ່ມີຂໍ້ມູນພ້ອມຈະສ້າງອັບເຈັກຄ່າຄົງທີ່ຈຳນວນເຕັມທີ່ມີຊື່; ເອນູມທີ່ມີຂໍ້ມູນພ້ອມຈະສ້າງຢູນຽນທູເປີແບບແຍກປະເພດ; ເອນູມ ແລະ ໂຄງສ້າງຂໍ້ຜິດພາດທາງທຸລະກິດຈະຖືກເຊື່ອມໂຍງໂດຍອັດຕະໂນມັດກັບຕົວແກ້ໄຂຂໍ້ຜິດພາດຂອງການເອີ້ນທີ່ກ່ຽວຂ້ອງ.
- ແຕ່ລະໄຟລ໌ອິນເຕີເຟສຈະນຳເຂົ້າພື້ນຖານການເອີ້ນໃຊ້ຈາກ ./_.js, ໂດຍເຊື່ອມໂຍງ function ID, ຕົວເຂົ້າລະຫັດອິນພຸດ, ຕົວແກ້ໄຂອອກພຸດ ແລະ ຕົວແກ້ໄຂຂໍ້ຜິດພາດໂດຍອັດຕະໂນມັດ.
- ມັນຍັງສ້າງໄຟລ໌ປະກາດ .d.ts ແບບຄົບຖ້ວນໄປພ້ອມກັນໂດຍໃຊ້ TypeScript named tuples ເພື່ອຮັກສາຊື່ຟີລດທັງໝົດ, ແບບຄ່າຄົງທີ່ຂອງດັດຊະນີຟີລດ ແລະ ການນິຍາມເວຣຊັນຂອງ enum ໄວ້.
- ດຶງຄອມເມັ້ນອະທິບາຍອອກຈາກຊອບແວແຫຼ່ງຂອງ Rust ແລະ ສົ່ງຜ່ານໄປຍັງຟັງຊັນ, ພາລາມິເຕີ, ສະຕຣັກ, ຟີລດ ແລະ ເວຣຊັນຂອງ enum ໃນໄຟລ໌ .js ແລະ .d.ts ທີ່ສ້າງຂຶ້ນໂດຍອັດຕະໂນມັດ.

## ປະສົບການຜູ້ໃຊ້ສ່ວນໜ້າ

### ການກຳນົດຄ່າເວລາເຄື່ອນໄຫວ

ໄຟລ໌ເວລາເຄື່ອນໄຫວສ່ວນໜ້າ ./_.js ສົ່ງອອກ State, StatusError ແລະ ຮູກການກຳນົດຄ່າສະພາບແວດລ້ອມຕໍ່ໄປນີ້:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// ກຳນົດທີ່ຢູ່ພື້ນຖານຂອງ API ຫຼື ຄຳນຳໜ້າເສັ້ນທາງ
setBase('/api')

// ເລືອກ: ປັບຂີດຈຳກັດຂອງແບັດ (ຄ່າເລີ່ມຕົ້ນ: ສູງສຸດ 64 ລາຍການ ແລະ 256 KiB ຕໍ່ແບັດ).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// ລົງທະບຽນໂລຈິກປັ๊ບອັບ CAPTCHA ແບບ asynchronous; ທຸກການກະຕຸ້ນຈະເອີ້ນໃຊ້ແຍກຕ່າງຫາກໂດຍບໍ່ລວມເຂົ້າກັນ
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// ລົງທະບຽນຮູກຮັບຄ່າສະຖານະທົ່ວໂລກ; ຄ່າທີ່ສົ່ງຄືນສາມາດໃຊ້ເພື່ອຍົກເລີກການຮັບສັນຍານໄດ້.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### ການເອີ້ນໃຊ້ທາງທຸລະກິດ ແລະ ການຈັດເປັນແບັດໂດຍອັດຕະໂນມັດ

ຟັງຊັນສ່ວນໜ້າທີ່ສ້າງຂຶ້ນຈະເຮັດວຽກຄືກັນກັບຟັງຊັນ async ທົ່ວໄປ; ເວລາເຄື່ອນໄຫວຈະຮັກສາຄิวລາຍການທີ່ລໍຖ້າໄວ້ຕໍ່ເສັ້ນທາງ ແລະ ຮອງຮັບການສົ່ງ signal ແລະ headers ຜ່ານພາລາມິເຕີຕາມຫຼັງທີ່ເລືອກໄດ້:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// ການເອີ້ນໃຊ້ເສັ້ນທາງດຽວກັນພາຍໃນ event loop ດຽວກັນຈະຖືກລວມເຂົ້າກັນໂດຍອັດຕະໂນມັດເປັນ PUT ດຽວຜ່ານ microtasks
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// ສາມາດເຂົ້າເຖິງຟີລດໄດ້ຜ່ານການແຍກສ່ວນ ຫຼື ຄ່າຄົງທີ່ດັດຊະນີຂອງສະຕຣັກ, ໂດຍບໍ່ມີອັບເຈີເພີ່ມເຕີມ
const [uid, name] = user
console.log(uid, name, user[User.name])

// ຂໍ້ຜິດພາດທາງທຸລະກິດທີ່ມີແບບຂໍ້ມູນແຂງແຮງຈະຖືກແກະລະຫັດ ແລະ ຖືກຖິ້ມອອກໂດຍອັດຕະໂນມັດ
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('ລະຫັດຜ່ານບໍ່ຖືກຕ້ອງ')
  }
}

// ການສົ່ງຂໍ້ມູນແບບ streaming ຈາກຝັ່ງເຊີບເວີຈະສົ່ງຄ່າຄືນເປັນ AsyncIterable ແລະ ຮອງຮັບການຍົກເລີກແບບເຮັດວຽກຜ່ານ AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

ກົດເກນການຈັດເປັນແບັດ ແລະ ການສົ່ງໂດຍກົງ:

- ການເອີ້ນໃຊ້ແບບ unary ເທິງເສັ້ນທາງດຽວກັນຈະຖືກເອີ້ນເຂົ້າຄิว ແລະ ຈະມີການກຳນົດ microtask ໃນລາຍການທຳອິດເພື່ອຖ່າຍຄิวທັງໝົດອອກເປັນກຸ່ມ; ເມື່ອຈຳນວນລາຍການໃນຄิว ຫຼື ຂະໜາດໄບຕ໌ທີ່ເຂົ້າລະຫັດເຖິງຂີດຈຳກັດ, ແບັດຈະຖືກສົ່ງທັນທີ.
- ການ retry calls ທີ່ພ້ອມດ້ວຍ captcha header c, payloads ທີ່ໃຫຍ່ເກີນ threshold ຂອງ byte ເປັນ batch ດຽວ, ແລະ ການ streaming ຕັ້ງແຕ່ຂ້າງ server ຈະ bypass batch queue ແລະ ເປີດ PUT requests ເສຍາບຸກຄົນອັດສ່ວນ, ເພື່ອປ້ອງກັນບໍ່ໃຫ້ການຕັດສັນ streaming request ຈາກຂ້າງ frontend ໄປຕັດ short calls ທີ່ຢູ່ໃນ batch ດຽວນັ້ນແບບບັງຫວານ.

## ກອງເກັບ Certificate ແບບ Dynamic

ສຳລັບສະຖານະການ TLS ຫຼາຍ domain ແລະ QUIC, ເອີດທາງສົ່ງ contract ເພື່ອ load certificate ແລະ cache lock-free ຕັ້ງແຕ່ core ດຽວ:

- ການສ້າງ adaptation ຂອງ storage ແບບຫຍາບແຍກ: hio_cert_trait::CertLoader ບໍ່ຕ້ອງການ Send bound, ເຮັດໃຫ້ຂັ້ນຕີ່ລຸ່ມສາມາດກັກໄວ້ connection pool ແບບ thread-local ໄດ້ໂດຍກົງ; load ຮັບ SNI ເປັນ option (ກັບຄືນ CertScope::Default ເມື່ອບໍ່ມີ SNI) ແລະ ປະກອບ scope ແບບ Exact ແລະ Wildcard.
- ການ coalesce ແລະ eviction ແບບ concurrent: hio_cert::CertStore ເປັນ shared ຜ່ານ Rc ຕັ້ງແຕ່ core; concurrent cold loads ຕາມ domain ດຽວຈະຖືກ coalesce ເປັນ upstream fetch ດຽວດ້ວຍ timeout control; ປະກອບ eviction policies ແບບ S3-FIFO ແລະ LRU, negative caching ສຳລັບຜົນວ່າງ ແລະ ຂໍ້ຜິດພ້ດ, ແລະ ການລ້າງຮາດລຸ່ມ background ຕາມໄລຍະ.
- ການລຶບທີ່ປອດໄພຕາມ expiry: ເມື່ອພົບ certificate ທີ່ໜາດ, ExpiredCert ທີ່ມີ SHA-256 fingerprint ຂອງ leaf certificate ຈະຖືກສົ່ງໄປ CertLoader::remove, ເພື່ອປ້ອງກັນບໍ່ໃຫ້ລຶບ certificate ໃໝ່ທີ່ອອກແລ້ວຢ່າງບັງຫວານໃນກໍລະນີ renewal ແບບ concurrent.
- ການໃຊ້ຊ້ອນກັນ cross-protocol: CertStore ດຽວດຽວນັ້ນຈະສ້າງ ແລະ ກັກ server configurations ຂອງ TCP ແລະ QUIC ຜ່ານ resolve_tcp ແລະ resolve_quic ຕາມ ALPN lists ທີ່ກຳນົດໄວ້, ແລະ ຕັ້ງ SniResolve interface ສຳລັບການເຊື່ອມຕໍ່ກັບ TLS handshake ດຽວກົງ.

## ການ shutdown ທີ່ລົງໂທ້ ແລະ ການ restart ໂດຍບໍ່ມີການຕັດຕາມ

### ສັນຍານ shutdown ແລະ ການ drain connections

Server ຈະບັງຄັບ interrupt ແລະ termination signals ຜ່ານ hio_signal::ShutdownFlag (Server::with_shutdown_flag ຫຼື façade Server::with_ctrl_c):

- ເມື່ອຮັບສັນຍານ, ຕັດການຮັບ connections ໃໝ່ທັນທີ, ເຮັດໃຫ້ idle long-lived connections ເຕັມເຕີ້ ແລະ ຕັດ; ຄັດດ້ວຍກັນສົ່ງ GOAWAY frames ໄປຫາ HTTP/2 ແລະ HTTP/3 connections ທີ່ active ເພື່ອແຈ້ງ clients ໃຫ້ migrate.
- ຢູ

### ການເລີ່ມໃໝ່ແບບຮ້ອນຂອງ Linux ແລະ ການເຊື່ອມຕໍ່ກັບ systemd

ໂດຍມີເປົ້າໝາຍໃສ່ສະຖາປັດຕະຍະກຳ event-loop ທີ່ເປັນເອກະລາດຕໍ່ແຕ່ລະຄອຂອງ Linux, hio_restart ແລະ hio_quic_dcid ຈະເຮັດວຽກຮ່ວມກັນເພື່ອບັນລຸການເລີ່ມໃໝ່ແບບຮ້ອນໂດຍບໍ່ມີການສູນເສຍແພັກເກັດ:

- ການແບ່ງການສັນຈອນລະດັບ Kernel ແລະ ການຍ້າຍ TCP: ແຕ່ລະ worker core ຈະຟັງຢູ່ເທິງພອດໂດຍໃຊ້ SO_REUSEPORT; ໃນ Linux, KernelRouter ຈະສ້າງ shared map ແລະ ເຊື່ອມຕໍ່ BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). ເມື່ອ instance ໃໝ່ພ້ອມໃຊ້ງານແລ້ວ, generation ຂອງ active_gen ຈະຖືກປ່ຽນເພື່ອສົ່ງສາຍການເຊື່ອມຕໍ່ໃໝ່ໄປຫາ process ໃໝ່, ໃນຂະນະທີ່ net.ipv4.tcp_migrate_req ຈະຍ້າຍສາຍການເຊື່ອມຕໍ່ຂັ້ນຕອນ handshake ທີ່ຍັງບໍ່ໄດ້ຖືກຮັບໂດຍ accept.
- ການສົ່ງສັນຈອນ QUIC ອີງໃສ່ DCID: ເຊີບເວີ QUIC ຈະເຂົ້າລະຫັດ magic version, ເລກ generation ແລະ ໄອດີຂອງ worker core ເຂົ້າໄປໃນຕົວລະບຸສາຍການເຊື່ອມຕໍ່ຈຸດໝາຍ DcidRoute. ໃນຊ່ວງເວລາອັບເກຣດ, ໂປຣແກຣມ eBPF ຈະສົ່ງແພັກເກັດ handshake ແບບ long-header ໄປຫາ generation ໃໝ່ ແລະ ສົ່ງແພັກເກັດຂໍ້ມູນແບບ short-header ທີ່ມີ generation ເກົ່າກັບໄປຫາ core ທີ່ກ່ຽວຂ້ອງຂອງ process ເກົ່າ, ເຊິ່ງຈະຮ່ວມມືໂດຍການສົ່ງ HTTP/3 GOAWAY ເພື່ອນຳທາງໃຫ້ client ຍ້າຍໄປ.
- ຂັ້ນຕອນການປະສານງານຂອງ systemd: ລະຫວ່າງການໃຊ້ງານ service unit ຈະໃຊ້ໂໝດ Type=notify; SdNotify ຈະລາຍງານສະຖານະ Ready, Reloading, ແລະ Stopping ໄປຫາ systemd, ແລະ ຈະສົ່ງຜ່ານ BPF map file descriptor ໂດຍຜ່ານ Unix domain socket ກ່ອນຈະແຈ້ງໃຫ້ instance ເກົ່າເລີ່ມດຼືນ.
- ການກັບໄປໃຊ້ວິທີເກົ່າໃນເຄື່ອງພັດທະນາ ແລະ ສະພາບແວດລ້ອມທີ່ຖືກຈຳກັດ: ໃນ macOS ຫຼື ໃນສະພາບແວດລ້ອມທີ່ບໍ່ມີສິດ CAP_BPF / CAP_NET_ADMIN, ລະບົບຈະຫຼຸດລະດັບໄປໃຊ້ວິທີສົ່ງຜ່ານ listening file descriptor ໂດຍຜ່ານ Unix domain socket SCM_RIGHTS (handoff_listener) ໂດຍອັດຕະໂນມັດ ແລະ ຈະດຳເນີນການດຼືນສາຍການເຊື່ອມຕໍ່ໃຫ້ສຳເລັດໂດຍປະສານກັບ GOAWAY.

## ການສ້າງ Workspace ນີ້

ຊຸດ crates ຂຶ້ນກັບ runtime ຜ່ານຂໍ້ກຳນົດ `path` ທີ່ຢູ່ຂ້າງໆ `version` ຂອງ registry, ດັ່ງນັ້ນຈຶ່ງຈຳເປັນຕ້ອງມີການ checkout ຂອງ [hio](https://atomgit.com/net3/hio) ວາງໄວ້ຂ້າງໆ repository ນີ້. `cargo publish` ຈະຕັດ path ອອກ ແລະ ຮັກສາຂໍ້ກຳນົດ version ໄວ້, ດັ່ງນັ້ນໂຄງສ້າງໃນທ້ອງຖິ່ນຈຶ່ງບໍ່ປ່ຽນແປງຜົນການ release.
