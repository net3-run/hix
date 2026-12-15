# hio_api

Vahid HTTP (HTTP/1.1, HTTP/2, HTTP/3), dinamik sertifikat önbellekləndirməsi və akışlı toplu emal çərçivəsi; hio təhlükəsizlik yerli asinkron işləmə mühiti və [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) sütunlu ikili kodlaşdırma əsasında qurulub.

Bütün RPC sorğuları bərabər şəkildə PUT metodundan istifadə edir; girişlər, çıxışlar və biznes xətaları icode ilə kodlaşdırılır. Tək sorğu çoxlu eyni vaxtda çağırışları və server tərəfində akışlı göndərməni dəstəkləyir; artımlı enum və brauzer tərəfində çağırma modulu isə sırf konvensiyaya əsaslanan, makro olmadan skanlama yolu ilə avtomatik yaradılır.

## Dizayn Məqsədləri

- Vahid çox-protokollu server: HTTP/1.1 təbii olaraq təmin olunur, TLS, HTTP/2 (tam daxili QUIC) və HTTP/3 isə xüsusiyyətlər vasitəsilə tələbə görə aktivləşdirilir; birləşdirilmiş yönləndirmə və akışlı cavab abstraksiyası təqdim olunur.
- Təhlükəsizlik yerli kilidsiz arxitektura: hio-nun hər nüvə üçün eksklüziv hadisə dövrü modelini miras götürür; aktiv yollarda nüvələr arası kilidlər, atomik əməliyyatlar və ya dinamik göndərmə qutusu yoxdur, aralıq proqram zənciri isə kompilyasiya zamanı monomorfizə olunur.
- Qruplaşdırılmış toplu emal və çoxlu akışlı yayım: yollarda müstəqil aralıq proqramların quraşdırılmasını dəstəkləyir. Eyni yola eyni vaxtda gələn çağırışlar tək PUT əməliyyatına yığılır; server onları eyni vaxtda icra edir və açıq çərçivə ilə bölünmüş akışlı yayım vasitəsilə tamamlanma sırasına görə geri yazır, həmçinin tək çağırış üçün davamlı server tərəfində göndərmələri dəstəkləyir.
- Yazma başı maneə mexanizmi: kod generatoru kompilyasiya zamanı interfeys imzalarını SetCookie və ya SetHeader üçün skan edir və RpcHandler::writes_head yaradır. Server cavab başlıqlarını yığmağı bütün yazma başı çağırışları tamamlanana qədər təxirə salır, sonra başlıqları birləşdirir və akışlı çıxışı davam etdirir.
- Tək nüvəli kilidsiz dinamik sertifikat önbellekləndirməsi: SNI vasitəsilə tələbə görə yüklənir və eyni vaxtda gələn sorğuları birləşdirir, wildcard paylaşımı və bitmə geri çağırışlarını dəstəkləyir. Eyni önbellekləndirmə nümunəsi ALPN əsasında müvafiq olaraq TCP və QUIC server konfiqurasiyalarını çıxarır.
- Sırf konvensiyaya əsaslanan, makro olmadan kod yaradılması: Rust sintaksisi təhlili vasitəsilə konvensiya direktoriyasını və ictimai asinkron funksiyaları skan edir, heç vaxt təkrarlanmayan ID-lərə malik funksiya siyahısını və dispetçeri artımlı şəkildə saxlayır, həmçinin [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) ilə uyğunlaşdırılmış, tələbə görə ağacdan silinə bilən JS modulları və tam tip elanları yaradır.
- Səlis avtomatik paketləşdirmə və CAPTCHA yenidən cəhdi: Brauzer zamanı mikrotapşırıqlar marşruta görə avtomatik paketlənir; server tərəfindən axın çağırışları müstəqil şəkildə göndərilir və ləğv dəstəyi təmin edir. CAPTCHA status kodu tetiklənəndə pop-up pəncərələr birləşdirilmir — hər bir çağırış ayrıca yenidən cəhd edilir və etibarlılıq məlumatları sorğu başlıqları vasitəsilə qaytarılır.
- Sıfır fasiləli yenidən başlanğıc və səmərəli bağlanma: Boşaltma üçün ShutdownFlag siqnalı inteqrasiya olunur və systemd ilə koordinasiya edilərək Linux-da sıfır paket itkisi ilə isti yenidən başlanğıc axını təmin edir; bu, TCP köçürülməsi və DCID kodlaşdırma əsaslı kernel səviyyəsində QUIC marşrutlaşdırmanı əhatə edir.

