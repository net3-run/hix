[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API yığını üçün sıfır-makro skanlama və kod generasiyası alətidir.

Adi bir direktoriyadan Rust mənbə kodunu oxuyur, ictimai async funksiyalardan ulaşılabilən bütün kabel formatı tiplerini həll edir və Rust icode ilə bayt səviyyəsində uyğun sabit Rust dispetçeri və brauzer üçün kodlaşdırma/skodlaşdırma modullarını çıxarır.

## Quraşdırma

```sh
cargo install --path gen
```

## İstifadə

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametrlər:

- `<api_dir>`: `mod.rs` və ya `lib.rs` ehtiva edən direktoriya; onun altındakı hər ictimai alt modul bir marşrut qrupuna uyğun gəlir.
- `--rs`: `func.rs`, `mod.rs` və marşrut üzrə dispetçer faylları üçün çıxış direktorisi.
- `--js`: Kodlaşdırma/skodlaşdırma modulları, sabitlər və `.d.ts` deklaráiyaları üçün çıxış direktorisi.
- `--runtime`: Ön tərəf runtime üçün idxal yolu, standart `./_.js`.
- `--icode-pkg`: Ön tərəf icode runtime üçün paket adı və ya mənbə yolu, standart `@i18n.site/icode`.
- `--bigint-type`: `u64n` və ya `i64n` BigInt kodlaşdırma/skodlaşdırmasına uyğunlaşdırılacaq tip aliasları; təkrar-təkrar və ya vergüllə ayrılmış şəkildə verilə bilər.

## Skanlama Qaydaları

Marşrutlar `api_dir` altındakı ictimai alt modullardır; moduldakı hər ictimai `async fn` bir interfeysdir və parametr sırası kabel formatı sırasını müəyyənləşdirir. Marşrut altındakı qatlaşdırılmış ictimai modullar həmin marşrut qrupunda qalır.

Çərçivə parametrləri ön tərəf imzalarından istisna edilir:

- `&Ctx`.
- `SetCookie` və `SetHeader` — bunlardan hər hansı biri mövcud olarsa, interfeys cavab başlıqlarını yazan kimi işarələnir.
- `Ext<T>` — sorğu kontekstindən çıxarılır və `Ext(Rc<T>)` kimi ötürülür.
- `StreamTx<T>` — interfeysi server tərəfli axın çağırışı kimi işarəlir; giriş tipi `T`-dir.

Digər bütün parametrlər biznes giriş parametrləridir. Funksiya `hio_api_core::Result<T>` və ya `hio_api_core::Result<T, E>` qaytarır; axın funksiyaları `hio_api_core::Result<()>` və ya `hio_api_core::Result<(), E>` qaytarır. Kabel səviyyəsindəki `Result<T, E>` giriş parametrləri və ya axın elementləri hər iki tip parametrini açıq şəkildə göstərməlidir və `core::result::Result` kimi təmsil olunur.

Yaradılan artefaktların yolları ASCII formatında olmalıdır. ASCII hal dəyişdirməsindən sonra yollar daxili fayllarla və bir-biri ilə müqayisə edilərək təkrarların olub-olmadığı yoxlanılır; ASCII olmayan yollar və ya ziddiyyətlər heç bir fayl yazılmamışdan əvvəl prosesi dayandırır.

## Sabit funksiya nömrələndirməsi

Yaradılma prosesindən əvvəl əvvəlki `Func` enum-u oxunur. Mövcud variantlar öz nömrələrini saxlayır; silinmiş variantlar `// Variant = Id,` şərh qeydləri kimi saxlanılır; yeni variantlar isə ən yüksək tarixi nömrədən sonra davam edir. Nömrələr heç vaxt digər funksiyalara təkrar təyin edilmir, buna görə də köhnə müştərilər canary yeniləmələri zamanı uyğunluğunu qoruyur. Nömrələr yalnız çıxış kataloqundakı `func.rs` faylından götürülür: bu fayl digər yaradılmış fayllar mövcud olarkən, oxunmaz və ya parslanmaz vəziyyətdədirsə, nömrələmə yenidən aparılmır, yaradılma prosesi dərhal uğursuz olur; nömrələməni yenidən aparmağın açıq yolu bütün çıxış kataloqunu silməkdir.

## Giriş parametrlərinin bükülməsi

İş giriş parametrləri vahid nöqtədə bərabər şəkildə dekod edilir:

- İş giriş parametrləri yoxdursa, sorğu yükü boşdur.
- Yeganə iş girişi bir struktdursa, struktur birbaşa dekod edilir.
- Yeganə iş girişi skalyar, konteyner, tuple və ya enum-dursa, yaxud bir neçə giriş varsa, gizli `#[derive(icode::Decode)] struct __<Route><Fn>Args` yaradılır.
- `&str` borclanmaları qorunur, buna görə də bükülmə strukturu ömrü daşıyır; `&[u8]` isə `Vec<u8>` kimi saxlanılır və çağırma zamanı yenidən borclanır.
- Sonuncu ardıcıl `Option<T>` sahələri avtomatik olaraq `#[icode(default)]` alır, beləliklə köhnə müştərilər onları istisna edə bilər.

Hər bir marşrut həmçinin `RpcHandler`-i həyata keçirən bir `Service` və `Router::put` ilə istifadə üçün `service()` konstruktoru yaradır.

## Tip əlçatanlığı

Skanner `mod`, `use` və `pub use` ifadələrini giriş parametrləri, qaytarılan dəyərlər, axın girişləri və iş xətləri boyunca izləyərək iş sahəsindəki yol asılılıqlarını əhatə edir və yalnız həqiqətən əlçatan tipləri yaradır.

- Ümumi strukturlar və enum-lar konkret tip arqumentlərinə əsasən monomorfizə edilir.
- `type` taksonomiyaları avtomatik genişləndirilir; `--bigint-type` vasitəsilə təyin edilmiş taksonomiyalar fayl yaratmır və birbaşa BigInt kodlayıcısından istifadə edir.
- Sahə səviyyəsindəki `#[icode(skip)]`, `#[icode(default)]` və literal `#[icode(default = ...)]` şemaya sinxronlaşdırılır; sadə `#[icode(default)]` yalnız statik olaraq təkrarlanabilən `Default::default()`-dan törənilir.
- Həm konteyner səviyyəsindəki, həm də sahə səviyyəsindəki `#[icode(...)]` ciddi şəkildə yoxlanılır; naməlum atributlar və `default = ...` həmişə xəta yaradır.
- `Default` tətbiqi əl ilə yazıldıqda, enum-da `#[default]` çatmadıqda və ya bir neçə dənə olduqda, `Result` sahəsi mövcud olduqda, default dəyər literal olmadıqda, açıq default-u olmayan sahə default sahəsindən sonra gəldikdə və ya əlçatan tipdə `Encode`/`Decode` derivativləri çatmadıqda, mənbə faylı və sətir nömrəsi ilə birlikdə generasiya uğursuz olur.

## Frontend artefaktları

Frontend artefaktları `icode.js`-i əks etdirir:

- Təkrarlanan mürəkkəb ifadələr `_e.js` və `_d.js` fayllarına çıxarılır və `/*#__PURE__*/` ilə işarələnir; eyni namespace daxilində eyni wire formatına malik tiplər ilk codec-i birbaşa yenidən ixrac edir.
- Hər bir adlandırılmış tip `<Name>E.js` və `<Name>D.js` yaradır.
- Struct sahələrinin indeksləri `export const Name = { field: 0 }` şəklində ixrac olunur; enum variantlarının nömrələri də eyni şəkildə ixrac edilir.
- Hər bir route `<route>.js` yaradır, `--runtime` modulundan `req` və `stream`-i idxal edir, həmçinin funksiya nömrəsini, giriş kodlayıcısını, nəticə dekodlayıcısını və xəta dekodlayıcısını bağlayır.
- `ty.d.ts` struct adlı demətləri, yalnız oxunan indeks sabitlərini, enum birliklərini və payload daşıyan variantları elan edir.
- `///` sənəd şərhələri JS və `.d.ts` fayllarına ötürülərək JSDoc formatına çevrilir.

## Məhdudiyyətlər

- `HashMap` və `HashSet` üçün icode codec-i yoxdur; bunun əvəzinə `BTreeMap` və `BTreeSet` istifadə edin.
- Yaranan JS codec-i dövrələri ifadə edə bilmədiyinə görə rekursiv tiplər rədd edilir.
- `&[u8]` girişləri wrapper struct daxilində `Vec<u8>` kimi dekodlanır və çağırma zamanı yenidən borrow edilir, çünki icode borrow edilmiş byte slice-ləri üçün dekodlayıcıya malik deyil.
- `Cow` yalnız `str`-i dəstəkləyir; açıq lifetime-lar yalnız `'_`-ə icazə verir, `'static` və adlandırılmış lifetime-lar isə rədd edilir; dəyişdirilə bilən borrow girişləri dəstəklənmir.
- `cfg` və `cfg_attr` API elementlərini, struct sahələrini və ya enum variantlarını şərtləndirmək üçün istifadə edilə bilməz; generator komanda xəttində hədəf xüsusiyyəti qiymətləndirə bilmədiyinə görə mənbə kodunun yerini göstərən xəta bildirəcək.
