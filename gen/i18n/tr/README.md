[![lisans](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![İngilizce](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Basitleştirilmiş Çince](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API yığını için sıfır makrolu tarama ve kod oluşturma aracı.

Standart bir dizinden Rust kaynak kodunu okur, herkese açık asenkron fonksiyonlardan erişilebilen tüm kablosuz format türlerini çözer ve Rust icode ile bayt düzeyinde uyumlu, kararlı bir Rust dağıtıcısı ile tarayıcı kodlama/çözme modülleri oluşturur.

## Kurulum

```sh
cargo install --path gen
```

## Kullanım

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametreler:

- `<api_dir>`: `mod.rs` veya `lib.rs` içeren dizin; bu dizin altındaki her herkese açık alt modül bir rota grubuna eşlenir.
- `--rs`: `func.rs`, `mod.rs` ve rota başına dağıtıcı dosyalarının çıktı dizini.
- `--js`: Kodlama/çözme modüllerinin, sabitlerin ve `.d.ts` bildirimlerinin çıktı dizini.
- `--runtime`: Ön uç çalışma zamanı için içe aktarma yolu, varsayılan `./_.js`.
- `--icode-pkg`: Ön uç icode çalışma zamanı için paket adı veya kaynak yolu, varsayılan `@i18n.site/icode`.
- `--bigint-type`: `u64n` veya `i64n` BigInt kodlama/çözme ile eşlenecek tür takma adları; birden çok kez veya virgülle ayrılarak belirtilebilir.

## Tarama Kuralları

Rotalar, `api_dir` altındaki herkese açık alt modüllerdir; bir modül içindeki her herkese açık `async fn` bir arayüzdür ve parametre sırası kablosuz format sırasını belirler. Bir rota altındaki iç içe geçmiş herkese açık modüller aynı rota grubunda kalır.

Çerçeve parametreleri ön uç imzalarından hariç tutulur:

- `&Ctx`.
- `SetCookie` ve `SetHeader`—eğer bunlardan biri bulunursa, arayüz yanıt başlıklarını yazan olarak işaretlenir.
- `Ext<T>`—istem bağlamından çıkarılır ve `Ext(Rc<T>)` olarak aktarılır.
- `StreamTx<T>`—arayüzü sunucu tarafı akışlı bir çağrı olarak işaretler; giriş türü `T`'dir.

Diğer tüm parametreler iş mantığı girdi parametreleridir. Fonksiyon `hio_api_core::Result<T>` veya `hio_api_core::Result<T, E>` döndürür; akışlı fonksiyonlar `hio_api_core::Result<()>` veya `hio_api_core::Result<(), E>` döndürür. Kablosuz düzeydeki `Result<T, E>` girdi parametreleri veya akış elemanları her iki tür parametreyi de açıkça belirtmelidir ve `core::result::Result` olarak işlenir.

Oluşturulan yapay ürünlerin yolları ASCII olmalıdır. ASCII büyük/küçük harf dönüştürmesinden sonra yollar, yerleşik dosyalarla ve birbirleriyle çakışma açısından kontrol edilir; ASCII olmayan yollar veya çakışmalar, herhangi bir dosya yazılmadan önce işlemi durdurur.

## Kararlı fonksiyon numaralandırması

Oluşturma öncesinde önceki `Func` enum'ı okunur. Mevcut varyantlar numaralarını korur; silinen varyantlar `// Variant = Id,` yorumları olarak tutulur; yeni varyantlar en yüksek geçmiş numaranın devamından başlar. Numaralar asla başka fonksiyonlara yeniden atanmaz, bu nedenle eski istemciler canary yükseltmeleri sırasında uyumluluğunu korur. Numaralar yalnızca çıktı dizinindeki `func.rs` dosyasından alınır: bu dosya eksikse ancak diğer oluşturulan dosyalar hâlâ mevcutsa, okunamıyorsa veya ayrıştırılamıyorsa, yeniden numaralandırma yerine oluşturma işlemi tamamen başarısız olur; tüm çıktı dizinini silmek, yeniden numaralandırmanın açık yöntemidir.

## Girdi parametrelerini sarma

İş girdi parametreleri tek bir noktada tek tip olarak çözümlenir:

- İş girdi parametresi yoksa: istek yükü boştur.
- Tek iş girdisi bir struct ise: struct doğrudan çözümlenir.
- Tek iş girdisi bir skaler, konteyner, tuple veya enum ise ya da birden fazla girdi varsa: gizli bir `#[derive(icode::Decode)] struct __<Route><Fn>Args` oluşturulur.
- `&str` referansları korunur, bu nedenle sarma struct bir yaşam süresi taşır; `&[u8]` ise `Vec<u8>` olarak saklanır ve çağırma zamanında yeniden referanslanır.
- Sonda gelen ardışık `Option<T>` alanları otomatik olarak `#[icode(default)]` alır, böylece eski istemciler bunları atlayabilir.

Her rota ayrıca `RpcHandler` arayüzünü uygulayan bir `Service` ve `Router::put` ile kullanılmak üzere bir `service()` oluşturucusu üretir.

## Tür erişilebilirliği

Tarayıcı, girdi parametreleri, dönüş değerleri, akış girdileri ve iş hataları boyunca `mod`, `use` ve `pub use` ifadelerini izleyerek çalışma alanı içindeki yol bağımlılıklarını kapsar ve yalnızca gerçekten erişilebilir türleri oluşturur.

- Genel struct'lar ve enum'lar, somut tür argümanlarına göre monomorfize edilir.
- `type` takma adları otomatik olarak genişletilir; `--bigint-type` aracılığıyla belirtilen takma adlar dosya oluşturmaz ve doğrudan BigInt kodlayıcısını kullanır.
- Alan düzeyindeki `#[icode(skip)]`, `#[icode(default)]` ve doğrudan `#[icode(default = ...)]` öznitelikleri şemaya senkronize edilir; yalnızca statik olarak yeniden üretilebilen bir `Default::default()`'dan gelen çıplak `#[icode(default)]` türetilir.
- Hem konteyner düzeyindeki hem de alan düzeyindeki `#[icode(...)]` öznitelikleri kesin olarak ayrıştırılır; bilinmeyen öznitelikler ve `default = ...` her zaman hata üretir.
- `Default` uygulaması elle yazıldığında, bir enum'da `#[default]` eksik olduğunda veya birden fazla olduğunda, bir `Result` alanı mevcut olduğunda, varsayılan değer bir literal olmadığında, açık bir varsayılanı olmayan bir alanın bir varsayılan alandan sonra geldiğinde veya erişilebilir bir türün `Encode`/`Decode` türevlerine sahip olmadığında, kaynak dosya ve satır numarasıyla birlikte oluşturma başarısız olur.

## Ön uç eserleri

Ön uç eserleri `icode.js`'i yansıtır:

- Tekrarlanan bileşik ifadeler `_e.js` ve `_d.js` dosyalarına çıkarılır ve `/*#__PURE__*/` ile işaretlenir; aynı ad alanında kabuk formatları aynı olan türler, ilk kodlayıcıyı doğrudan yeniden dışa aktarır.
- Her adlandırılmış tür, `<Name>E.js` ve `<Name>D.js` dosyalarını oluşturur.
- Struct alan dizinleri `export const Name = { field: 0 }` biçiminde dışa aktarılır; enum varyant numaraları da benzer şekilde dışa aktarılır.
- Her rota, `--runtime` modülünden `req` ve `stream`'i içe aktararak `<route>.js` dosyası oluşturur ve fonksiyon numarasını, girdi kodlayıcısını, sonuç kod çözücüsünü ve hata kod çözücüsünü bağlar.
- `ty.d.ts`, struct adlandırılmış demetlerini, salt okunur indeks sabitlerini, enum birleşimlerini ve yük taşıyan varyantları bildirir.
- `///` belge yorumları JS ve `.d.ts` dosyalarına aktarılır ve JSDoc'a dönüştürülür.

## Sınırlamalar

- `HashMap` ve `HashSet` için icode kodlayıcısı yoktur; bunun yerine `BTreeMap` ve `BTreeSet` kullanın.
- Oluşturulan JS kodlayıcısının döngüleri ifade edememesi nedeniyle özyinelemeli türler reddedilir.
- icode'in ödünç alınan bayt dilimleri için kod çözücüsü olmadığından, `&[u8]` girdileri sarmalayıcı struct içinde `Vec<u8>` olarak kod çözülür ve çağırma anında yeniden ödünç alınır.
- `Cow` yalnızca `str`'i destekler; açık yaşam süreleri yalnızca `'_`'e izin verir, `'static` ve adlandırılmış yaşam süreleri ise reddedilir; değiştirilebilir ödünç alma girdileri desteklenmez.
- `cfg` ve `cfg_attr`, API öğelerini, struct alanlarını veya enum varyantlarını kontrol etmek için kullanılamaz; oluşturucu komut satırındaki hedef özelliği değerlendiremez ve kaynak kod konumunu içeren bir hata bildirir.
