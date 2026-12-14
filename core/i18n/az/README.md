# hio_api_core

hio tək nüvəli runtime-ı və [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) axın toplu emalı RPC nüvəsi, [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) üzərində qurulub.

Tək PUT soruq icode kodlanmış bir partiya çağırış daşıyır. Server bağlantını qəbul edən nüvədə bütün alt çağırıları paralel icra edir və nəticələri tamamlanma ardıcıllığı ilə açıq çərçivəli cavab axınına yazır; tək çağırış müdavimən data itələyə bilər. Partiyada cavab başlığını yazan çağırış mövcud olduqda, cavab başlığı son başlıq yazma çağırışı bitənə qədər gözləyir və birbaşa göndərilir.

## Əsas xüsusiyyətlər

- Soruq gövdəsi `CallLi`-dir, paralel siyahılar çağırış nömrəsi, funksiya nömrəsi və icode kodlanmış giriş parametrlərini verir; dekodlama zamanı uzunluğun uyğunluğuna, çağırış nömrəsinin 0-dan fərqli və təkrar olmamasına, partiya sayı və bayt həddinə yoxlama aparılır; həddi aşan soruq gövdəsi sütunlu dekodlama yaddaş ayrılmasından əvvəl rədd edilir.
- Cavab axını HTTP bloklara bölünmüş gövdəsində açıq çərçivələmədən istifadə edir `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`, çağırış nömrəsi 1-dən başlayır, 0 partiya səviyyəli protokol xətaları üçün saxlanılır; təhlil ötürmə qatı paket sərhədlərindən asılı deyil; dəyişən uzunluqlu ədədlər sıx LEB128 istifadə edir, ədəd enini aşan və ya artıq baytlar istifadə edən minimal kodlamadan fərqli kodlamalar protokol xətası kimi rədd edilir.
- Çərçivə təhlili cavab buferini birbaşa ödünç alır, yük kopyalanmır, çağıran ardıcıllıqda çərçivə-bazar oxuya bilər; dekodlama uğursuz olduqda çağıranın kursoru hərəkət etdirilmir.
- Vəziyyət kodları uğur, axın mövzəsi, axın sonu, biznes xətası, təsdiq kodu, daxil olmamış, icazəsiz, məhdudlaşdırma, funksiya tapılmadı, giriş parametri səhvi, partiya həddi aşıldı, daxili xəta və vasitəçi xətasını əhatə edir.
- Xəta modeli çərçivə vəziyyətləri ilə güclü tipli biznes xətalarını fərqləndirir; biznes xətaları `?` ilə avtomatik çevrilməyə uyğun gəlir, vəziyyət kodu çıplaq qaytarıla və ya kodlanmış yüklə birlikdə qaytarıla bilər, ekstraktorun qaytardığı vəziyyət istənilən biznes xəta tipinə çevrilə bilər.
- Eyni partiyanın paralel alt çağırıları soruq kontekstini paylaşır. İstifadəçi ekstraktorları tipə görə keşləyir, bir neçə alt çağırış eyni tipi eyni anda çıxardanda `from_ctx` yalnız bir dəfə icra olunur, qalanları nəticəni gözləyib yenidən istifadə edir; uğursuzluq da yenidən istifadə olunur, çıxarma tapşırığı ləğv edildikdə gözləyən xəta alır və asılı qalmır.
- `Ctx::attr` vasitəçi tərəfindən quraşdırılan soruq atributlarını açıqlayır, xarici `Extract` tətbiqi buna əsasən atributları oxuyur, nüvə heç bir biznes sahəsini tanımır. Qurğu Cookie, təsdiq kodu və etibarlı müştəri IP sırasıyla [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) və [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw)-də yerləşir.
- Başlıq yazma maneəsi kompilasiya dövrü imzası ilə işarələnir: partiyada başlıq yazma çağırışı yoxdursa cavab başlığı dərhal göndərilir; başlıq yazma çağırışı varsa əvvəlcə bütün alt çağırıları paralel icra edilir, adət çağırıların nəticə çərçivələri müvəqqəti saxlanılır, son başlıq yazma çağırışı bitdikdə cavab başlıqları birləşdirilib birbaşa buraxılır. Maneə çağırış göndəricinin `Drop`-i ilə hesablaşılır, başlıq yazma çağırışı panic və ya ləğv olunduqda belə cavab başlığı buraxıla bilər.
- Çağırış bitiş çərçivəsindən sonra bağlanır, sonrakı təkrar göndərişlər nəzərə alınmır.
- Server axın interfeysi `StreamTx` vasitəsilə davamimən mövzələr göndərir; müştətin ayrılması əsas kanalı bağladıqda, göndəriş dərhal xəta qaytarır, biznes tapşırığı bitirə bilər.
- Bütün vəziyyətlər `Rc`, `Cell` və `RefCell`-dən istifadə edir, nüvələr arası qıfıl, atomik əməliyyat və ya qutudaş future daxil edilmir.

## İstifadə

Aşağıdakı nümunə `examples/rpc.rs`-ə uyğun gəlir.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Təqdimat dispatcher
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

// Hər partiyada bir dəfə daxil olmuş istifadəçini çıxar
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

// Biznes xətası nümayişi
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Biznes funksiya: `?` ekstraktor vəziyyətini `Result<_, BizErr>`-ə keçirir
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// UTF-8 parametrini təkrar qaytarır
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

`Extract::from_ctx` crate-in `Result` qaytarır, `Ctx::extract` isə `StatusErr` qaytarır; bu iki çevrilmə biznes funksı `Result<T>` və ya `Result<T, BizErr>` qaytarmasından asılı olmayaraq birbaşa `?` ilə keçirə biləcəyini təmin edir.

## İnterfeys

- `RpcHandler`: `writes_head` və `call`, hər funksiya qrupu üçün təqdim olunmuş kod tərəfindən paylanma tətbiq olunur.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; `Handler` tətbiq edir, birbaşa `Router::put`-ə bağlanır, vasitəçi qatlarını yığıb davam etdirə bilər.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` və `Ext`: istifadəçi ekstraktor müqaviləsi və biznes funksı üçün sarğama tipi.
- `SetHeader`: cavab başlıqlarını əlavə və vəziyyət kodunu əvəz edir. `SetCookie`: Cookie əlavə edir.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, `StreamItem` çərçivəsini göndərir.
- `State`, `ApiErr`, `StatusErr`, `Result`: vəziyyət kodları, xəta daşıyıcısı, ekstraktor vəziyyəti və nəticə alias-ı.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` və `decode_frame_li`: cavab çərçivə dərkodlama, içərisində `FrameRef` mənbə buferini sıfır kopya ilə ödünç alır.
- `CallLi` və `RpcCfg`: soruq partiyası və say, uzunluq, xam soruq gövdəsi həddi.
