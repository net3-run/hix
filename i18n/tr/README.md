# hio_api

hio iş parçacığı-bağlımı eşzamanlı çalışma zamanı ve [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) sütunsal ikili kodlayıcı üzerine kurulu; HTTP (HTTP/1.1, HTTP/2, HTTP/3), dinamik sertifika önbellekleme ve akış toplu-işleme sunan birleşik bir çerçeve.

Tüm RPC istekleri eşgüdümlü olarak PUT kullanır; girdiler, çıktılar ve işletme hatalarının tümü icode ile kodlanır. Tek bir istek, çoklu eşzamanlı çağrıları ve sunucu taraflı akışlı gönderimi destekler; artımlı bir sayım ve tarayıcı taraflı çağrı modülü, saf sözleşme tabanlı, sıfır makro tarama yoluyla otomatik oluşturulur.

## Tasarım Hedefleri

- Birleşik çok protokollü sunucu: HTTP/1.1 varsayılan olarak sunulur; TLS, HTTP/2 (tamamen kendi içi QUIC) ve HTTP/3, özellikler aracılığıyla ihtiyaca göre etkinleştirilir ve tutarlı bir yönlendirme ile akışlı yanıt soyutlaması sunar.
- İş parçacığı-bağlımı kilitserbest mimari: hio'nun çekirdek-başına ayrıcalıklı olay-döngüsü modelini devralır; sıcak yollar arası çekirdek kilitleri, atomik işlemler veya dinamik dağıtım kutulamaları içermez, ayrıca ara katman zinciri derleme zamanında tekbiçimleştirilir.
- Gruplu toplu-işleme ve çoklu akış: Yönlere bağımsız ara katman bağlamayı destekler. Aynı yöne eşzamanlı çağrılar tek bir PUT içine paketlenir; sunucu bunları eşzamanlı olarak çalıştırır ve tamamlanma sırasına göre açık çerçeve sınırlı akış ile yazarken, tek bir çağrı için kesintisiz sunucu taraflı gönderimleri de destekler.
- Yazı-baş bariyer mekanizması: kod üretici, derleme zamanında arayüz imzalarını SetCookie veya SetHeader açısından tarar ve RpcHandler::writes_head üretir. Sunucu, yanıt başlıklarını tüm yazı-baş çağrıları tamamlanana kadar erteleyerek ardından başlıkları birleştirir ve akışlı çıktıya devam eder.
- Tek çekirdek kilitserbest dinamik sertifika önbelleği: SNI'ye göre ihtiyaca göre yükler ve eşzamanlı istekleri birleştirir; joker paylaşımı ve süresi dolma geri çağrılarını destekler. Aynı önbellek örneği, ALPN'ye dayalı olarak sırasıyla TCP ve QUIC sunucu yapılandırmalarını üretir.
- Saf sözleşme tabanlı, sıfır makro kod üretimi: Rust sözdizimi çözümlemesini kullanarak sözleşme dizinini ve herkese açık eşzamanlı fonksiyonları tarar, artımlı olarak yeniden kullanılmayan kimliklere sahip bir fonksiyon sayımı ve dağıtıcısını sürdürür; [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) ile uyumlu tam tip bildirimleri ve ihtiyaca göre ağaç-çıkarılabilir JS modülleri üretir.
- Sorunsuz otomatik toplu işleme ve CAPTCHA yeniden denemesi: Tarayıcı çalışma zamanı, mikro görevleri rota bazında otomatik olarak toplu hâle getirir; sunucu tarafı akış çağrıları bağımsız olarak gönderilir ve iptal edilmeyi destekler. Bir CAPTCHA durum kodu tetiklendiğinde açılır pencereler birleştirilmez—her çağrı, istek üst bilgileriyle döndürülen kimlik bilgileri kullanılarak ayrı ayrı yeniden denenir.
- Kesintisiz yeniden başlatma ve kontrollü kapatma: Bekleyen işlemlerin tamamlanması için bir ShutdownFlag sinyali entegre eder ve Linux'ta systemd ile eş güdümlü olarak, TCP taşınmasını ve DCID kodlamasına dayalı çekirdek düzeyinde QUIC yönlendirmesini kapsayan, sıfır paket kayıplı bir sıcak yeniden başlatma akışı sağlar.

