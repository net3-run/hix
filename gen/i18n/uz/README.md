[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Oʻzbekcha](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API texnologiyalar stogʻi uchun nollik makros skanlash va kod generatsiya qurilmasi.

U kelishilgan katalogdagi Rust manba kodini oʻqiydi, ochik asinxron funksiyalarga erishiladigan barcha chiziqli format turlarini tahlil qiladi, barqaror Rust disperserlarini hamda Rust icode ga bayt darajasida mos brauzer kodlash-dekodlash modulini chiqaradi.

## Oʻrnatish

```sh
cargo install --path gen
```

## Ishlatish

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametrlar:

- `<api_dir>`: `mod.rs` yoki `lib.rs` ni oʻz ichiga olgan katalog; undagi har bir ochik bosh modul bir marshrut guruhiga mos keladi.
- `--rs`: chiqariladigan `func.rs`, `mod.rs` va har bir marshrut disperseri kataloglari.
- `--js`: chiqariladigan kodlash-dekodlash modullari, doimiy miqdorlar va `.d.ts` deklaratsiyalar katalogi.
- `--runtime`: old qism runtime import yoʻli, standart `./_.js`.
- `--icode-pkg`: old qism icode runtime paket nomi yoki manba yoʻli, standart `@i18n.site/icode`.
- `--bigint-type`: `u64n` yoki `i64n` BigInt kodlash-dekodlashiga kartalash kerak boʻlgan tur aliaslari; takror kiritilishi yoki vergul bilan ajratilishi mumkin.

## Skanlash kelishuvi

Marshrutlar `api_dir` ostidagi ochik bosh modullardir; modul ichidagi har bir ochik `async fn` bir interfeys hisoblanadi, parametrlar tartibi chiziqli format tartibiga teng. Marshrut ostida jamlanadigan ochik modullar ham shu marshrut guruhiga kiradi.

Framvork parametrlari old qism imzoga kirmaydi:

- `&Ctx`.
- `SetCookie` va `SetHeader` – ularning birortasi topilsa, interfeys javob sarlavhasini yozish sifatida belgilanadi.
- `Ext<T>` – soʻrov kontekstidan ajratilgach `Ext(Rc<T>)` sifatida uzatiladi.
- `StreamTx<T>` – interfeysni server tomonli oqimli chaqiruv sifatida belgilaydi, element turi `T`.

Qolgan parametrlar hammasi biznes kiritma parametrlari hisoblanadi. Funksiya `hio_api_core::Result<T>` yoki `hio_api_core::Result<T, E>` qaytaradi; oqimli funksiyalar `hio_api_core::Result<()>` yoki `hio_api_core::Result<(), E>` qaytaradi. Chiziqli darajadagi `Result<T, E>` kiritma parametri yoki oqim elementi uchun ikkala tur parametri ham aniq koʻrsatilishi shart boʻlib, u `core::result::Result` koʻrinishida renderlanadi.

Generatsiya mahsulotlari yoʻllari ASCII boʻlishi shart. Yoʻllar ASCII katta-kichik harflar jamlashidan soʻng qoʻshilma fayllar va oʻzaro takrorlanish boʻyicha tekshiriladi; ASCII boʻlmagan yoʻl yoki toʻqnashuv har qanday fayl yozilishidan oldin jarayonni toʻxtatadi.

## Barqaror funksiya raqamlari

Generatsiyadan oldin oldingi `Func` enum oʻqiladi. Mavjud variantlar raqamlarini saqlab qoladi, oʻchirilgan variantlar `// Variant = Id,` izohi sifatida saqlanadi, yangi variantlar esa tarixiy eng katta raqamdan keyin davom ettiriladi. Raqam boshqa funksiyaga qayta tayinlanmaydi; kulrang yangilash davrida eski klientlar ham mos keladi. Raqamlar faqat chiqarish katalogidagi `func.rs` dan olinadi: u yoʻq boʻlib, boshqa generatsiya fayllari hali mavjud, oʻqilmaydigan yoki tahlil qilinmaydigan boʻlsa, generatsiya toʻgʻridan-toʻgʻri muvaffaqatsizlik bilan tugaydi va qayta raqamlash olib borilmaydi; chiqarish katalogini butunlay oʻchirishgina aniq qayta raqamlash hisoblanadi.

## Kiritma parametrlarni qoplash

Biznes kiritma parametrlari bir joyda birlikda dekodlanadi:

- Biznes kiritma parametrlari yoʻq: soʻrov yuk boʻsh.
- Yagona biznes kiritma parametri strukturadir: shu strukturani toʻgʻridan-toʻgʻri dekodlash.
- Yagona biznes kiritma parametri sklyar, konteyner, tuple yoki enum boʻlsa, yoki bir nechta kiritma parametri mavjud boʻlsa: yashirin `#[derive(icode::Decode)] struct __<Route><Fn>Args` generatsiya qilinadi.
- `&str` qarzlanish (borrow) saqlanadi, qoplovchi struktura shu sababdan hayot davrini (lifetime) oʻziga oladi; `&[u8]` `Vec<u8>` koʻrinishida saqlanadi, chaqirish paytida yana qarzlanadi.
- Oxiridagi uzluksiz `Option<T>` lar avtomatik ravishda `#[icode(default)]` bilan belgilanadi, eski klientlar ularni chiqarib yuborishi mumkin.

Har bir marshrut uchun `RpcHandler` ni amalga oshiruvchi `Service` hamda `Router::put` uchun moʻljallangan `service()` konstruktor generatsiya qilinadi.

## Turlarga erishiluvchanlik

Skanlashchi kiritma parametrlar, qaytariladigan qiymatlar, oqim elementlari va biznes xatolar boʻylab `mod`, `use` va `pub use` ni kuzatadi, ishlaydigan ish maydonidagi yoʻl bogʻliqliklarini qamrab oladi va faqat haqiqatan erishiladigan turlarni generatsiya qiladi.

- Jenrik strukturalar va enumlar aniq real parametrlar boʻyicha monomorfizatsiya qilinadi.
- `type` aliaslar avtomatik ochiladi; `--bigint-type` koʻrsatgan aliaslar uchun fayl generatsiya qilinmaydi, toʻgʻridan-toʻgʻri BigInt kodlash-dekodlash ishlatiladi.
- Maydonlardagi `#[icode(skip)]`, `#[icode(default)]` va literal `#[icode(default = ...)]` schema bilan sinxronlanadi; xoli `#[icode(default)]` faqat statik qayta tiklash mumkin boʻlgan `Default::default()` boʻyicha xulosa qilinadi.
- Konteyner darajasidagi va maydon darajasidagi `#[icode(...)]` lar qatʼiy tahlil qilinadi; nomaʼlum atributlar hamda `default = ...` har doim xato beradi.
- Qoʻlda yozilgan `Default`, enumda `#[default]` yoʻq yoki bir nechta `#[default]` mavjud, `Result` maydoni, standart qiymat literal emas, standart maydonlardan keyin standart boʻlmagan maydonlar bor yoki erishiladigan turlarda `Encode` yoki `Decode` derive yoʻq boʻlsa, generatsiya muvaffaqatsizlik bilan tugaydi va manba fayl bilan satri raqamini koʻrsatadi.

## Old qism mahsulotlari

Old qism mahsulotlari `icode.js` ga mos keladi:

- Takrorlanadigan murakkab ifodalar `_e.js` va `_d.js` ga ajratiladi, `/*#__PURE__*/` bilan belgilanadi; xonaviy nomlash fazosida chiziqli formati bir xil turlar birinchi kodlash-dekodlashchidan toʻgʻridan-toʻgʻri qayta eksport qilinadi.
- Har bir nomlangan tur uchun `<Name>E.js` va `<Name>D.js` generatsiya qilinadi.
- Struktura maydon indeksi `export const Name = { field: 0 }` koʻrinishida eksport qilinadi; enum variantlar raqamlari ham shunday eksport qilinadi.
- Har bir marshrut uchun `<route>.js` generatsiya qilinadi; u `--runtime` dan `req` va `stream` ni import qiladi, funksiya raqamini, kiritma parametr kodlashchisini, natija dekodlashchisini va xato dekodlashchisini bogʻlaydi.
- `ty.d.ts` struktura uchun nomlangan tuple, oʻqish uchun noziddiy indeksoʻzgaruvchan doimiy miqdorlar, enum ittifoqlari va yukli variantlarni deklaratsiya qiladi.
- `///` izohlar JS va `.d.ts` ga oʻtkaziladi va JSDoc ga aylantiriladi.

## Cheklovlar

- `HashMap` va `HashSet` uchun icode kodlash/koddan chiqarish mavjud emas, iltimos `BTreeMap` va `BTreeSet` dan foydalaning.
- Rekursiv turlar rad etiladi, chunki hosil qilingan JS kodlash/koddan chiqarish sikllarni ifodalay olmaydi.
- `&[u8]` kirish parametri qadoqlangan struktura ichida `Vec<u8>` sifatida koddan chiqariladi, chaqirish paytida esa qarz olinadi, chunki icode da bayt kesimini qarz olib koddan chiqarish vositasi yo‘q.
- `Cow` faqat `str` ni qo‘llab-quvvatlaydi; ochiq ko‘rsatilgan umr muddatlari orasida faqat `'_` ruxsat etiladi, `'static` va nomlangan umr muddatlari rad etiladi; o‘zgaruvchan qarzga olingan kirish parametrlari qo‘llab-quvvatlanmaydi.
- `cfg` va `cfg_attr` API elementlarini, struktura maydonlarini hamda enum variantlarini nazorat qila olmaydi; generator komanda qatorida maqsadli feature ni baholay olmaydi, manba koddagi joylashuvni ko‘rsatgan holda xato beradi.