## Modul Quruluşu

Bu iş sahəsi yalnız yuxarı səviyyəli RPC paketini ehtiva edir:

- core (hio_api_core): Icode əsaslı axın paket emalı nüvəsi, açıq cavab çərçivələndirməsi, State status kodları, Ctx sorğu konteksti və xassəyə giriş, paket üzrə ekstraktor keşləməsi, RpcHandler::writes_head yazma başlığı maneəsi və StreamTx-i müəyyən edir.
- cookie (hio_api_cookie): Cihaz Cookie aralıq proqramı və DeviceId ekstraktoru; bir i Cookie sabit uzunluqlu identifikator və veriliş tarixi daşıyır.
- captcha (hio_api_captcha): Captcha yenidən cəhdi etibarlılıq məlumatları ekstraktoru, c başlığındakı padsız base64url-ni dekodlayır.
- gen (hio_api_gen / hio-api-gen): Rust sintaksisi skanlayan və kod yaradan CLI aləti, clap_args vasitəsilə arqumentləri ayırdedərək tədricən sabit Func enum, server tərəfi dispetçeri, frontend kodek modulları və növ bəyanları yaradır.
- js: brauzer tərəfi zamanı _.js, mikrotapşırıq əsaslı avtomatik birləşən paket növbəsi, axın çərçivələri ayırdetmə, müstəqil Captcha yenidən cəhdi və status kodu qoşmaları təmin edir.

## Backend Ergonomikası

### Tam Konvensiya, Sıfır Makro Arayüz Tərifləməsi