## Modül Düzeni

Bu çalışma alanı yalnızca üst düzey RPC paketini içerir:

- core (hio_api_core): icode tabanlı akışlı toplu işleme çekirdeği; açık yanıt çerçevelemesini, State durum kodlarını, Ctx istek bağlamını ve özellik erişimini, toplu iş başına çıkarıcı önbelleğe almayı, RpcHandler::writes_head yazma başı bariyerini ve StreamTx öğesini tanımlar.
- cookie (hio_api_cookie): Cihaz Cookie ara katmanı ve DeviceId çıkarıcısı; tek bir i Cookie, sabit uzunluklu bir tanımlayıcı ve veriliş tarihi taşır.
- captcha (hio_api_captcha): Captcha yeniden deneme kimlik bilgisi çıkarıcısı; c üst bilgisindeki dolgusuz base64url biçimindeki veriyi çözer.
- gen (hio_api_gen / hio-api-gen): clap_args aracılığıyla bağımsız değişkenleri ayrıştıran ve artımlı derleme açısından kararlı bir Func enum, sunucu tarafı bir dağıtıcı, ön uç codec modülleri ve tür bildirimleri üreten bir Rust sözdizimi tarama ve kod üretme CLI aracı.
- js: Tarayıcı tarafı çalışma zamanı olan _.js; mikro görev tabanlı, otomatik birleştirme yapan bir toplu iş kuyruğu, akış çerçevesi ayrıştırma, bağımsız captcha yeniden denemesi ve durum kodu kancaları sağlar.

## Arka Uç Ergonomisi

### Tamamen Kurallara Dayalı, Makrosuz Arayüz Tanımı

