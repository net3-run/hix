[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglizcha](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Xitoycha (soddalashtirilgan)](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API stekiga mo'ljallangan makrosiz skanerlash va kod generatsiya qilib berish vositasi.

U Rust manba kodlarini an'anaviy katalogdan o'qiydi, ochiq asinxron funksiyalardan yetib boriladigan barcha wire-format tiplarni hal qiladi va Rust icode bilan bayt bo'yicha mos brauzer kodlash/dekodlash modulilari hamda barqaror Rust disperserini chiqaradi.

## O'rnatish

```sh
cargo install --path gen
```

## Ishlatish

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametrlar:

- `<api_dir>`: `mod.rs` yoki `lib.rs` ni o'z ichiga olgan katalog; uning ostidagi har bir ochiq submodule yo'nalish guruhiga mos keladi.
- `--rs`: `func.rs`, `mod.rs` va har bir yo'nalish uchun disperser fayllari chiqariladigan katalog.
- `--js`: kodlash/dekodlash modullari, doimiy qiymatlar va `.d.ts` deklaratsiyalari chiqariladigan katalog.
- `--runtime`: front-end runtime uchun import yo'li, standart qiymat `./_.js`.
- `--icode-pkg`: front-end icode runtime uchun paket nomi yoki manba yo'li, standart qiymat `@i18n.site/icode`.
- `--bigint-type`: `u64n` yoki `i64n` BigInt kodlash/dekodlashiga moslanadigan tip aliaslari; takrorlab yoki vergul orqali ajratib berilishi mumkin.

## Skanerlash qoidalari

Yo‘llar `api_dir` ostidagi oshkora submodullardir; modul ichidagi har bir oshkora `async fn` interfeys hisoblanadi, parametrlar tartibi esa sim formati tartibini belgilaydi. Yo‘l ostidagi ichki oshkora modullar o‘sha yo‘l guruhida qoladi.

Ramka parametrlari frontend imzolaridan chiqarib tashlanadi:

- `&Ctx`.
- `SetCookie` va `SetHeader`—agar ulardan biri mavjud bo‘lsa, interfeys javob sarlavhalarini yozuvchi sifatida belgilanadi.
- `Ext<T>`—so‘rov kontekstidan ajratib olinadi va `Ext(Rc<T>)` ko‘rinishida uzatiladi.
- `StreamTx<T>`—interfeysni server tomonidagi oqimli chaqiruv sifatida belgilaydi; kirish turi `T` hisoblanadi.

Qolgan barcha parametrlar ish parametrlari hisoblanadi. Funksiya `hio_api_core::Result<T>` yoki `hio_api_core::Result<T, E>` qaytaradi; oqimli funksiyalar esa `hio_api_core::Result<()>` yoki `hio_api_core::Result<(), E>` qaytaradi. Sim darajasidagi `Result<T, E>` kirish parametrlari yoki oqim elementlari uchun ikkala tur parametrini aniq ko‘rsatish shart bo‘lib, ular `core::result::Result` ko‘rinishida beriladi.

Yaratilgan artefaktlar yo'llari ASCII bo'lishi shart. ASCII kichik-hurufga keltirishdan so'ng, yo'llar o'rnatilgan fayllar bilan va o'zaro takrorlanishlar bo'yicha tekshiriladi; ASCII bo'lmagan yo'llar yoki to'qnashuvlar har qanday fayl yozilishidan oldin jarayonni to'xtatadi.

## Funksiyalarning barqaror raqamlanishi

Yaratishdan oldin avvalgi `Func` enum o'qiladi. Mavjud variantlar o'z raqamlarini saqlaydi; o'chirilgan variantlar `// Variant = Id,` izohlari sifatida saqlanib qoladi; yangi variantlar eng yuqori tarixiy raqamdan keyin davom etadi. Raqamlar hech qachon boshqa funksiyalarga qayta taqsimlanmaydi, shu sababli eski mijozlar canary yangilanishlari davomida moslikni saqlaydi. Raqamlar faqat chiqish katalogidagi `func.rs` dan olinadi: agar u yo'q bo'lsa, boshqa yaratilgan fayllar hali mavjud, o'qilmaydigan yoki tahlil qilib bo'lmaydigan bo'lsa, yaratish qayta raqamlash o'rniga butunlay muvaffaqiyatsizlikka uchraydi; butun chiqish katalogini o'chirish qayta raqamlashning aniq usulidir.

## Kirish parametrlarini o'rab olish

Biznes kirish parametrlari yagona nuqtada bir xil tarzda dekodlanadi:

- Biznes kirish parametrlari yo'q: so'rov yuki bo'sh.
- Yagona biznes kirishi struktura: struktura bevosita dekodlanadi.
- Yagona biznes kirishi skalyar, konteyner, tuple yoki enum bo'lsa yoki bir nechta kirish mavjud bo'lsa: yashirin `#[derive(icode::Decode)] struct __<Route><Fn>Args` yaratiladi.
- `&str` qarzlar saqlanib qoladi, shu sababli o'rab oluvchi struktura lifetime ni o'ziga oladi; `&[u8]` `Vec<u8>` sifatida saqlanadi va chaqiruv paytida qayta qarzga olinadi.
- Oxirgi ketma-ket `Option<T>` maydonlari avtomatik ravishda `#[icode(default)]` oladi, shu sababli eski mijozlar ularni tashlab ketishi mumkin.

Har bir route shuningdek `RpcHandler` ni amalga oshiruvchi `Service` va `Router::put` bilan ishlatish uchun `service()` konstruktorini yaratadi.

## Turlar erishuvchanligi

Skanner `mod`, `use` va `pub use` ni kirish parametrlari, qaytish qiymatlari, oqim elementlari va biznes xatolari bo'ylab kuzatib boradi, ish maydoni ichidagi yo'l bog'liqliklarini qamrab oladi va faqat haqiqatan erishiladigan turlarni yaratadi.

- Generik strukturalar va enumlar ularning konkret tur argumentlariga asoslangan holda monomorfizatsiya qilinadi.
- `type` aliaslari avtomatik ravishda kengaytiriladi; `--bigint-type` orqali belgilangan aliaslar fayllarni yaratmaydi va to'g'ridan-to'g'ri BigInt kodekdan foydalanadi.
- Maydon darajasidagi `#[icode(skip)]`, `#[icode(default)]` va literal `#[icode(default = ...)]` sxemaga sinxronlanadi; oddiy `#[icode(default)]` faqat statik ravishda qayta yaratilishi mumkin bo'lgan `Default::default()` dan kelib chiqadi.
- Konteyner darajasidagi va maydon darajasidagi `#[icode(...)]` qat'iy ravishda tahlil qilinadi; noma'lum atributlar va `default = ...` doimo xatolarni keltirib chiqaradi.
- Agar `Default` implatsiyasi qo'lda yozilgan bo'lsa, enumda `#[default]` bo'lmasa yoki bir nechta `#[default]` mavjud bo'lsa, `Result` maydoni bo'lsa, standart qiymat literal bo'lmasa, aniq standart qiymatga ega bo'lmagan maydon standart maydondan keyin joylashsa yoki erishiladigan turda `Encode`/`Decode` derive'lari bo'lmasa, generatsiya manba fayli va qator raqami bilan muvaffaqiyatsiz yakunlanadi.

## Frontend artefaktlari

Frontend artefaktlari `icode.js` ni aks ettiradi:

- Takrorlanuvchi murakkab ifodalar `_e.js` va `_d.js` fayllariga ajratiladi va `/*#__PURE__*/` belgisi bilan ko'rsatiladi; bir xil nomlama ichida bir xil wire formatiga ega bo'lgan turlar birinchi koderni bevosita qayta eksport qiladi.
- Har bir nomlangan tur `<Name>E.js` va `<Name>D.js` fayllarini yaratadi.
- Struktur maydonlari indekslari `export const Name = { field: 0 }` ko'rinishida eksport qilinadi; enum variantlari raqamlari ham shu tarzda eksport qilinadi.
- Har bir route `<route>.js` faylini yaratadi, `--runtime` dan `req` va `stream` ni import qiladi hamda funksiya raqamini, kirish kodlovchisini, natija dekodlovchisini va xato dekodlovchisini bog'laydi.
- `ty.d.ts` struktur nomlangan tupllarni, faqat o'qishga ruxsat etilgan indeks konstantalarini, enum birikmalarini va yuk tashuvchi variantlarni e'lon qiladi.
- `///` hujjat izohlari JS va `.d.ts` fayllariga o'tkaziladi va JSDoc ko'rinishiga aylantiriladi.

## Cheklovlar

- `HashMap` va `HashSet` uchun icode koderi mavjud emas; o'rniga `BTreeMap` va `BTreeSet` dan foydalaning.
- Rekursiv turlar rad etiladi, chunki yaratilgan JS koderi sikllarni ifodalay olmaydi.
- `&[u8]` kirishlari wrapper strukturada `Vec<u8>` sifatida dekodlanadi va chaqirish paytida qayta qarzga olinadi, chunki icode qarzga olingan bayt kesimlari uchun dekodlovchiga ega emas.
- `Cow` faqat `str` ni qo'llab-quvvatlaydi; aniq umrlar orasida faqat `'_` ruxsat etilgan, `'static` va nomlangan umrlar rad etiladi; o'zgaruvchan qarzga olish kirishlari qo'llab-quvvatlanmaydi.
- `cfg` va `cfg_attr` orqali API elementlarini, struktur maydonlarini yoki enum variantlarini chekolab bo'lmaydi; generator komanda satrida maqsadli xususiyatni baholay olmaydi va manba kodining joylashuvi bilan xatolik bildiradi.
