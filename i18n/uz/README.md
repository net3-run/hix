# hio_api

Birlashtirilgan HTTP (HTTP/1.1, HTTP/2, HTTP/3), dinamik sertifikat keshlashi va oqimli toʻplamli qayta ishlash ramkasi — hio tugun-loyihalashtirilgan async ish vaqti hamda [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) ustunli ikkilik kodek asosida qurilgan.

Barcha RPC soʻrovlari yagona PUT usuli orqali yuboriladi; kirish maʼlumotlari, chiqish maʼlumotlari va biznes xatolari icode bilan kodlanadi. Bitta soʻrov multiplekslash orqali bir vaqtda chaqiruvlar va server tomonidan oqimli yuborishni qoʻllab-quvvatlaydi, shuningdek, inkremental enum va brauzer tomonidan chaqirish moduli faqat konvensiyaga asoslangan, makrosiz skanerlash orqali avtomatik yaratiladi.

## Dizayn maqsadlari

- Birlashtirilgan koʻp protokollu server: HTTP/1.1 standart holatda taqdim etiladi, TLS, HTTP/2 (toʻliq ichki ishlab chiqarilgan QUIC) va HTTP/3 esa xususiyatlar orqali talabga koʻra yoqiladi, bir xil yoʻnaltirish va oqimli javob abstraksiyasini ochib beradi.
- Tugun-loyihalashtirilgan kilitsiz arxitektura: hioʻning yadro uchun alohida voqealar sikli modelini meros oladi; issiq yoʻllarda yadro oʻrtasidagi kilidler, atomik operatsiyalar yoki dinamik dispatch boxing paydo boʻlmaydi, middleware zanjiri esa kompilyatsiya vaqtida monomorfizatsiya qilinadi.
- Guruhlangan toʻplamli qayta ishlash va multiplekslash oqimi: yoʻnalishlarga mustaqil middlewareʻlarni oʻrnatishni qoʻllab-quvvatlaydi. Bir xil yoʻnalishga bir vaqtda tushgan chaqiruvlar bitta PUT ga joylashtiriladi; server ularni bir vaqtda bajarib, aniq ramka bilan chegaralangan oqim orqali bajarilish tartibi boʻyicha natijalarni qaytaradi, shuningdek, bitta chaqiruv uchun uzluksiz server tomonidan yuborishlarni ham qoʻllab-quvvatlaydi.
- Yozish boshi toʻsigʻi mexanizmi: kod generatori kompilyatsiya vaqtida interfeys imzolarini SetCookie yoki SetHeader boʻyicha skanerlab, RpcHandler::writes_head ni hosil qiladi. Server javob boshliqlarini yuborishni barcha yozish boshi chaqiruvlari yakunlanishigacha kechiktiradi, soʻng boshliqlarni birlashtirib, oqimli chiqishni davom ettiradi.
- Yagona yadroli kilitsiz dinamik sertifikat keshi: SNI orqali talabga koʻra yuklanadi va bir vaqtda tushgan soʻrovlarni birlashtiradi, wildcard ulashish va muddati tugash qaytarilishlarini qoʻllab-quvvatlaydi. Bir xil kesh instans ALPN ga asosan mos ravishda TCP va QUIC server konfiguratsiyalarini chiqaradi.
- Faqat konvensiyaga asoslangan, makrosiz kod yaratish: Rust sintaksisini tahlil qilib, konvensiya katalogini va ochiq async funksiyalarni skanerlaydi, qayta ishlatilmaydigan IDʻlarga ega funksiyalar roʻyxati va dispetcherni inkremental ravishda saqlab turadi, talabga koʻra daraxt shakllanadigan JS modullari va [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) ga mos toʻliq tur deklaratsiyalarini yaratadi.
- Birlashtirilgan avtomatik to‘plamlar va CAPTCHA qayta ishga tushirish: brauzer vaqtida ishlash har bir yo‘nalish bo‘yicha mikrovazifalarni avtomatik ravishda to‘playdi; server tomonidagi oqimli chaqiruvlar mustaqil ravishda yuboriladi va bekor qilishni qo‘llab-quvvatlaydi. CAPTCHA holat kodi ishga tushirilganda, pop-uplar birlashtirilmaydi—har bir chaqiruv alohida qayta ishga tushiriladi va ma’lumotlar so‘rov boshliqlari orqali qaytariladi.
- To‘liq uzilishsiz qayta ishga tushirish va sokin o‘chirish: ShutdownFlag signali orqali o‘chirish jarayonini boshqaradi va Linux’da systemd bilan hamkorlikda paket yo‘qotishsiz issiq qayta ishga tushirish jarayonini ta’minlaydi; bu TCP ko‘chirish va DCID kodlashiga asoslangan yadro darajasidagi QUIC yo‘nalishni qamrab oladi.