[hpc](https://github.com/i18n-site/hpc) dizin kurallarına uygun olarak kök dizin altındaki public alt modüller taranır ve rota gruplarına karşılık gelir; bir alt modüldeki public async işlevler, iş mantığı işlevlerinde prosedürel makro açıklamaları gerektirmeden doğrudan arayüz olarak kullanıma sunulur.

Örneğin, dizin eşlemesi aşağıdaki gibidir:

- api/mod.rs içindeki pub mod pub_api, gen::pub_api yönlendirme modülü olarak kullanıma sunulur
- api/auth.rs içindeki pub async fn signin, bu grup altında bir arayüz olarak kullanıma sunulur.

Parametreler, sözdizimi ayrıştırması sırasında türlerine göre otomatik olarak sınıflandırılır:

- &Ctx, SetCookie, SetHeader ve StreamTx dahil olmak üzere çerçevenin temel öğeleri ve tutamaçları, ön uç parametre listesine dahil edilmez.
- Çıkarıcılar Ext aracılığıyla tek tip olarak beyan edilir; örneğin Ext(user): Ext<AuthUser>; iş türleri tam yollar kullanır, örneğin Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, sunucu tarafı bağlam tarafından otomatik olarak çıkarılır.
- Geriye kalan tüm parametreler, beyan sırasına göre ön uç çağrı argümanlarına eşlenir ve tüm yük icode olarak iletilir.

Örnek iş fonksiyonu:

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

// Tekli çağrı: özel bir hata türü gerekmediğinde ikinci genel parametreyi atlayın.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Özel çıkarıcılar ve güçlü tipli iş hataları.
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

// Yazma-başlığı arayüzü: imza SetCookie veya SetHeader içerdiğinde oluşturulan writes_head'de true olarak işaretlenir
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // İsteğe bağlı bir meydan okuma yükü ile bir CAPTCHA durum kodu döndürür.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // İş hataları, ? aracılığıyla otomatik olarak güçlü tipli hata çerçevelerine dönüştürülür.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Sunucu tarafı akışlı gönderim: StreamTx aracılığıyla sürekli olarak girdiler yayınlanır.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // İstemci bağlantıyı kestiğinde send bir hata döndürür; derhal çıkış yapın ve üst akış görevini serbest bırakın.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Çıkarıcılar ve Grup İçi Önbellekleme

Aynı gruptaki eşzamanlı çağrılar, istek bağlamı Ctx'i paylaşır. Bir özel çıkarıcı Extract'i uyguladığında, o grup içindeki iş parçacığına özel bağlamda TypeId ile önbelleğe alınır; bu sayede birden fazla eşzamanlı alt çağrının oturum açma durumunu veya veritabanını gereksiz yere sorgulaması engellenir.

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
      // Mevcut alt çağrıyı bir framework durum koduyla doğrudan sonlandırın.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Başlık Yazma Bariyeri ve Eşzamanlı Yürütme

HTTP yanıt başlıkları, ilk gövde parçasından önce gönderilmelidir; aksi takdirde sunucu artık Set-Cookie gönderemez.

Kod üreteci, işlev imzalarına göre RpcHandler::writes_head(&self, func_id: u32) -> bool fonksiyonunu üretir; sunucu, toplu işlemin başlık yazma çağrıları içerip içermediğine bağlı olarak çıktı modunu değiştirir:

- Başlık yazma arayüzü içermeyen normal bir toplu işlemde, en dıştaki ara katman HTTP yanıt başlıklarını yazdıktan hemen sonra boşaltır; alt çağrılar eşzamanlı olarak yürütülür ve tamamlanma sırasına göre çerçeveleri geri yazar.
- Toplu işlem başlık yazma arayüzleri içerdiğinde, tüm alt çağrılar yine de eşzamanlı olarak başlatılır, ancak HTTP yanıt başlıklarının boşaltılması her bir başlık yazma çağrısı tamamlanana kadar ertelenir; daha erken tamamlanan normal çağrılardan gelen çerçeveler bir bellek arabelleğinde bekletilir. Son başlık yazma çağrısı bittiğinde veya erken çıktığında, yanıt başlıkları birleştirilip hemen gönderilir, arabellek boşaltılır ve doğrudan akışlı çıktı yeniden başlar.

### Yönlendirme, Ara Katmanlar ve Başlatma

Yönlendirme, zincir tabanlı genel derlemeyi kullanır; düz HTTP yolları ile gruplanmış toplu işleme yollarının bir arada bulunmasını destekler; tüm yollar ve ara katmanlar derleme zamanında monomorfize edilir, bu nedenle dinamik dağıtım ek yükü yoktur. Katmanlar, kayıt sırasına göre içten dışa sarılır; daha sonra kaydedilen katmanlar dış tarafta yer alır ve istekleri ilk alanlar olur.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Genel grup: cihaz tanımlayıcı Cookie ara katmanını bağlayın
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Kimlik doğrulama grubu: ana yola birleştirmeden önce isteğe bağlı olarak bağımsız ara katmanlar ekleyin
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Normal HTTP yolu.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Paylaşılan dış ara katmanlar.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Çapraz kaynaklı cihaz çerezleri, kimlik doğrulama bilgilerinin açıkça etkinleştirilmesini gerektirir
        .with_credential(true)
        // Captcha yeniden deneme başlığı, açıkça izin listesi eklenmesini gerektirir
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

Altta yatan hio_srv::Server, sürücüye açık giriş noktaları olan Server::on(core, addr) ve Server::with_listener(listener) yöntemlerini sağlar; h3 özelliği etkinleştirildiğinde with_alt_svc ve serve_h3(app, h3_cfg) aynı yönlendirmeyi, ara katmanları ve kapatma bayrağını paylaşarak aynı portta HTTP/1.1, HTTP/2 ve HTTP/3'ü eş zamanlı olarak sunmaya olanak tanır.

### Ara Katmanlar ve İstek Yardımcıları

[set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) ve [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) modüllerinden arıtılarak iş parçacığına özel ara katmanlar ve çıkarıcılara dönüştürülmüştür. Cihaz Çerezleri `hio_api_cookie`, genel amaçlı HTTP ara katmanları `hio_srv_mw` ve captcha kimlik bilgileri `hio_api_captcha` tarafından sağlanır:

- CookieI: Değeri on altı baytlık bir cihaz tanımlayıcısı artı sabit dört karakterli bir düzenleme tarihinden oluşan tek bir i çerezi kullanır; çerez eksik ya da biçim hatası içerdiğinde rastgele baytlar üretilir ve HttpOnly, Secure, Path=/, Partitioned öznitelikleriyle birlikte en fazla dört yüz günlük bir sona erme süresiyle base64url kodlamasıyla iletilir.
- Otomatik yenileme: Düzenleme tarihi varsayılan ~12 günlük yenileme aralığını aştığında ya da gelecekte bir tarihe denk geldiğinde aynı i güncellenmiş bir düzenleme tarihiyle yeniden düzenlenir; bu aralık içindeki istekler için yanıt başlığı yazılmaz. Kenar proxy'ler ilk 22 karakteri kararlı bir yönlendirme anahtarı olarak kullanır.
- Etki alanı politikası: Varsayılan olarak, isteğin Host alanından sondaki genel sonek etiketini çıkaran CookieDomain::AUTO_TLD kullanılır (with_tld_level üzerinden ayarlanabilir); belirlenmiş sabit bir etki alanı için CookieDomain::fixed ve mevcut Host ile sınırlamak için CookieDomain::HOST_ONLY de desteklenir.
- RealIp: Varsayılan olarak proxy başlıklarına güvenilmez; .trusted() çağrıldıktan sonra istemcinin gerçek adresi CF-Connecting-IP, X-Real-IP, X-Forwarded-For öncelik sırasına göre çözülür ve hiçbir başlık eşleşmediğinde ya da güven etkinleştirilmediğinde eş bağlantı adresine geri dönülür.
- CaptchaToken: Yeniden deneme başlığı c'nden base64url kodlanmış captcha kimlik bilgisini okur ve API doğrulaması için bağlama enjekte eder.
- Cors: CorsOrigin::Any, CorsOrigin::Echo ve CorsOrigin::Fixed değerlerini destekler; OPTIONS ön uçuş isteklerini otomatik olarak yakalar ve 204 döndürür; varsayılan olarak yalnızca content-type izin verilir ve captcha başlığı allow_header(hio_api_captcha::CAPTCHA_HEADER) aracılığıyla eklenir.
- BodyLimit: İstek gövdesinin bayt uzunluk sınırını ara katman aşamasında doğrular ve aşıldığında 413 Payload Too Large döndürür.
- TraceLog: İlgili Info log hedefi etkinleştirildiğinde her isteğin yöntemini, yolunu, durum kodunu, eş adresini ve mikrosaniye cinsinden süresini kaydeder.

## Kablolu Protokol ve Durum Kodları

### İstek ve Yanıt Çerçeveleme

İstek yöntemi PUT olarak sabittir; gövde tek bir icode ile kodlanmış CallLi'dir:

- id_li: Çağrı sıra numaralarının listesi; sıra numaraları aynı toplu işlem içinde benzersizdir.
- func_li: Fonksiyon enum ordinal değerlerinin listesi
- arg_li: Karşılık gelen argümanlar için icode ile kodlanmış bayt yüklerinin listesi

Yanıt HTTP 200 döndürür; HTTP/1.1 Transfer-Encoding: chunked içinde veya HTTP/2 ve HTTP/3'ün DATA akışında açık uzunluk tabanlı çerçeveleme kullanılır; ayrıştırma, taşıma katmanı bölünme sınırlarından bağımsızdır:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Aynı toplu işlem içinde farklı call_id'ler, gerçek tamamlanma sırasına göre geri yazılır; sunucu tarafındaki bir akış uç noktası aynı call_id için art arda birden fazla StreamItem çerçevesi yayar, ardından bir StreamEnd veya hata çerçevesi gelir. call_id 0 olduğunda, bu, kodlama hatası, sayım taşması veya boyut sınırı aşımı gibi toplu işlem düzeyinde bir çerçeveleme hatasını gösterir.

### Durum Kodu Tanımları

Altta yatan gösterim, bireysel çağrı durumları için u8 kullanır; çerçeve aşağıdaki anlamları saklar:

- Ok: Tekli çağrı başarılı oldu; yük, dönüş değerinin icode baytlarıdır
- StreamItem: Tek bir akış veri öğesi; yük, öğe türünün icode baytlarıdır
- StreamEnd: Akış normal şekilde tamamlandı; yük boştur
- Err: İş katmanı hatası döndürüldü; yük, uç nokta hata türünün icode baytlarıdır
- Captcha: İnsan doğrulaması gerekli; yük, isteğe bağlı captcha zorluk verisidir
- NeedSignin: Oturum açılmamış veya oturum süresi dolmuş
- NoPermission: Yetersiz izinler
- RateLimit: Hız sınırı tetiklendi
- MissFunc: Fonksiyon ordinal değeri bulunamadı veya hizmet dışı bırakıldı
- ArgsInvalid: İstek gövdesinin, girdi argümanlarının veya captcha istek başlığının kodlanamaması.
- BatchLimit: Toplu işlem başına çağrı sayısı veya yük boyutu sınırı aşıldı
- Internal: Beklenmedik dahili sunucu hatası
- MiddlewareErr: Ara katman reddetti veya yürütme başarısız oldu

### CAPTCHA Yeniden Deneme Mekanizması

Birden fazla eşzamanlı alt çağrı aynı anda CAPTCHA'yı tetiklediğinde, ön yüz captcha istemlerini birleştirmez; bunun yerine her bir call_id için kullanıcı tarafından kaydedilen asenkron captcha işlevini bağımsız olarak çağırır, ardından base64url kimlik bilgilerini HTTP istek başlığı `c` içinde taşıyan tek bir PUT isteğini doğrudan sunucuya yeniden gönderir.

## Kod Üretimi ve Artımlı Gelişim

### Tarama ve CLI Argümanları

CLI aracı, argümanları clap_args üzerinden ayrıştırır ve belirtilen bir kaynak dizini altındaki genel modülleri ve işlevleri tarar:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Konumsal argüman: Rust API kaynak dizininin yolu (mod.rs veya lib.rs içerir).
- --rs: Üretilen Rust enum türleri, rota bağlamaları ve yönlendirici için çıktı dizini
- --js: Üretilen ön yüz kodlayıcıları, uç nokta işlevleri ve tür bildirimleri için çıktı dizini
- --runtime: Üretilen koddaki ön yüz çalışma zamanı için içe aktarma yolu; varsayılan olarak ./_.js
- --icode-pkg: Üretilen koddaki icode temel çalışma zamanı için içe aktarma paket adı; varsayılan olarak @i18n.site/icode.
- --bigint-type: Belirtilen bir tür takma adını BigInt kodlayıcısına (u64n veya i64n) eşler; virgülle ayrılmış değerleri veya yinelenen bayrakları destekler.

### Artımlı Olarak Kararlı Enum Türleri ve Argüman Yapısı Üretimi

Her tarama önce mevcut üretilmiş dosyaları okur ve numaralandırmayı işlevin tam adına göre hizalar; yeni işlevler bir sonraki sıralı numarayı alır, silinmiş işlevler numaralarını asla yeniden kullanılmayan bir yorum yer tutucusu olarak korur ve aynı ada sahip geri getirilen bir işlev orijinal numarasını kullanmaya devam eder; bu da gri yayımlar ve sıcak yeniden başlatmalar sırasında sürümler arası protokol uyumluluğunu garanti eder:

```rust
// DÜZENLEMEYİN, hio_api_gen TARAFINDAN ÜRETİLDİ

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

İşlevsel işlev argümanları (çerçeve parametreleri hariç) için aşağıdaki kurallar otomatik olarak uygulanır:

- Sıfır işlevsel argüman: doğrudan boş bir gönderim yükü gönderilir; hiçbir yapı üretilmez.
- Zaten özel bir yapı olan tek bir işlevsel argüman: bu yapı doğrudan yeniden kullanılır.
- Tek bir skaler, kapsayıcı veya enum girdi parametresi ile çok parametreli işlevler, icode meta verisi son ekli açıklamalarını taşımak üzere üretilen dosyada otomatik olarak gizli bir girdi yapısı sentezler; bu da eski istemci uyumluluğunu bozmadan daha sonra sona isteğe bağlı parametreler eklemeyi kolaylaştırır.
- Bir işlev, argümanları &str veya &[u8] olarak kabul ediyorsa, oluşturulan argüman yapısı otomatik olarak yaşam süresi parametrelerini taşır ve sıfır kopyalama kod çözme ile istek arabelleğinden borç alır; sondaki ardışık Option parametreleri otomatik olarak icode varsayılan-değer işaretçileriyle etiketlenir.

### Tür Erişilebilirlik Takibi ve Doğrulama

Tarayıcı, her rota tarafından sunulan kök arayüz türlerinden başlayarak argümanlar, dönüş değerleri, StreamTx öğeleri ve iş hataları boyunca aşağıya doğru iz sürer; modüller ve çalışma alanı genelinde referans verilen özel yapıları, numaralandırmaları ve tür takma adlarını takip eder:

- Yalnızca arayüzden gerçekten erişilebilen türler oluşturulur; dahili özel veri yapıları ön yüze sunulmaz.
- Jenerik yapılar, arayüz türü argümanlarına göre monomorfize edilir; tür takma adları şeffaf şekilde çözülür.
- Alan düzeyindeki skip ve const default nitelikleri senkronize edilir; bir varsayılan değer, statik tarafta değerlendirilemeyen karmaşık bir ifade içeriyorsa, tarama zamanı hatası bildirilir.
- Yedi altmış dört bit tam hassasiyet gerektiren tamsayı türleri için --bigint-type, tarayıcının çift hassasiyetli kayan noktalı sayılarından kaynaklanan hassasiyet kaybını önlemek üzere belirtilen bir takma adı BigInt kodlayıcısına eşler.
- Erişilebilir bir özel tür icode Encode veya Decode derive niteliğinden yoksunsa, tarama aşaması tam dosya yoluyla birlikte bir hata bildirir.

### JS Çıktı Yapısı ve Yorum Aktarımı

[icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) dosyasının statik derleme tarzını takiben, ön yüz kod üretimi, ana makine Node veya Bun çalışma zamanına bağımlılık olmaksızın saf Rust ile gerçekleştirilir:

- Yapılar ve demetler, kompakt konumsal-dizi temsillerini korur; derleme zamanında, sık kullanılan yerel birleştiriciler paylaşılan _e.js ve _d.js dosyalarına çıkarılır; aynı kablo imzalı türler yeniden kullanım için otomatik olarak yeniden dışa aktarılır ve bu, paketleyicinin talep üzerine tree-shaking yapabilmesini sağlar.
- Her yapıyla senkronize olarak bir alan-indisi sabit nesnesi oluşturulur; bu nesne hem dizi ayrıştırma hem de indis sabitleri aracılığıyla ad tabanlı alan erişimini destekler ve nesne sarmalama ek yükü sıfırdır.
- Yükleme içermeyen numaralandırmalar, adlandırılmış tamsayı sabit nesneleri oluşturur; yükleme taşıyan numaralandırmalar, ayrıştırılmış demet birleşimleri oluşturur; iş hatası numaralandırmaları ve yapıları, ilgili çağrının hata kod çözücüsüne otomatik olarak bağlanır.
- Her arayüz dosyası, temel çağırma temel öğelerini ./_.js dosyasından içe aktarır ve işlev kimliğini, girdi kodlayıcısını, çıkış kod çözücüsünü ve hata kod çözücüsünü otomatik olarak bağlar.
- Ayrıca, TypeScript adlandırılmış demetlerini kullanarak tüm alan adlarını, alan-indis sabit türlerini ve enum varyant tanımlarını korumak amacıyla tam .d.ts bildirim dosyalarını senkronize olarak da oluşturur.
- Rust kaynağındaki dokümantasyon yorumlarını çıkarır ve bunları oluşturulan .js ve .d.ts dosyalarındaki fonksiyonlara, parametrelere, struct'lara, alanlara ve enum varyantlarına otomatik olarak aktarır.

## Ön yüz ergonomisi

### Çalışma zamanı yapılandırması

Ön yüz çalışma zamanı ./_.js, State, StatusError ve aşağıdaki ortam yapılandırma kancalarını dışa aktarır:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// API temel adresini veya rota önekini ayarlayın
setBase('/api')

// İsteğe bağlı: toplu işlem sınırını ayarlayın (varsayılan: her toplu işlemde en fazla 64 öğe ve 256 KiB).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Asenkron CAPTCHA açılır pencere mantığını kaydedin; her tetikleme, birleştirme yapmadan ayrı olarak çağrılır
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Global bir durum kodu kancası kaydedin; dönüş değeri abonelikten çıkmak için kullanılabilir.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### İş çağrıları ve otomatik toplu işleme

Oluşturulan ön yüz fonksiyonları, normal asenkron fonksiyonlarla aynı şekilde davranır; çalışma zamanı rota başına bir bekleme kuyruğu tutar ve isteğe bağlı son parametre aracılığıyla sinyal ve başlıkların iletilmesini destekler:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Aynı olay döngüsü içinde aynı rotaya yapılan çağrılar, mikro görevler aracılığıyla otomatik olarak tek bir PUT isteğinde birleştirilir
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Alanlara yapı sökme veya struct-indis sabitleri aracılığıyla erişilebilir; ek sarmalayıcı nesneler gerekmez
const [uid, name] = user
console.log(uid, name, user[User.name])

// Güçlü tipli iş hataları otomatik olarak ayrıştırılır ve ardından fırlatılır
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Yanlış şifre')
  }
}

// Sunucu tarafı akış geri bildirimleri bir AsyncIterable döndürür ve AbortSignal aracılığıyla aktif iptali destekler
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Toplu işleme ve doğrudan gönderim kuralları:

- Aynı rota üzerindeki tekli çağrılar kuyruğa alınır ve kuyruğu toplu olarak boşaltmak için ilk öğe üzerinde bir mikro görev planlanır; kuyruk öğe sayısı veya kodlanmış bayt sayısı sınıra ulaştığında, toplu işlem hemen gönderilir.
- CAPTCHA başlığı c'yi taşıyan yeniden deneme çağrıları, tek toplu işlem bayt eşiğini aşan aşırı büyük yükler ve sunucu tarafı akış çağrıları, toplu işlem kuyruğunu otomatik olarak atlayıp bağımsız PUT istekleri gönderir; bu da bir akış isteğinin ön uç tarafından iptal edilmesinin, aynı toplu işlemdeki kısa çağrıları istemeden kesintiye uğratmasını önler.

## Dinamik Sertifika Önbelleği

Çok alanlı TLS ve QUIC senaryoları için bir sertifika yükleme sözleşmesi ve tek çekirdekli kilit gerektirmeyen bir önbellek sağlar:

- Ayrıştırılmış depolama uyarlaması: hio_cert_trait::CertLoader, Send sınırı gerektirmediğinden alt katman doğrudan iş parçacığına özel bir bağlantı havuzunu tutabilir; load, isteğe bağlı bir SNI kabul eder (SNI yoksa CertScope::Default döndürür) ve Tam ile Jenerik kapsamlarını destekler.
- Eşzamanlı birleştirme ve atma: hio_cert::CertStore, çekirdek başına bir Rc aracılığıyla paylaşılır; aynı alan adına yönelik eşzamanlı soğuk yüklemeler, zaman aşımı kontrollü tek bir üst kaynak sorgusunda birleştirilir; S3-FIFO ve LRU atma politikalarını, boş sonuçlar ve hatalar için negatif önbellekleme ile arka planda periyodik temizlemeyi destekler.
- Süre doluşu güvenli kaldırma: süresi dolmuş bir sertifika tespit edildiğinde, yaprak sertifikanın SHA-256 parmak izini içeren bir ExpiredCert, CertLoader::remove'ye iletilir; bu, eşzamanlı yenileme sırasında yeni verilmiş bir sertifikanın yanlışlıkla silinmesini önler.
- Protokol arası yeniden kullanım: aynı CertStore, yapılandırılmış ALPN listelerine göre resolve_tcp ve resolve_quic aracılığıyla TCP ve QUIC sunucu yapılandırmalarını oluşturup önbelleğe alır ve TLS el sıkışmasıyla doğrudan entegrasyon için SniResolve arayüzünü uygular.

## Sorunsuz kapatma ve kesintisiz yeniden başlatma

### Kapatma sinyalleri ve bağlantı boşaltma

Sunucu, hio_signal::ShutdownFlag (Server::with_shutdown_flag veya cephe Server::with_ctrl_c) aracılığıyla kesinti ve sonlandırma sinyallerini izler:

- Sinyal alındığında, yeni bağlantı kabulünü derhal durdurur, boşta bekleyen uzun ömürlü bağlantıları uyandırıp kapatır; aynı anda aktif HTTP/2 ve HTTP/3 bağlantılarına GOAWAY çerçeveleri göndererek istemcileri geçiş yapmaları için bilgilendirir.
- Devam eden isteklerin ve aktif akışların drain_timeout penceresi içinde doğal olarak tamamlanmasını bekler, ardından kalan bağlantıları sorunsuzca geri alır ve zaman aşımında işlemi sonlandırır.

### Linux Sıcak Yeniden Başlatma ve systemd Entegrasyonu

Linux çekirdek başına bağımsız olay döngüsü mimarisini hedefleyen hio_restart ve hio_quic_dcid, sıfır paket kaybıyla sıcak yeniden başlatma sağlamak için birlikte çalışır:

- Çekirdek düzeyinde trafik bölme ve TCP geçişi: her işçi çekirdeği SO_REUSEPORT üzerinden portu dinler; Linux'ta KernelRouter paylaşılan bir harita oluşturur ve bir BpfProg (BPF_PROG_TYPE_SK_REUSEPORT) bağlar. Yeni örnek hazır olduğunda, active_gen nesli değiştirilerek yeni bağlantılar yeni işleme yönlendirilir; net.ipv4.tcp_migrate_req ise henüz accept tarafından alınmamış el sıkışma bağlantılarını taşır.
- DCID tabanlı QUIC yönlendirmesi: QUIC sunucusu sihirli sürüm, nesil numarası ve işçi çekirdeği kimliğini hedef bağlantı tanımlayıcısı DcidRoute içine kodlar. Yükseltme penceresi sırasında eBPF programı, uzun başlıklı el sıkışma paketlerini yeni nesle yönlendirir; eski nesli taşıyan kısa başlıklı veri paketlerini ise eski işlemin ilgili çekirdeğine geri gönderir. Bu çekirdek, istemci geçişini yönlendirmek amacıyla HTTP/3 GOAWAY yayımlayarak iş birliği yapar.
- systemd koordinasyon akışı: servis birimi Type=notify modunu kullanır; SdNotify, systemd'ye Ready, Reloading ve Stopping durumlarını bildirir ve eski örneğe boşaltma talimatı vermeden önce BPF harita dosya tanımlayıcısını bir Unix alan soketi üzerinden devreder.
- Geliştirme makinesi ve kısıtlı ortam için yedek çözüm: macOS'ta ya da CAP_BPF / CAP_NET_ADMIN ayrıcalıklarından yoksun ortamlarda sistem, dinleme dosya tanımlayıcısını bir Unix alan soketi SCM_RIGHTS (handoff_listener) üzerinden devretmeye otomatik olarak düşer ve bağlantı boşaltma işlemini GOAWAY ile birlikte tamamlar.

## Bu Çalışma Alanını Oluşturma

Kasalar, bir kayıt defteri `version`ının yanında bir `path` gereksinimi aracılığıyla çalışma zamanına bağlıdır; bu nedenle [hio](https://atomgit.com/net3/hio) kopyası bu depoyla aynı dizinde bulunmalıdır. `cargo publish` yolu atar ve sürüm gereksinimini korur, dolayısıyla yerel düzen sürüm çıktısını değiştirmez.