[hpc](https://github.com/i18n-site/hpc) kataloq konvensiyalarına uyğun olaraq, kök altındakı açıq alt modullar skan edilir və marşrut qruplarına uyğun gəlir; alt modul daxilindəki açıq async funksiyalar iş funksiyaları üzərində prosedural makro qeydləri tələb etmədən birbaşa arayüz kimi təqdim olunur.

Məsələn, kataloq xəritələməsi aşağıdakı kimidir:

- api/mod.rs-dəki pub mod pub_api, gen::pub_api marşrut modulu kimi təqdim olunur
- api/auth.rs-dəki pub async fn signin, həmin qrup daxilində bir arayüz kimi təqdim olunur.

Parametrlər sintaksis ayırdetməsi zamanı avtomatik olaraq növlərinə görə təsnif edilir:

- Framework primitivləri və tutacaqları, o cümlədən &Ctx, SetCookie, SetHeader və StreamTx, frontend parametr siyahısına daxil edilmir.
- Ekstraktorlar bərk Ext vasitəsilə elan olunur, məs. Ext(user): Ext<AuthUser>; biznes tipləri tam yollar istifadə edir, məs. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, server tərəfi kontekst tərəfindən avtomatik əldə edilir.
- Qalan bütün parametrlər elan olunma sırasına əsasən ön cəhət çağırma arqumentlərinə xəritələnir və bütün yükləmə icode formatında ötürülür.

Biznes funksiya nümunəsi:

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

// Unar çağırma: xüsusi xəta tipi tələb edilmədikdə ikinci ümumi parametrdən imtina edin.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Xüsusi ekstraktorlar və güclü tipli biznes xətaları.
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

// Yazı baş interface: imzada SetCookie və ya SetHeader daxil olduqda yaranmış writes_head-ə həqiqi qeyd edilir
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // İstifadəyə verilmiş CAPTCHA status kodu ilə alternativ tələb yükləməsini qaytarır.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Biznes xətaları ? vasitəsilə avtomatik olaraq güclü tipli xəta çərçivələrinə çevrilir.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Server tərəfi axın ötürməsi: StreamTx vasitəsilə daimi olaraq elementləri ötürür.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Müştəri kəsildikdə, göndərmə xəta qaytarır; dərhal çıxın və yuxarı axın vəzifəsini azad edin.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstraktorlar və Partiya Daxili Kəşləmə

Eyni partidada paralel çağırışlar istəmə kontekstini Ctx paylaşır. Xüsusi ekstraktor Extract-də icra olunduqda, həmin partidada thread-lokal kontekstdə TypeId ilə kəşləyir, bununla da bir neçə paralel alt çağırışın giriş vəziyyətini və ya məlumat bazasını təkrar sorğulamasının qarşısını alır.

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
      // Mövcud alt çağırışı birbaşa çərçivə status kodu ilə dayandırın.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Yazı Başlığı Bariyeri və Eşzamanlı İcra

HTTP cavab başlıqları birinci gövdə parçasından əvvəl göndərilməlidir; əks təqdirdə server artıq Set-Cookie göndərə bilməz.

Kod generatoru biznes funksiyası imzalarına əsasən RpcHandler::writes_head(&self, func_id: u32) -> bool yaradır; server, partiyada baş-yazı çağırışlarının olub-olmamasına görə çıxış rejimini dəyişir:

- Baş-yazı interfeysləri olmayan normal partiya üçün ən xarici middleware HTTP cavab başlıqlarını yazdıqdan dərhal sonra boşaldır; alt çağırışlar eşzamanlı icra olunur və çərçivələri tamamlanma ardıcıllığı ilə geri yazır.
- Partiya baş-yazı interfeysləri ehtiva etdikdə bütün alt çağırışlar hətta eşzamanlı başlanır, lakin HTTP cavab başlıqlarının boşaldılması bütün baş-yazı çağırışları tamalanana qədər təxirə salınır; daha əvvəl tamamlanmış normal çağırışların çərçivələri yaddaş buferində saxlanılır. Son baş-yazı çağırışı tamamlandığı və ya erkən çıxdığı zaman cavab başlıqları birləşdirilərək dərhal göndərilir, bufer boşaldılır və birbaşa axın çıxışı davam etdirilir.

### Marşrutlaşdırma, Middleware və İşə Düşmə

Marşrutlaşdırma zəncir əsaslı ümumi quruluşdan istifadə edir, sadə HTTP marşrutları və qruplaşdırılmış partiya emalı marşrutlarının birgə mövcudluğunu dəstəkləyir; bütün marşrutlar və middleware kompilyasiya zamanı monomorfizasiya olunur, dinamik dispatch yükü yoxdur. Qatlar qeydiyyat ardıcıllığına görə daxildən xaricə doğru sarılır; sonradan qeydə alınmış qatlar xarici tərəfdə yerləşir və sorğuları əvvəlcə qəbul edir.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Açıq qrup: cihaz-identifikator Cookie middleware quraşdır
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Auth qrupu: əsas marşruta birləşdirməzdən əvvəl müstəqil middleware seçməli əlavə et
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Adı HTTP marşrutu.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Ortak xarici middleware.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Kəsişən mənşəli cihaz çərəzləri üçün etibarlılıq məlumatlarının açıq şəkildə aktivləşdirilməsi tələb olunur
        .with_credential(true)
        // Captcha yenidən cəhd başlığı açıq şəkildə icazə siyahısına daxil edilməsini tələb edir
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

Ağ səthdəki hio_srv::Server sürücü-xüsusi giriş nöqtələri Server::on(core, addr) və Server::with_listener(listener) təmin edir; h3 xüsusiyyəti aktivləşdirildikdə, with_alt_svc və serve_h3(app, h3_cfg) eyni portda HTTP/1.1, HTTP/2 və HTTP/3 xidmətlərini eyni anda təmin etməyə imkan verir, eyni yönləndirmə, orta qat və bağlanma bayrağını bölüşdürür.

### Orta qatlar və sorğu vasitələri

[set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) və [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) mənbələrindən ayrılaraq, məthod-əhatəli orta qatlar və çıxarışçılar şəklində toplandı. Cihaz çərəzləri `hio_api_cookie` tərəfindən, ümumi məqsədli HTTP orta qatları `hio_srv_mw` tərəfindən, captcha etibarlılıq məlumatları isə `hio_api_captcha` tərəfindən təmin olunur:

- CookieI: tək bir i çərəzindən istifadə edir; bu çərəzin dəyəri on altı baytlıq cihaz identifikatoru və sabit dörd simvoldan ibarət veriliş tarixidir; yoxdursa və ya səhv formadadırsa, təsadüfi baytlar yaradılır və base64url kodlaşdırılmış şəkildə təqdim olunur; atributlar HttpOnly, Secure, Path=/, Partitioned və maksimum dörd yüz günlük müddətdir.
- Avtomatik yeniləmə: veriliş tarixi standart ~12 günlük yeniləmə intervalını keçirsə və ya gələcəkdə olarsa, eyni i yenilənmiş veriliş tarixi ilə yenidən verilir; interval daxilindəki sorğular üçün cavab başlığı yazılmır. Uç nöqtəsi proxy-ləri ilk 22 simvolu sabit yönləndirmə açarı kimi istifadə edir.
- Domen siyasəti: standart olaraq CookieDomain::AUTO_TLD istifadə olunur; bu, sorğu Host başlığından sonuncu ictimai soneks etiketini çıxarır (with_tld_level vasitəsilə tənzimlənə bilər); müəyyən olunmuş sabit domen üçün CookieDomain::fixed və cari Host-a məhdudlaşdırmaq üçün CookieDomain::HOST_ONLY dəstəklənir.
- RealIp: proxy başlıqları standart olaraq etibarlı sayılmır; .trusted() çağırıldıqdan sonra müştərinin real ünvanı CF-Connecting-IP, X-Real-IP, X-Forwarded
- CaptchaToken: retry başlığındakı c-dən base64url formatında captcha etibarlılığını oxuyur və API yoxlaması üçün kontekstə daxil edir.
- Cors: CorsOrigin::Any, CorsOrigin::Echo və CorsOrigin::Fixed dəstəklənir; OPTIONS ön sorğu istəkləri avtomatik qəbul olunur və 204 qaytarılır; standart vəziyyətdə yalnız content-type icazə verilir və captcha başlığı allow_header(hio_api_captcha::CAPTCHA_HEADER) vasitəsilə əlavə olunur.
- BodyLimit: istək gövdəsinin bayt uzunluğu limitini middleware mərhələsində yoxlayır və limit aşdıqda 413 Payload Too Large qaytarır.
- TraceLog: uyğun Info log hədəfi aktivləşdirildikdə, hər istəyin metodunu, yolunu, status kodunu, qarşı tərəf ünvanını və mikrosekund müddətini qeyd edir.

## Wire Protokol və Status Kodları

### İstək və Cavab Çərçivələndirilməsi

İstək metodu PUT-ə sabitlənmişdir; gövdə yeganə icode kodlanmış CallLi-dır:

- id_li: çağırış ardıcıllıq nömrələrinin siyahısı; ardıcıllıq nömrələri eyni partiyada unikal olmalıdır.
- func_li: funksiya enum ordinalarının siyahısı
- arg_li: uyğun arqumentlər üçün icode kodlanmış bayt yüklərinin siyahısı

Cavab HTTP 200 qaytarır və HTTP/1.1 Transfer-Encoding: chunked və ya HTTP/2 və HTTP/3-ün DATA axını daxilində açıq uzunluq əsaslı çərçivələndirmədən istifadə edir; ayrışdırma nəqliyyat təbəqəsinin seqmentasiya sərhədlərindən asılı deyil:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Eyni partiyada fərqli call_id-lər real tamamlanma sırasına görə yazılır; server tərəfindəki axın nöqtəsi eyni call_id üçün ardıcıl bir neçə StreamItem çərçivəsi çıxarır, ondan sonra isə StreamEnd və ya xəta çərçivəsi gəlir. call_id 0 olduqda, bu, dekodlama uğursuzluğu, sayda daşma və ya ölçü limitinin aşılması kimi partiya səviyyəsində çərçivələndirmə xətası deməkdir.

### Status Kodu Tərifləri

Əsas təsvir fərdi çağırış statusu üçün u8-dan istifadə edir; çərçivə aşağıdakı semantikanı ayrır:

- Ok:Unary çağırış uğurlu oldu; yük qaytarılan dəyərin icode baytlarıdır
- StreamItem:Yeganə axın məlumat elementi; yük element növünün icode baytlarıdır
- StreamEnd:Axın normal şəkildə tamamlandı; yük boşdur
- Err:Biznes təbəqəsindən qaytarılan xəta; yük nöqtənin xəta növünün icode baytlarıdır
- Captcha:İnsan yoxlaması tələb olunur; yük ixtiyari captcha sınaq məlumatıdır
- NeedSignin:Giriş edilməyib və ya sessiya müddəti bitib
- NoPermission:Kifayət qədər icazə yoxdur
- RateLimit:Sürət limiti aktivləşdirildi
- MissFunc:Funksiya ordinalı tapılmadı və ya istifadədən çıxarılıb
- ArgsInvalid:istək gövdəsinin, giriş arqumentlərinin və ya captcha istək başlığının dekodlanması uğursuz oldu.
- BatchLimit:Partiyaya düşən çağırış sayı və ya yük ölçüsü limitdən keçdi
- Internal:Gözlənilməz daxili server xətası
- MiddlewareErr:Middleware rədd etdi və ya icra oluna bilmədi

### Captcha Təkrar Cəhd Mexanizmi

Çoxsaylı eyni vaxtda aparılan alt çağırışlar eyni anda Captcha-nı tetiklədiyi halda, frontend captcha istəklərini birləşdirmir; bunun əvəzinə, hər bir call_id üçün istifadəçi tərəfindən qeydə alınmış asinxron captcha funksiyasını müstəqil şəkildə çağırır, sonra isə base64url kimlik məlumatını HTTP sorğu başlığı `c` vasitəsilə serverə birbaşa göndərən tək bir PUT sorğusunu yenidən göndərir.

## Kod Yaratma və İnkremental İnkişaf

### Skanetmə və CLI Arqumentləri

CLI aləti arqumentləri clap_args vasitəsilə analiz edir və müəyyən edilmiş mənbə direktoriyası daxilində ictimai modulları və funksiyaları skan edir:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Yerləşmə arqumenti: Rust API mənbə direktoriyasının yolu (mod.rs və ya lib.rs fayllarını ehtiva edən).
- --rs: Yaranan Rust enum-ları, yol bağlamaları və dispetçer üçün çıxış direktoriyası
- --js: Yaranan frontend kodlayıcıları, ucu nöqtə funksiyaları və tip elanları üçün çıxış direktoriyası
- --runtime: Yaranan kodda frontend zamanı üçün import yolu; standart dəyər ./_.js
- --icode-pkg: Yaranan kodda icode əsas zamanı üçün import paketinin adı; standart dəyər @i18n.site/icode.
- --bigint-type: Müəyyən edilmiş tip aliasını BigInt kodlayıcısına (u64n və ya i64n) uyğunlaşdırır; vergüldən ayrılmış qiymətləri və ya təkrarlanan bayraqları dəstəkləyir.

### İnkremental Şəkildə Sabit Enum-lar və Arqument Strukturlarının Yaratılması

Hər bir skanetmə əvvəlcə mövcud yaranmış faylları oxuyur və funksiyaların tam adlarına görə nömrələməni uyğunlaşdırır; yeni funksiyalar növbəti sıralı nömrəni alır, silinmiş funksiyalar öz nömrələrini heç vaxt təkrar istifadə edilməyən şərhlə yer tutucu kimi saxlayır, eyni adda bərpa edilmiş funksiya isə orijinal nömrəsini davam etdirir. Bu, boz buraxılışlar və ist yenidən başladılma zamanı versiyalar arasında protokol uyğunluğunu təmin edir:

```rust
// DÜZƏLTMƏYİN, hio_api_gen TƏRƏFİNDƏN YARADILIB

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

İş funksiyalarının arqumentləri üçün (çərçivə parametrləri istisna olmaqla) aşağıdakı qaydalar avtomatik tətbiq olunur:

- Sıfır biznes arqumenti: birbaşa boş yük göndərilir; heç bir struktur yaradılmır.
- Artıq xüsusi struktura olan tək biznes arqumenti: həmin strukturu birbaşa yenidən istifadə edin.
- Yeganə skalyar, konteyner və ya enum giriş parametrləri, eləcə də çoxparametrli funksiyalar, yaradılan faylda icode metadata sonu annotasiyalarını daşımaq üçün gizli giriş strukturu avtomatik olaraq sintez edir; bu da sonradan köhnə müştəri uyğunluğunu pozmadan isteğe bağlı parametrləri axırda əlavə etməyi asanlaşdırır.
- Əgər biznes funksiyası arqumentləri &str və ya &[u8] kimi qəbul edirsə, yaradılmış arqument strukturu avtomatik olaraq ömür parametrlərini daşıyır və sorğu buferindən sıfır-kopi dekodlaşdırma ilə borc alır; sonunda ardıcıl Option parametrləri avtomatik olaraq icode defolt-dəyər markerləri ilə işarələnir.

### Növ Ulaşılabilirliyi İzlənməsi və Doğrulaması

Skayner hər bir marşrut tərəfindən açıqlanan kök interfeys növlərindən başlayır və arqumentlər, qaytarılan dəyərlər, StreamTx elementləri və biznes xataları üzrə aşağıya doğru izləyərək modullar və iş sahəsi boyunca istinad olunan xüsusi strukturları, enumları və növ aliaslarını izləyir:

- Yalnız interfeysdən əslində çatışdırıla bilən növlər yaradılır; daxili məxfi məlumat strukturları frontend-ə açıqlanmır.
- Ümumi strukturlar interfeys növ arqumentlərinə görə monomorfizasiya olunur; növ aliasları şəffaf şəkildə həll edilir.
- Saha səviyyəsində atla və sabit defolt atributları sinxronlaşdırılır; əgər defolt dəyər statik tərəfdə qiymətləndirilə bilməyən mürəkkəb ifadə əhatə edirsə, skan zamanı xəta bildirilir.
- Tam altmış dörd bit dəqiqlik tələb edən tam ədəd növləri üçün --bigint-type müəyyən edilmiş aliası BigInt kodlaşdırıcısına xəritəlayərək brauzerdəki double dəqiqlikli float-lardan dəqiqlik itkisindən qaçınır.
- Əgər çatışdırıla bilən xüsusi növün icode Encode və ya Decode derive-ı yoxdursa, skan mərhələsi dəqiq fayl yolu ilə xəta bildirir.

### JS Məhsul Strukturı və Şərlərin Ötürülməsi

[icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js)-ın statik kompilyasiya üslubuna uyğun olaraq, frontend kodu yaradılması xalis Rust-da həyata keçirilir və host Node və ya Bun runtime-ına asılılıq olmadan:

- Strukturlar və tuple-lar kompakt mövqe-massiv təmsilini saxlayır; kompilasiya zamanı təkrar istifadə olunan yerli kombinatorlar paylaşılan _e.js və _d.js fayllarına çıxarılır; eyni wire imzasına malik növlər avtomatik olaraq yenidən ixrac olunur və bundler tərəfindən tələbə əsasən tree-shaking-ə imkan verir.
- Hər bir strukturla sinxron şəkildə sahə-indeks sabit obyekti yaradılır; bu obyekt həm massiv destrukturlaşdırmasını, həm də indeks sabitləri vasitəsilə ad əsaslı sahəyə girişini dəstəkləyir və sıfır obyekt sarğı xərci ilə işləyir.
- Payload-suz enumlar adlandırılmış tam ədəd sabit obyektləri yaradır; payload daşıyan enumlar diskriminasiya olunmuş tuple birləşmələri yaradır; biznes xəta enumları və strukturları müvafiq çağırışın xəta dekodlayıcısına avtomatik olaraq bağlanır.
- Hər bir interfeys faylı ./_.js-dən əsas çağırış primitivlərini idxal edir və funksiya ID-sini, giriş kodlaşdırıcını, çıxış dekodlayıcını və xəta dekodlayıcını avtomatik olaraq bağlayır.
- Həmçinin sinxron şəkildə tam .d.ts elan faylları yaradır; TypeScript adlandırılmış demetlərindən istifadə edərək bütün sahə adlarını, sahə-indeks sabit növlərini və enum variantı təriflərini qoruyur.
- Rust mənbə kodundan dokumentasiya şərhlərini çıxarır və onları avtomatik olaraq yaradılan .js və .d.ts fayllarındakı funksiyalara, parametrlərə, strukturələrə, sahələrə və enum variantlarına ötürür.

## Frontend ergonomikası

### İşləmə zamanı konfiqurasiyası

Frontend işləmə zamanı ./_.js State, StatusError və aşağıdakı mühit konfiqurasiyası hooklarını ixrac edir:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// API-nin bazə ünvanını və ya marşrut prefiksini təyin edin
setBase('/api')

// İsteğe bağlı: partiya limitini tənzimləyin (default: hər partiyada 64-ə qədər element və 256 KiB).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Asinkron CAPTCHA pop-up məntiqini qeydə alın; hər bir işəsalma onu birləşdirmədən ayrıca çağırır
setCaptcha(async (challenge) => {
  const token =
  qaytar token
})

// Global status-kod hooku qeydiyyatdan keçirin; qaytarılan dəyər qeydiyyatdan çıxmaq üçün istifadə oluna bilər.
sabit off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### İş çağırışları və avtomatik paketləşdirmə

Yaradılmış frontend funksiyaları adi async funksiyalarla eyni şəkildə işləyir; runtime hər marşrut üçün gözləmə növbəsini saxlayır və signal və başlıqları seçimli son parametrlə ötürməyi dəstəkləyir:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Eyni marşruta çağırışlar eyni hadisə dövründə mikro-tədbirlər vasitəsilə avtomatik olaraq bir PUT əməliyyatına birləşdirilir
sabit [user, userProfile] = gözləyərək Promise.all([
  info(1),
  profile(),
])
// Sahələr destruktivləşdirmə və ya struktura indeksli sabitlər vasitəsilə əldə edilə bilər, əlavə qabıq obyektləri olmadan
sabit [uid, name] = user
console.log(uid, name, user[User.name])

// Güclü tipləndirilmiş iş səhvləri avtomatik olaraq dekod edilir və sonra atılır
cəhd et {
  gözləyərək signin('a@example.com', '123')
} tut (err) {
  əgər (err === SigninErr.BadPassword) {
    console.log('Düzgün olmayan şifrə')
  }
}

// Server tərəfində axın qaytarır AsyncIterable və aktiv ləğvi dəstəkləyir AbortSignal vasitəsilə
sabit ac = new AbortController()
gözləyərək dövr (sabit chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Paketləşdirmə və birbaşa göndərmə qaydaları:

- Eyni marşrutda birli çağırışlar növbəyə qoyulur və ilk elementdə növbəni birbaşa boşaltmaq üçün bir mikro-tədbir təyin edilir; növbədəki element sayı və ya kodlaşdırılmış bayt sayı limitə çatdıqda paket dərhal göndərilir.
- CAPTCHA başlığını daşıyan təkrar çağırışlar, tək partiyalı bayt həddini aşan həddindən artıq böyük yük məlumatları və server tərəfindəki axın çağırışları avtomatik olaraq partiya növbəsini keçid edərək müstəqil PUT sorğuları göndərirlər. Bu, frontend-də axın sorğusunun ləğv edilməsinin eyni partiyada olan qısa çağırışları qəsdən kəsməsinin qarşısını alır.

## Dinamik sertifikat keşləri

Çox domenli TLS və QUIC ssenariləri üçün sertifikat yükləmə müqaviləsi və tək nüvəli kilidsiz keş təmin edir:

- Ayrılmış yaddaş uyğunlaşdırması: hio_cert_trait::CertLoader Send bound tələb etmir, buna görə də alt qat trel-əməliyyatlı əlaqə havuzunu birbaşa saxlaya bilər; load isteğe bağlı SNI qəbul edir (SNI olmadıqda CertScope::Default qaytarır) və Dəqiq və Vildkard skoplarını dəstəkləyir.
- Eyni vaxtda birləşdirmə və çıxarma: hio_cert::CertStore nüvə başına Rc vasitəsilə paylaşılır; eyni domen üçün eyni vaxtda baş verən soyuq yükləmələr zaman nəzarəti ilə tək yuxarı axın əldəetməsinə birləşdirilir; S3-FIFO və LRU çıxarma siyasətlərini, boş nəticələr və xətlər üçün mənfi keşləməni, həmçinin fonda dövri təmizləməni dəstəkləyir.
- Müddəti bitmiş sertifikatların təhlükəsiz çıxarılması: müddəti bitmiş sertifikat aşkar edildikdə, yarpaq sertifikatın SHA-256 barmaq izini ehtiva edən ExpiredCert obyekti CertLoader::remove metoduna ötürülür. Bu, eyni vaxtda yeniləmə zamanı yeni verilmiş sertifikatın qəsdən silinməsinin qarşısını alır.
- Protokollar arası yenidən istifadə: eyni CertStore konfiqurasiya edilmiş ALPN siyahılarına uyğun olaraq resolve_tcp və resolve_quic vasitəsilə TCP və QUIC server konfiqurasiyalarını yaradır və keşləyir, həmçinin TLS əl sıxması ilə birbaşa inteqrasiya üçün SniResolve interfeysini həyata keçirir.

## Səmərəli bağlanma və sıfır fasiləli yenidən başladılmalar

### Bağlanma siqnalları və əlaqələrin boşaldılması

Server hio_signal::ShutdownFlag vasitəsilə (Server::with_shutdown_flag və ya fasad Server::with_ctrl_c) kəsmə və sonlandırma siqnallarını izləyir:

- Siqnal alındıqda yeni əlaqələri qəbul etməyi dərhal dayandırın, boşda olan uzunmüddətli əlaqələri oyadıb bağlayın; eyni zamanda aktiv HTTP/2 və HTTP/3 əlaqələrinə GOAWAY çərçivələri göndərərək müştəriləri köçürülməyə xəbərdar edin.
- Yolunda olan sorğuların və aktiv axınların boşaltma müddəti pəncərəsi daxilində təbii şəkildə tamamlanmasını gözləyin, sonra qalan əlaqələri səmərəli şəkildə geri götürün və zaman aşımında prosesi sonlandırın.

### Linux Sıcak Yenidən Başlatma və systemd İnteqrasiyası

Nüvə başına müstəqil hadisə dövrü arxitekturasını hədəfləyərək, hio_restart və hio_quic_dcid paket itkisiz sıcak yenidən başlatmanı təmin etmək üçün birlikdə işləyirlər:

- Kernel səviyyəsində trafik bölüşdürülməsi və TCP köçürülməsi: hər bir işçi nüvə SO_REUSEPORT vasitəsilə portda dinləyir; Linux-da KernelRouter paylaşılan bir xəritə yaradır və BpfProg (BPF_PROG_TYPE_SK_REUSEPORT) əlavə edir. Yeni nümunə hazır olduqda, aktiv_gen nəsli yeni bağlantıları yeni prosesə yönləndirmək üçün dəyişdirilir, net.ipv4.tcp_migrate_req isə hələ accept tərəfindən alınmamış əl sıxışma bağlantılarını köçürür.
- DCID əsaslı QUIC yönləndirməsi: QUIC serveri magic versiyasını, nəsil nömrəsini və işçi nüvə ID-sini məqsəd bağlantı identifikatoru DcidRoute-ə kodlayır. Yeniləmə pəncərəsi zamanı eBPF proqramı uzun başlıqlı əl sıxışma paketlərini yeni nəsilə, köhnə nəsli daşıyan qısa başlıql
- systemd koordinasiya axını: xidmət vahidi Type=notify rejimindən istifadə edir; SdNotify, systemd-yə Ready, Reloading və Stopping vəziyyətlərini bildirir və köhnə instansı boşaltmağa bildirməzdən əvvəl BPF xəritə fayl desriptorunu Unix domen soketi vasitəsilə ötürür.
- İnkişaf maşını və məhdud mühit ehtiyat variantı: macOS-da və ya CAP_BPF / CAP_NET_ADMIN imtiyazları olmayan mühitlərdə sistem avtomatik olaraq dinləmə fayl desriptorunu Unix domen soketi vasitəsilə SCM_RIGHTS (handoff_listener) üsulu ilə ötürməyə keçir və GOAWAY ilə birlikdə bağlantının boşaldılmasını tamamlayır.

## Bu İş Məkanını Qurmaq

Krate-lar runtime-a registry `version`-ının yanında yerləşən `path` tələbi vasitəsilə asılıdır, buna görə də [hio](https://atomgit.com/net3/hio) repo-sunun bir nüsxəsi bu repozitoriyanın yanında yerləşməlidir. `cargo publish` path tələbini çıxarır və version tələbini saxlayır, buna görə də lokal strukturlar buraxılışı dəyişdirmir.