## Modul tuzilishi

Bu ish maydoni faqat yuqori darajadagi RPC to‘plamini o‘z ichiga oladi:

- asosiy modul (hio_api_core): icode asosidagi oqimli to‘plamli ishlov berish yadrosi, aniq javob ramkalarini, holat holat kodlarini, Ctx so‘rov konteksti va xususiyatlarga kirishni, har bir to‘plam uchun ekstraktor keshini, RpcHandler::writes_head yozish boshi to‘sig‘ini va StreamTx’ni belgilaydi.
- kuki (hio_api_cookie): Qurilma kuki vositasi va qurilma ID ekstraktori; bitta i Cookie o‘zgarmas uzunlikdagi identifikator va chiqarilish sanasini o‘z ichiga oladi.
- CAPTCHA (hio_api_captcha): CAPTCHA qayta ishga tushirish ma’lumotlari ekstraktori, c boshliqdagi padsiz base64url’ni dekodlaydi.
- gen (hio_api_gen / hio-api-gen): Rust sintaksisini skanlash va kod yaratish CLI vositasi, clap_args orqali argumentlarni tahlil qiladi va o‘zgaruvchan barqaror Func enum, server tomonidagi dispetcher, frontend kodek modullari hamda tur deklaratsiyalarini yaratadi.
- js: brauzer tomonidagi vaqtida ishlash _.js, mikrovazifa asosidagi avtomatik birlashtirilgan to‘plam navbati, oqimli ramka tahlili, mustaqil CAPTCHA qayta ishga tushirish va holat kodlari hooklarini ta’minlaydi.

## Backend ergonomikasi

### Sof konvensiya, makrosiz interfeys ta’rifi

