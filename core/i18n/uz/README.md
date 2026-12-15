# hio_api_core

hio yadroviy runtime va [icode](https://atomgit.com/i18n-site/rs/tree/main/icode)dan oqimli toʻplam RPC yadrosi asosida, [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) ustida qurilgan.

Bitta PUT soʻrovi icode-kodlangan chaqiruvlar toʻplamini tashiydi. Server ulanishni qabul qilgan yadroda barcha boʻliq chaqiruvlarni bir vaqtda ijro etadi va natijalarni bajarilish tartibida aniq ramkalanagan javob oqimiga yozadi; alohida chaqiruvlar ham doimiy ravishda maʼlumot yuborishi mumkin. Toʻplamda javob sarlavhalarini yozuvchi chaqiruvlar boʻlsa, sarlavhalar soʻnggi sarlavha yozuvchi chaqiruv tugashigacha saqlanadi, soʻngra birga yuboriladi.

## Asosiy xususiyatlar

- Soʻrov tanasi `CallLi`dir; parallel roʻyxatlar mos ravishda chaqiruv ketma-ket raqamini, funktsiya identifikatorini va icode-kodlangan kirish argumentlarini taqdim etadi; dekodlash paytida ularning uzunliklari mos kelishini, chaqiruv ketma-ket raqamlari nol emas va noyob ekanligini, hamda toʻplam soni va bayt chegarasiga rioqat qilinayotganini tekshiriladi; chegaradan oshgan soʻrov tanasi ustunli dekodlash xotira ajratishidan oldin rad etiladi.
- Javob oqimi HTTP qismli tanasi ichida aniq ramkalashdan foydalanadi: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; chaqiruv ketma-ket raqamlari 1 dan boshlanadi, 0 toʻplam darajasidagi protokol xatolari uchun ajratilgan; tahlillash transport qatlamidagi paket chegaralariga bogʻliq emas; oʻzgaruvchan uzunlikdagi butun sonlar zich LEB128 dan foydalanadi, butun son kengligidan oshgan yoki ortiqcha baytlardan foydalangan minimal boʻlmagan kodlashlar protokol xatosi sifatida rad etiladi.
- Ramk tahlili javob buferidan toʻgʻridan-toʻgʻri foydalanadi, yuklamalarni nusxalamasdan, chaqiruvchilarga ramklarni kelish tartibida oʻqish imkonini beradi. Dekodlash xatosi yuzaga kelsa, chaqiruvchining kursori ilgari harakatlanmaydi.
- Holat kodlari muvaffaqiyat, oqim kirish, oqim tugashi, biznes xatolari, tasdiqlash kodi, autentifikatsiyasiz, ruxsatsiz, tezlik chegaralangan, funktsiya topilmadi, noyobe kiritma, toʻplam chegarasi oshirildi, ichki xato va oʻrta qatlam xatosini qamrab oladi.
- Xato modeli karkas holatlarini kuchli tiplangan biznes xatolaridan farqlaydi. Biznes xatolar `?` orqali avtomatik ravishda oʻzgartirilishi mumkin; holat kodlari xom holida yoki kodlangan yuklama bilan qaytarilishi mumkin. Ekstraktorlar tomonidan qaytarilgan holat ham istalgan biznes xato turiga oʻzgartirilishi mumkin.
- Bir xil partiyadagi parallel subchaqiriqlar so‘rov kontekstini ulashishadi. Maxsus ekstraktorlar tur bo‘yicha keshga saqlanadi: bir nechta subchaqiriqlar bir vaqtda bir xil turdan qiymat olishda, `from_ctx` faqat bir marta ishga tushadi, qolganlari esa natijani qayta ishlatish uchun kutadi. Xatolar ham shunga o‘xshash ulashiladi; agar ekstraktsiya vazifasi bekor qilingan bo‘lsa, kutilayotganlar cheksiz kutish o‘rniga xatoni oladi.
- `Ctx::attr` middleware tomonidan o‘rnatilgan so‘rov atributlarini ochib beradi, shu sababli tashqi `Extract` amalga oshirishlari ularni yadro biznes maydonlari haqida xabar topmasdan o‘qiy oladi. Qurilma kuki, tekshiruv kodlari va ishonchli mijoz IP manzillari mos ravishda [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) va [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) orqali taqdim etiladi.
- Sarlavha yozish to‘siqi kompilyatsiya vaqtida imza orqali belgilanadi: agar partiyada sarlavha yozuvchi chaqiriqlar bo‘lmasa, javob sarlavhalari darhol yuboriladi. Agar bo‘lsa, avval barcha subchaqiriqlar parallel bajariladi, oddiy chaqiriqlardan kelgan natija ramkalari ushlab turiladi va oxirgi sarlavha yozuvchi chaqiruv tugagach, sarlavhalar birlashtirilip bir martada yuboriladi. To‘siq chaqiruv yuboruvchining `Drop` orqali hal qilinadi, shu sababli sarlavha yozuvchi chaqiruv panic qilgan yoki bekor qilingan taqdirda ham sarlavhalar yuboriladi.
- Chaqiruv uning tugash ramkasi keyin yopiladi; keyingi takroriy yuborishlar e’tiborga olinmaydi.
- Server tomonidagi oqim interfeysi `StreamTx` orqali elementlarni uzluksiz yuboradi; mijoz uzilishi asosiy kanalni yopganda, yuborish darhol xato qaytaradi, bu esa biznes vazifasining tugashiga imkon beradi.
- Barcha holat `Rc`, `Cell` va `RefCell` dan foydalanadi; yadro o‘rtasidagi qulflar, atomik operatsiyalar yoki quti ichidagi futures kiritilmaydi.

## Foydalanish

Quyidagi misol `examples/rpc.rs` ga mos keladi.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Dispatcher’ni namoyish etadi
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

// Har bir partiyada kirgan foydalanuvchini bir marta ajratib oladi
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

// Biznes xatolarini ko'rsatadi
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Biznes funksiyasi: `?` ekstraktor holatini `Result<_, BizErr>` ga yuboradi
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// UTF-8 parametrini qaytaradi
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

`Extract::from_ctx` katalogning `Result` turini qaytaradi; `Ctx::extract` esa `StatusErr` ni qaytaradi. Ikkala konversiya ham biznes funksiyasiga `?` operatoridan foydalanib xatolarni bevosita yuborish imkonini beradi, u `Result<T>` yoki `Result<T, BizErr>` qaytarsa ham.

## Interfeyslar

- `RpcHandler`: `writes_head` va `call`; generatsiya qilingan kod har bir funksiya guruhi uchun dispatchni amalga oshiradi.
- `RpcService`: `yangilash`, `with_cfg`, `with_batch_limit`; `Handler`ni amalga oshiradi va qo'shimcha middleware qatlamlari ustiga joylashtirilgan holda `Router::put`da bevosita o'rnatilishi mumkin.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` va `Ext`: maxsus ekstraktorlar uchun shartnoma va biznes funksiyalari uchun qadoqlash turi.
- `SetHeader`: javob boshlarini qo'shadi va holat kodini o'zgartiradi. `SetCookie`: kuki qo'shadi.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, u `StreamItem` ramkasini yuboradi.
- `State`, `ApiErr`, `StatusErr`, `Result`: holat kodlari, xato tashuvchilari, ekstraktor holati va natija aliaslari.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` va `decode_frame_li`: javob ramkalarini kodlash/dekodlash, bunda `FrameRef` manba buferini nol nusxalash bilan qarzga oladi.
- `CallLi` va `RpcCfg`: chaqiruvlar soni, uzunligi va asl so'rov tanasi hajmi bo'yicha chegaralarga ega so'rov partiyasi.
