[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![İngilizce](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Basitleştirilmiş Çince](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API teknoloji yığınının sıfır makro tarama ve kod üretim aracı.

Sözleşmeli dizindeki Rust kaynak kodunu okur, herkese açık asenkron işlevlerden erişilebilen tüm hat biçimi türlerini ayrıştırır; kararlı bir Rust dağıtıcı ile Rust icode ile bayt düzeyinde uyumlu bir tarayıcı kodlama/çözme modülü üretir.

## Yükleme

```sh
cargo install --path gen
```

## Kullanım

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametreler:

- `<api_dir>`: `mod.rs` veya `lib.rs` içeren dizin; altındaki her herkese açık alt modül bir yönlendirme grubuna karşılık gelir.
- `--rs`: Üretilen `func.rs`, `mod.rs` ve her yönlendirme dağıtıcı dizini.
- `--js`: Üretilen kodlama/çözme modülü, sabitler ve `.d.ts` bildirim dizini.
- `--runtime`: Ön uç çalışma zamanı içe aktarma yolu, varsayılan `./_.js`.
- `--icode-pkg`: Ön uç icode çalışma zamanı paket adı veya kaynak yolu, varsayılan `@i18n.site/icode`.
- `--bigint-type`: `u64n` veya `i64n` BigInt kodlama/çözmesine eşlenecek tür takma adları; tekrar tekrar belirtilebilir veya virgülle ayrılabilir.

## Tarama kuralları

Yönlendirmeler, `api_dir` altındaki herkese açık alt modüllerdir; modül içindeki her herkese açık `async fn` bir arayüzdür ve parametre sırası hat biçimi sırasını belirler. Yönlendirme altında iç içe geçen herkese açık modüller de aynı yönlendirme grubuna dahil edilir.

Çerçeve parametreleri ön uç imzasına girmez:

- `&Ctx`.
- `SetCookie` ve `SetHeader`; bunlardan herhangi biri görünürse arayüz, yanıt başlığı yazan olarak işaretlenir.
- `Ext<T>`, istek bağlamından çıkarıldıktan sonra `Ext(Rc<T>)` olarak aktarılır.
- `StreamTx<T>`, arayüzü sunucu tarafı akışlı çağrı olarak işaretler; öğe türü `T`'dir.

Geri kalan parametrelerin tümü iş girdi parametreleridir. İşlev `hio_api_core::Result<T>` veya `hio_api_core::Result<T, E>` döndürür; akışlı işlevler `hio_api_core::Result<()>` veya `hio_api_core::Result<(), E>` döndürür. Hat düzeyindeki `Result<T, E>` girdi parametreleri veya akış öğeleri için her iki tür parametresi de açıkça belirtilmelidir ve `core::result::Result` olarak işlenir.

Üretilen çıktıların yolu ASCII olmalıdır. Yollar ASCII büyük/küçük harf eşitlemesiyle katlandıktan sonra yerleşik dosyalarla ve birbirleriyle çakışma kontrolünden geçirilir; ASCII olmayan yollar veya çakışmalar, herhangi bir dosya yazılmadan önce işlemi durdurur.

## Kararlı işlev numaralandırması

Üretimden önce bir önceki `Func` enum'ı okunur. Mevcut varyantlar numaralarını korur; silinen varyantlar `// Variant = Id,` yorumuyla saklanır ve yeni varyantlar tarihsel en büyük numaradan sonra sırayla atanır. Numaralar başka işlevlere atanmaz; kademeli yükseltme sırasında eski istemcilerle uyumluluk korunur. Numaralandırma yalnızca çıktı dizinindeki `func.rs` dosyasından gelir: bu dosya eksik olup diğer üretilmiş dosyalar hâlâ mevcutse, okunamıyorsa veya ayrıştırılamıyorsa üretim doğrudan başarısız olur, yeniden numaralandırma yapılmaz. Tüm çıktı dizinini silmek, açık bir yeniden numaralandırmadır.

## Girdi parametresi sarmalama

İş girdi parametreleri tek bir yerde topluca çözülür:

- İş girdi parametresi yoksa: istek gövdesi boştur.
- Tek iş girdi parametresi bir yapıysa: bu yapı doğrudan çözülür.
- Tek iş girdi parametresi bir skaler, kapsayıcı, demet veya enum ise ya da birden fazla girdi parametresi varsa: gizli bir `#[derive(icode::Decode)] struct __<Route><Fn>Args` üretilir.
- `&str` ödünç korunduğu için sarmalayan yapı bir yaşam süresi taşır; `&[u8]` ise `Vec<u8>` olarak saklanır, çağrı sırasında yeniden ödünç alınır.
- Sondaki ardışık `Option<T>`'lere otomatik olarak `#[icode(default)]` eklenir; eski istemciler bunları atlayabilir.

Her yönlendirme ayrıca `RpcHandler`'i uygulayan bir `Service` ve `Router::put` ile kullanılmak üzere `service()` oluşturucusu üretir.

## Tür erişilebilirliği

Taramacı, girdi parametreleri, dönüş değerleri, akış öğeleri ve iş hataları boyunca `mod`, `use` ve `pub use` ifadelerini izler; bağlı olduğu çalışma alanının yol bağımlılıklarını kapsar ve yalnızca gerçekten erişilebilir türleri üretir.

- Genel yapılar ve enum'lar, somut argümanlara göre tekilleştirilir.
- `type` takma adları otomatik olarak açılır; `--bigint-type` ile belirtilen takma adlar için dosya üretilmez, doğrudan BigInt kodlama/çözme kullanılır.
- Alan üzerindeki `#[icode(skip)]`, `#[icode(default)]` ve sözdizimi `#[icode(default = ...)]` şemaya aktarılır; tek başına `#[icode(default)]` yalnızca statik olarak yeniden üretilebilen `Default::default()` değerinden türetilir.
- Hem kapsayıcı hem de alan düzeyindeki `#[icode(...)]` ifadeleri katı bir şekilde ayrıştırılır; bilinmeyen öznitelikler ve `default = ...` her zaman hata verir.
- El yazması `Default`, enum'da eksik veya birden fazla `#[default]`, `Result` alanları, değeri bir sözdizimi olmayan varsayılanlar, varsayılan alanlardan sonra varsayılanı belirtilmemiş alanlar, veya erişilebilir türlerde `Encode`/`Decode` türetmesinin eksik olması durumunda üretim başarısız olur ve kaynak dosya ile satır numarası verilir.

## Ön uç çıktıları

Ön uç çıktıları `icode.js` ile uyumludur:

- Tekrar eden bileşik ifadeler `_e.js` ve `_d.js` dosyalarına çıkarılır, `/*#__PURE__*/` ile işaretlenir; aynı ad alanında hat biçimi aynı olan türler, ilk kodlama/çözme modülünü doğrudan yeniden dışa aktarır.
- Her adlandırılmış tür için `<Name>E.js` ve `<Name>D.js` üretilir.
- Yapı alan indisleri `export const Name = { field: 0 }` olarak dışa aktarılır; enum varyant numaraları da benzer şekilde dışa aktarılır.
- Her yönlendirme için `<route>.js` üretilir; `--runtime` yolundan `req` ve `stream` içe aktarılır, işlev numarası, girdi parametresi kodlayıcı, sonuç çözücü ve hata çözücü bağlanır.
- `ty.d.ts`, yapıların adlandırılmış demetlerini, salt okunur indeks sabitlerini, enum birleşimlerini ve yük taşıyan varyantları bildirir.
- `///` yorumları JS ve `.d.ts` dosyalarına aktarılır ve JSDoc'a dönüştürülür.

## Kısıtlamalar

- `HashMap` ve `HashSet` için icode codec'i yoktur, bunun yerine `BTreeMap` ve `BTreeSet` kullanın.
- Yinelemeli türler, üretilen JS codec'lerinin döngüleri ifade edemeyeceği için reddedilir.
- `&[u8]` girdi parametreleri sarmalayıcı yapıda `Vec<u8>` olarak çözülür; çağrı sırasında ödünç alınır, çünkü icode'da ödünç alınmış bayt dilimi için codec bulunmaz.
- `Cow` yalnızca `str`'i destekler; açık yaşam süresi yalnızca `'_` için geçerlidir, `'static` ve adlandırılmış yaşam süreleri reddedilir; değiştirilebilir ödünç girdi parametreleri desteklenmez.
- `cfg` ve `cfg_attr` ile API öğeleri, yapı alanları ve enum varyantları koşullu derlemeye tabi tutulamaz; üreteç hedef feature'ları komut satırında değerlendiremediğinden, kaynak konumuyla birlikte hata verir.