[hpc](https://github.com/i18n-site/hpc) katalog konvensiyalariga muvofiq, ildiz ostidagi ochiq submodullar skanlanadi va yo‘nalish guruhlari bilan mos keladi; submodul ichidagi ochiq async funksiyalar biznes funksiyalariga protsedural-makro izohlar talab qilmasdan to‘g‘ridan-to‘g‘ri interfeys sifatida ochiladi.

Masalan, katalog mosligi quyidagicha:

- api/mod.rs dagi pub mod pub_api gen::pub_api yo‘nalish moduli sifatida ochiladi.
- api/auth.rs dagi pub async fn signin o‘sha guruh ostida interfeys sifatida ochiladi.

Parametrlar sintaksis tahlili paytida avtomatik ravishda tur bo‘yicha tasniflanadi:

- Framework primitivlari va tutqichlari, jumladan &Ctx, SetCookie, SetHeader va StreamTx, frontend parametrlar ro‘yxatiga kiritilmaydi.
- Ekstraktorlar Ext orqali yagona usulda e'lon qilinadi, masalan, Ext(user): Ext<AuthUser>; biznes turlari to'liq yo'llardan foydalanadi, masalan, Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, ular server tomonidagi kontekst tomonidan avtomatik ajratib olinadi.
- Qolgan barcha parametrlar e'lon qilingan tartibda front-end chaqiruvi argumentlariga moslashtiriladi, butun yuklama esa icode ko'rinishida uzatiladi.

Biznes funksiyasiga misol:

```rust
use hio_api_core::{Ext, Result, SetCookie, State, StreamTx};
use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct User {
  pub id: u64,
  pub name: String,
}

#[derive(Encode, Decode)]
pub enum SigninErr {
  BadPassword,
  Locked,
}

// Unar chaqiruv: maxsus xato turi kerak bo'lmasa, ikkinchi umumiy parametrni tushirib qoldiring.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Maxsus ekstraktorlar va qat'iy tiplangan biznes xatolari.
pub async fn profile(
  user: Ext<AuthUser>,
  ip: Ext<hio_srv_mw::Ip>,
) -> Result<User, SigninErr> {
  let _ = ip;
  Ok(User {
    id: user.id,
    name: user.name,
  })
}

// Sarlavhani yozish interfeysi: signaturada SetCookie yoki SetHeader mavjud bo'lsa, generatsiya qilingan writes_head qiymati true deb belgilanadi
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Ixtiyoriy sinov yuklamasi bilan CAPTCHA holat kodini qaytaradi.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Biznes xatolari ? orqali avtomatik ravishda qat'iy tiplangan xato freymlariga aylantiriladi.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Server tomonida oqimli push: StreamTx orqali yozuvlarni uzluksiz yuborish.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Mijoz uzilib qolganda, send xato qaytaradi; darhol chiqing va yuqori oqim vazifasini bo'shating.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstraktorlar va batch ichida keshlash

Bir xil batchdagi parallel chaqiruvlar so'rov konteksti Ctx dan birgalikda foydalanadi. Maxsus ekstraktor Extract ni amalga oshirgach, u shu batch doirasidagi thread-local kontekstda TypeId bo'yicha keshlanadi; bu bir nechta parallel ichki chaqiruvlarning avtorizatsiya holati yoki ma'lumotlar bazasiga ortiqcha so'rov yuborishining oldini oladi.

```rust
use hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // Joriy sub-chaqiruvni framework holat kodi orqali bevosita to'xtatish.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Yozish-boshlig'i to'sig'i va bir vaqtda bajarish

HTTP javob sarlavhalari birinchi tana bo'lagidan oldin yuborilishi shart; aks holda server Set-Cookie yubora olmaydi.

Kod generatori biznes funksiyalari imzolari asosida RpcHandler::writes_head(&self, func_id: u32) -> bool ni yaratadi; server partiya tarkibida yozish-boshlig'i chaqiruvlari bor-yo'qligiga qarab chiqish rejimini almashtiradi:

- Yozish-boshlig'i interfeyslari bo'lmagan oddiy pariyada eng tashqi o'rta qatlam HTTP javob sarlavhalarini yozgandan keyin darhol yuboradi; sub-chaqiruvlar bir vaqtda bajariladi va ramkalarni tugallanish tartibida qayta yozadi.
- Pariya tarkibida yozish-boshlig'i interfeyslari bo'lsa, barcha sub-chaqiruvlar bir vaqtda ishga tushadi, ammo HTTP javob sarlavhalarini yuborish har bir yozish-boshlig'i chaqiruvi tugaguncha kechiktiriladi; oldinroq tugallangan oddiy chaqiruvlardan kelgan ramkalar xotira buferida saqlanadi. So'nggi yozish-boshlig'i chaqiruvi tugaganda yoki erta chiqib ketganda, javob sarlavhalari birlashtiriladi va darhol yuboriladi, bufer bo'shatiladi va to'g'ridan-to'g'ri oqimli chiqish davom etadi.

### Yo'nalishlar, o'rta qatlam va qozirish

Yo'nalishlar zanjir asosidagi umumiy yig'ilishdan foydalanadi, oddiy HTTP yo'llari va guruhlangan partiya ishlovi yo'llarining birga mavjudligini qo'llab-quvvatlaydi; barcha yo'llar va o'rta qatlamlar kompilyatsiya vaqtida monomorfizatsiya qilinadi, dinamik dispatch xarajatlari yo'q. Qatlamlar ro'yxatga olish tartibida ichkaridan tashqariga qoplanadi; keyinroq ro'yxatga olingan qatlamlar tashqi tomonda joylashadi va so'rovlarni birinchi bo'lib oladi.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Ochiq guruh: qurilma identifikatori Cookie o'rta qatlamini o'rnatish
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Tasdiqlash guruhi: asosiy yo'lga birlashtirishdan oldin mustaqil o'rta qatlamni ixtiyoriy qo'shish
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Odatiy HTTP yo'li.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Umumiy tashqi o'rta qatlam.
    .layer(RealIp::new().trusted())
    .layer(
      Cors
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Kross-domain qurilma kukilari uchun ishonch ma'lumotlarini aniq ravishda yoqish talab qilinadi
        .with_credential(true)
        // CAPTCHA qayta so'rov sarlavhasi aniq oq ro'yxatga kiritilishini talab qiladi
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

Asosdagi hio_srv::Server driverga maxsus kirish nuqtalarini taqdim etadi: Server::on(core, addr) va Server::with_listener(listener); h3 imkoniyati yoqilganda, with_alt_svc va serve_h3(app, h3_cfg) bir xil portda HTTP/1.1, HTTP/2 va HTTP/3 xizmatlarini bir vaqtda taqdim etish imkonini beradi, bu yerda yo'nalish, vosita va to'xtatish belgisi umumiy bo'ladi.

### Vositalar va so'rov vositalari

[set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) va [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) dan olingan va pog'ona-mahalliy vositalar hamda ekstraktorlarga aylantirilgan. Qurilma Kukilari `hio_api_cookie` tomonidan, umumiy maqsadli HTTP vositalari `hio_srv_mw` tomonidan, CAPTCHA ishonch ma'lumotlari esa `hio_api_captcha` tomonidan taqdim etiladi:

- CookieI: qiymati o'n olti baytli qurilma identifikatori va to'rt belgili o'zgarmas chiqarilish sanasidan iborat bo'lgan yagona i kukisidan foydalanadi; mavjud bo'lmasa yoki noto'g'ri formatda bo'lsa, tasodifiy baytlar generatsiya qilinib, base64url kodlangan holda yetkaziladi, xususiyatlari HttpOnly, Secure, Path=/, Partitioned bo'lib, maksimal muddati to'rt yuz kun.
- Avtomatik yangilanish: chiqarilish sanasi deffolt ~12 kunlik yangilanish oralig'idan oshsa yoki kelajakda bo'lsa, o'sha i yangilangan chiqarilish sanasi bilan qayta chiqariladi; oralikdagi so'rovlarga javob sarlavhasi yozilmaydi. Chegara proksi-serverlari dastlabki 22 belgini barqaror yo'nalish kaliti sifatida ishlatadi.
- Domeyn siyosati: deffolt sifatida CookieDomain::AUTO_TLD o'zlashtiriladi, u so'rov Hostidan oxirgi ommaviy sufiks belgisini ajratib oladi (with_tld_level orqali sozlanadi); belgilangan domeyn uchun CookieDomain::fixed va joriy Host doirasiga chegaralangan CookieDomain::HOST_ONLY ham qo'llab-quvvatlanadi.
- RealIp: proksi sarlavhalari deffolt holda ishonchli hisoblanmaydi; .trusted() chaqirilgandan so'ng, mijozning haqiqiy manzili CF-Connecting-IP, X-Real-IP, X-Forwarded-For ustuvorlik tartibida aniqlanadi, agar hech bir sarlavha mos kelmasa yoki ishonch yoqilmagan bo'lsa, sherik ulanish manziliga qaytadi.
- CaptchaToken: c qayta so'rov sarlavhasidan base64url CAPTCHA ishonch ma'lumotini o'qib oladi va uni API tekshiruvi uchun kontekstga kiritaadi.
- Cors: CorsOrigin::Any, CorsOrigin::Echo va CorsOrigin::Fixed qo‘llab-quvvatlanadi; OPTIONS preflight so‘rovlari avtomatik ravishda to‘xtatib olinadi va 204 qaytariladi; standart holatda faqat content-type ruxsat etiladi, captcha sarlavhasi esa allow_header(hio_api_captcha::CAPTCHA_HEADER) orqali qo‘shiladi.
- BodyLimit: so‘rov tanasining bayt uzunligi chegarasini middleware bosqichida tekshiradi va oshirganda 413 Payload Too Large qaytaradi.
- TraceLog: mos Info log maqsadi yoqilganda, har bir so‘rovning usuli, yo‘li, holat kodi, qarama-qarshi manzili va mikrosekundlik davomiyatini yozib oladi.

## Wire protokoli va holat kodlari

### So‘rov va javob ramkalari

So‘rov usuli PUT ga o‘rnatilgan; tanasi yagona icode-kodlangan CallLi:

- id_li: chaqiruvlar ketma-ketlik raqamlari ro‘yxati; ketma-ketlik raqamlari bir xil partiya ichida noyob hisoblanadi.
- func_li: Funksiyalar enum ordinalari ro‘yxati
- arg_li: Mos argumentlar uchun icode-kodlangan bayt yuklamalari ro‘yxati

Javob HTTP 200 qaytaradi, HTTP/1.1 Transfer-Encoding: chunked yoki HTTP/2 va HTTP/3 ning DATA oqimi ichida aniq uzunlikka asoslangan ramkalashdan foydalanadi; tahlil transport qatlamining segmentatsiya chegaralaridan mustaqil:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Bir xil partiya ichida turli call_id’lar haqiqiy bajarilish tartibida yozib qaytariladi; server tomonidagi streaming nuqtasi bir xil call_id uchun bir nechta ketma-ket StreamItem ramkalarini chiqaradi, keyin StreamEnd yoki xato ramkasi keladi. call_id 0 bo‘lsa, bu partiya darajasidagi ramkalash xatosini, masalan, dekodlash muvaffaqiyatsizligi, son ortig‘i yoki hajm chegarasidan oshishni bildiradi.

### Holat kodlarining ta’riflari

Asosiy ifodada har bir chaqiruv holati uchun u8 ishlatiladi; framework quyidagi semantikani ajratib qo‘yadi:

- Ok: Yagona chaqiruv muvaffaqiyatli bajarildi; payload qaytish qiymatining icode baytlari
- StreamItem: Yagona streaming ma’lumot elementi; payload element turining icode baytlari
- StreamEnd: Streaming odatiy tarzda yakunlandi; payload bo‘sh
- Err: Biznes qatlam xatosi qaytarildi; payload endpoint xato turining icode baytlari
- Captcha: Inson tekshiruvi talab etiladi; payload ixtiyoriy captcha sinov ma’lumotlari
- NeedSignin: Tizimga kirilmagan yoki sessiya muddati tugagan
- NoPermission: Yetarli huquqlar yo‘q
- RateLimit: Tezlik chegarasi ishga tushdi
- MissFunc: Funksiya ordinali topilmadi yoki foydadan chiqarilgan
- ArgsInvalid: so‘rov tanasi, kirish argumentlari yoki captcha so‘rov sarlavhasini dekodlashda muvaffaqiyatsizlik.
- BatchLimit: Partiya boshiga chaqiruvlar soni yoki payload hajmi chegaradan oshdi
- Internal: Kutilmagan ichki server xatosi
- MiddlewareErr: Middleware rad etdi yoki bajarilishda muvaffaqiyatsizlik

### Captcha qayta sinash mexanizmi

Bir necha bir vaqtdagi sub-chaqiruvlar bir vaqtda Captcha'ni ishga tushirganda, frontend captcha so'rovlari biriktirilmaydi; aksincha, har bir call_id uchun foydalanuvchi tomonidan ro'yxatdan o'tkazilgan asinxron captcha funksiyasi mustaqil ravishda chaqiriladi, so'ngra HTTP so'rov boshidagi `c` sarlavhasida base64url kredensialni o'z ichida saqlagan yagona PUT so'rovi serverga qayta yuboriladi.

## Kod yaratish va inkremental rivojlanish

### Skanerlash va CLI argumentlari

CLI vositasi clap_args orqali argumentlarni tahlil qiladi va belgilangan manba katalogi ostidagi ochiq modullar va funksiyalarni skanerlaydi:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Pozitsion argument: Rust API manba katalogi (ichida mod.rs yoki lib.rs bo'lgan) yo'li.
- --rs: Yaratilgan Rust enumlar, marshrut bog'lamalari va dispatcher uchun chiqish katalogi
- --js: Yaratilgan frontend kodlar, endpoint funksiyalari va tur deklaratsiyalari uchun chiqish katalogi
- --runtime: Yaratilgan koddagi frontend runtime import yo'li; standart qiymat ./_.js
- --icode-pkg: Yaratilgan koddagi icode asosiy runtime import paket nomi; standart qiymat @i18n.site/icode.
- --bigint-type: Belgilangan tur aliasini BigInt kodiga (u64n yoki i64n) moslashtiradi; vergul bilan ajratilgan qiymatlar yoki takroriy bayroqlarni qo'llaydi.

### Inkremental ravishda barqaror enumlar va argument strukturalarini yaratish

Har bir skanerlashda avval mavjud yaratilgan fayllar o'qiladi va raqamlash funksiyaning to'liq nomi bo'yicha moslashtiriladi; yangi funksiyalar keyingi ketma-ket raqamni oladi, o'chirilgan funksiyalar o'z raqamini hech qachon qayta ishlatilmaydigan izoh o'rnini egallash sifatida saqlab qoladi, bir xil nomli qayta tiklangan funksiya esa o'zining asl raqamidan foydalanishda davom etadi, bu kulrang chiqarishlar va issiq qayta ishga tushirishlar davomida versiyalar orasida protokol mosligini ta'minlaydi:

```rust
// TAHRIRLAMANG, hio_api_gen tomonidan yaratilgan

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Biznes funksiya argumentlari (framework parametrlaridan tashqari) uchun quyidagi qoidalar avtomatik qo'llanadi:

- Nul biznes argumenti: bo'sh to'g'ridan-to'g'ri yuklama yuboriladi; struktura yaratilmaydi.
- Bitta biznes argumenti allaqachon maxsus struktura bo'lsa: o'sha struktura to'g'ridan-to'g'ri qayta ishlatiladi.
- Yakka scalar, konteyner yoki enum kirish parametrlari hamda koʻp parametrli funksiyalar yaratilgan faylda icode metamaʼlumotlarining trailing annotationlarini olib yuradigan yashirin kirish strukturasini avtomatik ravishda sintez qiladi; bu esa keyinchalik oxiriga ixtiyoriy parametrlarni qoʻshishda eski mijozlar bilan moslikni buzmasdan osonlashtiradi.
- Agar biznes funksiyasi argumentlarni &str yoki &[u8] sifatida qabul qilsa, hosil qilinadigan argument struktura avtomatik ravishda umr parametrlarini olib, so'rov buferidan nol nusxalash orqali dekodlash bilan qarz oladi; oxiridagi ketma-ket Option parametrlari avtomatik ravishda icode standart qiymat belgilari bilan belgilanadi.

### Turlarning yetib borilishini kuzatish va tekshirish

Skaner har bir yo'l orqali ochib berilgan ildiz interfeys turlaridan boshlab, argumentlar, qaytariladigan qiymatlar, StreamTx elementlari va biznes xatolari orqali pastga qarab izlaydi va modullar hamda ish stoli bo'ylab havola qilingan maxsus strukturalar, enumlar va tur aliaslarini kuzatadi:

- Faqat interfeysdan aslida yetib borish mumkin bo'lgan turlar generatsiya qilinadi; ichki maxfiy ma'lumot tuzilmalari frontendga ochilmaydi.
- Umumiy strukturalar interfeys tur argumentlariga ko'ra monomorfizatsiya qilinadi; tur aliaslari shaffif tarzda yechiladi.
- Maydon darajasidagi o'tkazish va const standart atributlar sinxronlashtiriladi; agar standart qiymat statik tomonda baholab bo'lmaydigan murakkab ifodani o'z ichiga olsa, skanlash vaqtida xato qayd etiladi.
- To'la oltmush to'rt bit aniqlikni talab qiluvchi butun son turlari uchun --bigint-type belgilangan aliasni BigInt kodekka bog'laydi, bu brauzer ikki xilli aniqliqli real sonlaridan kelib chiqadigan aniqlik yo'qotilishining oldini oladi.
- Agar yetib borish mumkin bo'lgan maxsus turda icode Encode yoki Decode derive yo'q bo'lsa, skanlash bosqichi aniq fayl yo'li bilan xato qayd etadi.

### JS mahsulot tuzilishi va izohlar o'tkazilishi

[icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) ning statik kompilyatsiya uslubi asosida frontend kodini generatsiyalash sof Rust'da amalga oshiriladi va host Node yoki Bun runtime'ga bog'liqlik yo'q:

- Strukturalar va tupellar o'zlarining kompakt joyli massiv ifodalashini saqlab qoladi; kompilyatsiya paytida takror ishlatiladigan tabiiy kombinatorlar umumiy _e.js va _d.js fayllariga ajratiladi; bir xil sim imzoga ega turlar qayta ishlash uchun avtomatik ravishda qayta eksport qilinadi, bu bundler tomonidan talabga ko'ra daraxt tozalashni imkon qiladi.
- Har bir struktura bilan sinxron ravishda maydon-indeks doimiy obyekti generatsiya qilinadi, u massivni dekonstruksiya qilishni hamda indeks doimiy orqali nom asosida maydonga kirishni qo'llab-quvvatlaydi, obyektni o'rgash xarajatlari nolga teng.
- Yuklamsiz enumlar nomlangan butun son doimiy obyektlarini generatsiya qiladi; yuklamali enumlar diskriminant tupel birlashmalarini generatsiya qiladi; biznes xato enumlari va strukturalari mos chaqiruvning xato dekodlovchisiga avtomatik ravishda bog'lanadi.
- Har bir interfeys fayli ./_.js dan asosiy chaqiruv primitivlarini import qiladi va funksiya ID, kirish kodlovchi, chiqish dekodlovchi hamda xato dekodlovchini avtomatik ravishda bog'laydi.
- U, shuningdek, sinxron ravishda to‘liq .d.ts deklaratsiya fayllarini yaratadi; barcha maydon nomlari, maydon-indeksi doimiy turlari va enum variantlari ta’riflarini saqlab qolish uchun TypeScript nomlangan tupllaridan foydalaniladi.
- Rust manbasidan hujjat izohlarini ajratib olib, ularni avtomatik ravishda yaratilgan .js va .d.ts fayllaridagi funksiyalar, parametrlar, strukturalar, maydonlar va enum variantlariga o‘tkazadi.

## Frontend ergonomikasi

### Ish vaqti konfiguratsiyasi

Frontend ish vaqti ./_.js fayli State, StatusError va quyidagi muhit konfiguratsiyasi hooklarini eksport qiladi:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// API asosiy manzili yoki yo‘l prefiksini belgilang
setBase('/api')

// Ixtiyoriy: to‘plam chegarasini sozlang (standart: har bir to‘plamda 64 ta element va 256 KiB gacha).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Asinxron CAPTCHA pop-up mantiqini ro‘yxatdan o‘tkazing; har bir ishga tushirish uni alohida chaqiradi, birlashtirmaydi
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Global status-kod hookini ro‘yxatdan o‘tkazing; qaytish qiymatidan obunani bekor qilish uchun foydalanish mumkin.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Biznes qo'ng'iroqlari va avtomatik to'plaml

Yaratilgan frontend funksiyalari oddiy async funksiyalar bilan bir xil ishlaydi; runtime har bir yo‘nalish uchun kutilayotgan navbatni saqlaydi va signal hamda boshliqlarni ixtiyoriy oxirgi parametr orqali uzatishni qo‘llab-quvvatlaydi:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Bir xil voqealar sikli doirasida bir xil yo‘nalishga qo‘llanilgan chaqiruvlar mikrovazifalar orqali avtomatik ravishda bitta PUT ga birlashtiriladi
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Maydonlarga destruktivlashtirish yoki struktur indeksli konstantalar orqali kirish mumkin, qo‘shimcha qoplamali obyektlar yo‘q
const [uid, name] = user
console.log(uid, name, user[User.name])

// Kuchli tiplangan biznes xatolari avtomatik ravishda dekodlanadi va keyin tashlanadi
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Noto‘g‘ri parol')
  }
}

// Server tomonidagi oqimlar AsyncIterable qaytaradi va AbortSignal orqali faol bekor qilishni qo‘llab-quvvatlaydi
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Paketlash va bevosita yuborish qoidalari:

- Bir xil yo‘nalishdagi birlik chaqiruvlar navbatga qo‘yiladi, navbatni birgalikda to‘ldirish uchun birinchi elementga mikrovazifa belgilanadi; navbatdagi elementlar soni yoki kodlangan baytlar soni chegaraga yetganda, paket darhol yuboriladi.
- Qayta so'rovlar, captcha boshlig'i c'ni olib yuruvchilar, bir paketli bayt chegarasidan oshadigan katta hajmdagi yuklamalar va server tomonidagi oqimli so'rovlar avtomatik ravishda paketli navbatni chetlab o'tib, mustaqil PUT so'rovlarini yuboradi; bu esa oqimli so'rovning frontend tomonidan bekor qilinishi bir xil paketdagi qisqa so'rovlar tasodifan to'xtab qolishiga sabab bo'lishining oldini oladi.

## Dinamik sertifikat keshi

Ko'p domenli TLS va QUIC holatlari uchun sertifikat yuklash shartnomasi va bir yadroli qulfasiz kesh taqdim etiladi:

- Ajratilgan saqlash moslashuvi: hio_cert_trait::CertLoader Send chegarasini talab qilmaydi, shuning uchun pastki qatlam thread-lokal aloqa havuzini bevosita ushlab turishi mumkin; load ixtiyoriy SNI'ni qabul qiladi (SNI mavjud bo'lmasa CertScope::Default qaytaradi) va Exact hamda Wildcard qamrov turlarini qo'llab-quvvatlaydi.
- Bir vaqtda birlashtirish va chiqarish: hio_cert::CertStore yadro boshiga Rc orqali ulashiladi; bir xil domen uchun bir vaqtda sovuq yuklashlar timeout nazorati bilan bir yuqori oqimli olishga birlashtiriladi; S3-FIFO va LRU chiqarish siyosatlarini, bo'sh natijalar va xatolar uchun manfiy keshlashni, shuningdek fon davriy tozalashni qo'llab-quvvatlaydi.
- Muddat xavfsiz olib tashlash: muddati o'tgan sertifikat aniqlanganda, barg sertifikatining SHA-256 identifikatsiyasini o'z ichiga olgan ExpiredCert CertLoader::remove ga uzatiladi; bu bir vaqtda yangilanishda yangi chiqarilgan sertifikatning tasodifan o'chirilishining oldini oladi.
- Protokollararo qayta foydalanish: bir xil CertStore sozlangan ALPN ro'yxatlariga muvofiq resolve_tcp va resolve_quic orqali TCP va QUIC server konfiguratsiyalarini yaratadi va keshlaydi, shuningdek TLS qo'l siquvi bilan bevosita integratsiya uchun SniResolve interfeysini amalga oshiradi.

## Yumshoq to'xtatish va uzluksiz qayta ishga tushirish

### To'xtatish signallari va aloqalarni bosqichma-bosqich yopish

Server hio_signal::ShutdownFlag orqali interrupt va termination signallarini kuzatadi (Server::with_shutdown_flag yoki façad Server::with_ctrl_c):

- Signal qabul qilinganda, yangi aloqalarni qabul qilishni darhol to'xtatadi, faol bo'lmagan uzoq muddatli aloqalarni uyg'otib yopadi; bir vaqtda faol HTTP/2 va HTTP/3 aloqalarga GOAWAY freymarini yuborib, mijozlarni ko'chish haqida ogohlantiradi.
- drain_timeout oynasi ichida borayotgan so'rovlar va faol oqimlarning tabiiy ravishda tugashini kutadi, so'ngra qolgan aloqalarni yumshoq tarzda qaytarib oladi va timeout bo'yicha jarayonni to'xtatadi.

### Linux isit qayta ishga tushirish va systemd integratsiyasi

Linux’da har bir yadro uchun mustaqil voqealar tsikli arxitekturasini nishon olib, hio_restart va hio_quic_dcid paketlar yo‘qotilmasdan issiq qayta ishga tushirishni birgalikda ta’minlaydi:

- Yadro darajasida trafikni bo'lish va TCP ko'chirish: har bir ishchi yadro SO_REUSEPORT orqali portda tinglaydi; Linuxda KernelRouter umumiy xarita yaratadi va BpfProg (BPF_PROG_TYPE_SK_REUSEPORT) ni ulaydi. Yangi instans tayyor bo'lgach, active_gen generatsiyasi yangi ulanishlarni yangi jarayonga yo'naltirish uchun almashtiriladi, net.ipv4.tcp_migrate_req esa hali accept orqali olinmagan qo'liq ulanishlarni ko'chiradi.
- DCID asosida QUIC yo'nalishi: QUIC serveri sehrli versiya, generatsiya raqami va ishchi yadro ID'ini manzil ulanishi identifikatori DcidRoute'ga kodlaydi. Yangilash davrida eBPF dasturi uzun sarlavhalı qo'liq paketlarini yangi generatsiyaga, eski generatsiyani olib yuruvchi qisqa sarlavhalı ma'lumot paketlarini esa eski jarayonning mos yadrosiga qaytaradi; u esa mijozlar ko'chirilishini yo'naltirish uchun HTTP/3 GOAWAY berish orqali hamkorlik qiladi.
- systemd muvofiqlashtirish jarayoni: xizmat birligi Type=notify rejimidan foydalanadi; SdNotify systemd'ga Tayyor, Qayta yuklanish va To'xtash holatlarini bildiradi, eski instansni bo'shatishni bildirishdan oldin BPF xaritasi fayl desriptorini Unix domen soketi orqali topshiradi.
- Rivojlantirish mashinasi va cheklangan muhitda zaxira rejim: macOS'da yoki CAP_BPF / CAP_NET_ADMIN imtiyozlari yetishmaydigan muhitlarda tizim tinglovchi fayl desriptorini Unix domen soketi orqali SCM_RIGHTS (handoff_listener) bilan topshirishga avtomatik o'tadi va GOAWAY bilan birgalikda ulanishlarni bo'shatishni yakunlaydi.

## Bu ish joyini qurish

Kretlar reestr `versiya`si yonida `yo'l` talabi orqali runtime'ga bog'liq, shuning uchun [hio](https://atomgit.com/net3/hio) kopyalash bu repozitoriy yonida bo'lishi kerak. `cargo publish` yo'lni tashlab, versiya talabini saqlaydi, shu sababli mahalliy tuzilma chiqarishni o'zgartirmaydi.
