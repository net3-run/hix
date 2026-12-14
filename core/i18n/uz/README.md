# hio_api_core

hio yakorta yadroli ish vaqti muhiti va [icode](https://atomgit.com/i18n-site/rs/tree/main/icode)ning oqimli to'plamchi RPC yadrosi asosida, [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) ustida qurilgan.

Bir PUT so'rovi icode kodlangan chaqiruvlar to'plamini olib keladi. Server ulanishni qabul qilgan yadroda barcha qisman chaqiruvlarni parallel ijro etadi va natijalarni tugallanish tartibida aniq kadrlangan javob oqimiga yozadi; bitta chaqiruv ham ma'lumotlarni uzluksiz yuborishi mumkin. To'plamda javob sarlavhasini yozuvchi chaqiruv bo'lsa, javob sarlavhasi sarlavha yozuvchi so'nggi chaqiruv tugagach yagona tarзда yuboriladi.

## Asosiy xususiyatlar

- So'rov tanasi `CallLi` bo'lib, parallel ro'yxatda chaqiruv tartib raqami, funksiyalar kodi va icode kodlangan kiritish parametrari alohida beriladi. Dekodlashda uzunliklar mosligi, chaqiruv tartib raqamlari 0 dan farqlanishi va takrorlanmasligi, shuningdek to'plamlar soni va bayt yuqori chegarasi tekshiriladi; chegaradan oshgan so'rov tanasi ustunli dekodlashda xotira ajratilishidan oldin rad etiladi.
- Javob oqimi HTTP parchalangan tanasida aniq kadrlangan `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` formatidan foydalanadi; chaqiruv tartib raqamlari 1 dan boshlanadi, 0 esa to'plam darajasidagi protokol xatolari uchun ajratilgan; tahlil uzluksizlik qatlamining paket chegaralariga bog'liq emas; o'zgaruvchan uzunlikli butun sonlar uchun ixchom LEB128 ishlatiladi, butun son kengligidan oshadigan yoki ortiqcha baytlardan foydalanadigan eng qisqa bo'lmagan kodlash protokol xatosi sifatida rad etiladi.
- Kadrlarni tahlil qilish javob buferidan to'g'ridan-to'g'ri foydalanadi va yukni ko'chirmaydi; chaqiruvchi kadrlarni kelish tartibida birma-bir o'qishi mumkin; dekodlash muvaffaqiyatsiz bo'lsa, chaqiruvchining kursori siljitilmaydi.
- Holat kodlari muvaffaqiyat, oqimli element, oqim tugashi, biznes xatosi, tasdiqlash kodi, tizimga kirilmaganlik, ruxsatsizlik, cheklash, funksiya mavjud emasligi, kiritish parametrlari xatosi, to'plam chegarasidan oshish, ichki xato va vositachi xatosini o'z ichiga oladi.
- Xato modeli freymvork holati bilan kuchli tiplangan biznes xatolarini ajratadi; biznes xatolarini `?` orqali avtomatik o'zgartirish mumkin, holat kodlari yalpi qaytarilishi yoki kodlangan yuk bilan taqdim etilishi mumkin, ekstraktor qaytargan holat ham istalgan biznes xatosi turiga o'zgartirilishi mumkin.
- Bir to'plamdagi parallel qisman chaqiruvlar so'rov kontekstini umумий ishlatadi. O'zlashtirilgan ekstraktorlar tip bo'yicha keshlanadi; bir necha qisman chaqiruv bir vaqtda bir xil tipni ekstraksiya qilsa, `from_ctx` faqat bitta marta ijro etiladi, qolganlari natijani kutib undan foydalanadi; muvaffaqiyatsizlikda ham natija qayta ishlatiladi, ekstraksiya vazifasi bekor qilinsa, kutayotganlar to'xtab qolmay, xatoni qabul qiladi.
- `Ctx::attr` vositachilar o'rnatgan so'rov atributlarini ochib beradi; tashqi `Extract` amallari shu asosida atributlarni o'qiydi, yadro esa hech qanday biznes maydonini bilishi shart emas. Qurilma Cookie'lari, tasdiqlash kodlari va ishonchli klient IP mos ravishda [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) va [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw)da joylashgan.
- Sarlavha yozish to'sig'i kompilyatsiya vaqtidagi imzo belgisi asosida ishlaydi: to'plamda sarlavha yozuvchi chaqiruvlar bo'lmasa, javob sarlavhasi darhol yuboriladi; bo'lsa, avval barcha qisman chaqiruvlar parallel ijro etiladi, oddiy chaqiruvlarning natija kadrlari vaqtincha saqlanadi va so'nggi sarlavha yozuvchi chaqiruv tugagach, javob sarlavhalari birlashtirilib yagona marta yuboriladi. To'siq chaqiruv yuboruvchining `Drop` orqali hisoblanadi; sarlavha yozuvchi chaqiruv panic qilsa yoki bekor qilinsa ham javob sarlavhasi baribir yuboriladi.
- Chaqiruv tugatish kadridan keyin yopiladi, keyingi takroriy yuborishlar e'tiborsiz qoldiriladi.
- Server tomonidagi oqimli interfeys `StreamTx` orqali elementlarni uzluksiz yuboradi; klient uzilishi tufayli asosiy kanal yopilsa, yuborish darhol xato qaytaradi va biznes vazifasi yakunlanishi mumkin.
- Barcha holatlar uchun `Rc`, `Cell` va `RefCell` ishlatiladi; yadroлараро qulflar, atomik operatsiyalar yoki qutilangan futurelar jalyob etilmaydi.

## Foydalanish

Quyidagi misol `examples/rpc.rs`ga mos keladi.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Distribyutor namunasi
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
        let _ = tx.ok(&"signed in").await;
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

// Har to'plamda tizimga kirgan foydalanuvchini bir marta ekstraksiya qiladi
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

// Biznes xatosi namunasi
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Biznes funksiyasi: `?` ekstraktor holatini `Result<_, BizErr>`ga to'g'ridan-to'g'ri o'tkazadi
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Bitta UTF-8 parametrni aks ettiradi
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

`Extract::from_ctx` kreytning `Result`ini qaytaradi, `Ctx::extract` esa `StatusErr`ni qaytaradi; bu ikki o'zgartirish biznes funksiyasi `Result<T>` yoki `Result<T, BizErr>` qaytarsa ham uni `?` orqali to'g'ridan-to'g'ri o'tkazish imkonini beradi.

## Interfeyslar

- `RpcHandler`: `writes_head` va `call`; har bir funksiya guruhining distributsiyasini generatsiya qilingan kod amalga oshiradi.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; `Handler`ni amalga oshiradi, to'g'ridan-to'g'ri `Router::put`ga o'rnatiladi va ustiga vositachi qatlamlarni qo'shib borish mumkin.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` va `Ext`: o'zlashtirilgan ekstraktorlar shartnomasi hamda biznes funksiyalari uchun o'rama turlar.
- `SetHeader`: javob sarlavhalarini qo'shish va holat kodini qoplash. `SetCookie`: Cookie qo'shish.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, `StreamItem` kadrlarini yuboradi.
- `State`, `ApiErr`, `StatusErr`, `Result`: holat kodlari, xato tashuvchilari, ekstraktor holati va natija psevdonimlari.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` va `decode_frame_li`: javob kadrlarini kodlash va dekodlash; `FrameRef` manba buferidan nol ko'chirish usulida foydalanadi.
- `CallLi` va `RpcCfg`: so'rov to'plami va sони, uzunligi va asl so'rov tanasining yuqori chegarasi.
