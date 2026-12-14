[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Sadə Çin dili](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API texnologiya yığınının sıfır makro əsasında skanlama və kod generasiyası aləti.

O, müəyyən edilmiş qaydalara uyğun qovluqdakı Rust mənbə kodunu oxuyur, açıq asinxron funksiyaların çatdığı bütün xətt formatı tiplərini təhlil edir, sabit Rust paylayıcısını və Rust icode-un bayt səviyyəsində uyğun brauzer kodlaşdırma/açma modullarını yaradır.

## Quraşdırma

```sh
cargo install --path gen
```

## İstifadə

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametrlər:

- `<api_dir>`: `mod.rs` və ya `lib.rs` ehtiva edən qovluq; onun altındakı hər bir açıq alt modul bir marşrut qrupuna uyğun gəlir.
- `--rs`: Çıxışda yaradılan `func.rs`, `mod.rs` və hər bir marşrut paylayıcısının qovluqları.
- `--js`: Çıxışda yaradılan kodlaşdırma/açma modulları, sabitlər və `.d.ts` bəyanatlarının qovluqları.
- `--runtime`: Ön tərəf iş zamanı idxal yolu; standart dəyər `./_.js`-dir.
- `--icode-pkg`: Ön tərəf icode iş zamanı paket adı və ya mənbə yolu; standart dəyər `@i18n.site/icode`-dir.
- `--bigint-type`: `u64n` və ya `i64n` BigInt kodlaşdırma/açmasına uyğunlaşdırılmalı tip təxəllüsləri; təkrar daxil edilə və ya vergüllə ayrıla bilər.

## Skanlama qaydaları

Marşrutlar `api_dir` altındakı açıq alt modullardır; modul daxilindəki hər bir açıq `async fn` bir interfeysdir, parametrlərin ardıcıllığı xətt formatının ardıcıllığına uyğun gəlir. Marşrut altında iç-içə yerləşən açıq modullar da həmin marşrut qrupuna daxil edilir.

Çərçivə parametrləri ön tərəf imzasına daxil edilmir:

- `&Ctx`.
- `SetCookie` və `SetHeader`; bunlardan hər hansı biri mövcud olduqda interfeys cavab başlığının yazılması kimi işarələnir.
- `Ext<T>`; sorğu kontekstindən çıxarılaraq `Ext(Rc<T>)` şəklində ötürülür.
- `StreamTx<T>`; interfeysi server tərəfli axın çağırışı kimi işarələyir, element tipi `T`-dir.

Qalan bütün parametrlər biznes giriş parametrləridir. Funksiya `hio_api_core::Result<T>` və ya `hio_api_core::Result<T, E>` qaytarır; axın funksiyası isə `hio_api_core::Result<()>` və ya `hio_api_core::Result<(), E>` qaytarır. Xətt səviyyəsindəki `Result<T, E>` giriş parametrləri və ya axın elementləri üçün iki tip parametri mütləq yazılmalı və `core::result::Result` şəklində render edilməlidir.

Yaradılan məhsulların yolları ASCII formatında olmalıdır. Yollar ASCII böyük/kiçik hərflərə görə qatllandıqdan sonra daxili fayllarla və bir-biri ilə təkrarlanma baxımından yoxlanır; ASCII olmayan yollar və ya ziddiyyətlər heç bir fayl yazılmamışdan əvvəl prosesi dayandırır.

## Sabit funksiya nömrələri

Yaratmadan əvvəl əvvəlki `Func` enumu oxunur. Mövcud variantların nömrələri saxlanılır, silinmiş variantlar `// Variant = Id,` şərh qeydi ilə qorunur, yeni variantlar isə tarixdəki ən böyük nömrədən sonra ardıcıllıqla nömrələnir. Nömrələr başqa funksiyalara təkrar verilmir; qradual yeniləmə zamanı köhnə müştərilər yenə də uyğun qalır. Nömrələr yalnız çıxış qovluğundakı `func.rs` faylından alınır: bu fayl yoxdursa, digər yaradılmış fayllar mövcud olsa belə, oxunaqsız və ya təhlil edilə bilməz halda, yaradma birbaşa uğursuz olur və nömrələmə yenidən aparılmır; tam yenidən nömrələmə yalnız bütün çıxış qovluğunun silinməsi ilə həyata keçirilir.

## Giriş parametrlərinin bükülməsi

Bütün biznes giriş parametrləri vahid yerdə açılır:

- Biznes giriş parametrləri yoxdursa: sorğu yükü boşdur.
- Tək biznes giriş parametri strukturdursa: həmin struktur birbaşa açılır.
- Tək biznes giriş parametri skalyar, konteyner, demət və ya enumdursa, yaxud birdən çox giriş parametri varsa: gizli `#[derive(icode::Decode)] struct __<Route><Fn>Args` yaradılır.
- `&str` borclanma halını saxlayır, buna görə bükülmüş struktura ömür də əlavə olunur; `&[u8]` isə `Vec<u8>` şəklində saxlanılır və çağırış zamanı yenidən borclanır.
- Axırda ardıcıl gələn `Option<T>` elementlərinə avtomatik olaraq `#[icode(default)]` əlavə edilir; köhnə müştərilər bunları istisna edə bilər.

Hər bir marşrut üçün əlavə olaraq `RpcHandler`-i həyata keçirən `Service` və `Router::put` tərəfindən istifadə olunan `service()` konstruktoru da yaradılır.

## Tiplərin çatıqlığı

Skaner giriş parametrləri, qaytarılan dəyərlər, axın elementləri və biznes səhvləri boyunca `mod`, `use` və `pub use` ifadələrini izləyir, iş sahəsindəki yol asılılıqlarını əhatə edir və yalnız həqiqətən çatıla bilən tipləri yaradır.

- Ümumi strukturlar və enumlar konkret arqumentlərə uyğun olaraq monostatlama olunur.
- `type` təxəllüsləri avtomatik olaraq açılır; `--bigint-type` ilə göstərilən təxəllüslər üçün fayl yaradılmır və birbaşa BigInt kodlaşdırma/açma mexanizmindən istifadə olunur.
- Sahələrdəki `#[icode(skip)]`, `#[icode(default)]` və `#[icode(default = ...)]` literal qeydləri schema-ya da köçürülür; təkbaşına `#[icode(default)]` yalnız statik olaraq təkrar yaradıla bilən `Default::default()` ifadəsinə əsasən çıxarılır.
- Həm konteyner səviyyəsindəki, həm də sahə səviyyəsindəki `#[icode(...)]` qeydləri ciddi şəkildə təhlil edilir; naməlum atributlar və `default = ...` halları mütləq xəta yaradır.
- Əl ilə yazılmış `Default`, enumda `#[default]`-in çatışmaması və ya bir neçə `#[default]`-in olması, `Result` sahəsi, default dəyərin literal olmaması, default sahədən sonra işarələnməmiş default sahənin olması, yaxud çatıla bilən tiplərdən birinin `Encode` və ya `Decode` derivasiyasına sahib olmaması hallarında yaradma uğursuz olur və mənbə faylı ilə sətir nömrəsi göstərilir.

## Ön tərəf məhsulları

Ön tərəf məhsulları `icode.js`-ə uyğunlaşdırılır:

- Təkrarlanan mürəkkəb ifadələr `_e.js` və `_d.js` fayllarına çıxarılır və `/*#__PURE__*/` ilə işarələnir; eyni ad fəzasında xətt formatı eyni olan tiplər birbaşa ilk kodlaşdırıcı/açıcından yenidən idxal edilir.
- Hər bir adlandırılmış tip üçün `<Name>E.js` və `<Name>D.js` yaradılır.
- Struktur sahələrinin indeksləri `export const Name = { field: 0 }` şəklində idxal edilir; enum variantlarının nömrələri də eyni şəkildə idxal edilir.
- Hər bir marşrut üçün `<route>.js` yaradılır; bu fayl `--runtime` yolundan `req` və `stream`-i idxal edir, funksiya nömrəsini, giriş parametrlərinin kodlaşdırıcısını, nəticənin açma modulunu və səhvlərin açma modulunu bağlayır.
- `ty.d.ts` strukturların adlandırılmış demətlərini, yalnız oxunan indeks sabitlərini, enum birləşmələrini və yüklü variantları bəyan edir.
- `///` şərh qeydləri JS və `.d.ts` fayllarına ötürülərək JSDoc-ə çevrilir.

## Məhdudiyyətlər

- `HashMap` və `HashSet`-in icode kodlaşdırma/dekodlaşdırması yoxdur, əvəzində `BTreeMap` və `BTreeSet` istifadə edin.
- Rekursiv tiplər rədd edilir, çünki yaradılan JS kodlaşdırma/dekodlaşdırması dövrəli strukturları ifadə edə bilmir.
- `&[u8]` giriş parametrləri qablaşdırıcı strukturlarda `Vec<u8>` kimi dekodlaşdırılır, çağırma zamanı isə borc tələb olunur, çünki icode-də borclu bayt dilimi dekoderi yoxdur.
- `Cow` yalnız `str`-ə dəstək verir; açıq lifetime-lərdən yalnız `'_` icazə olunur, `'static` və adlanmış lifetime-lər rədd edilir; dəyişən borclu giriş parametrləri dəstəklənmir.
- `cfg` və `cfg_attr` API elementlərini, struktur sahələrini və enum variantlarını tənzimləyə bilməz; generator komanda sətirində hədəf feature-ni qiymətləndirə bilmədiyi üçün mənbə kodu yerini göstərərək xəta verir.
