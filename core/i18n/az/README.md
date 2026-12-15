# hio_api_core

hio tək-əsaslı işləmə mühiti və [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) layihəsindən gələn axınla partiyalı RPC nüvəsi əsasında, [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) üzərində qurulub.

Bir PUT sorğusu icode ilə kodlaşdırılmış çağırışlardan ibarət bir partiyanı daşıyır. Server bütün alt çağırışları bağlantını qəbul edən əsasda eyni vaxtda icra edir və nəticələri tamamlanma ardıcıllığı ilə aydın çərçivələnmiş cavab axınına yazır; ayrıca çağırışlar da məlumatları fasiləsiz şəkildə ötürə bilər. Partiyada cavab başlıqlarını yazan çağırışlar olduqda, başlıqlar son başlıq yazan çağırış bitənə qədər saxlanılır, sonra hamısı birlikdə göndərilir.

## Əsas xüsusiyyətlər

- Sorğunun gövdəsi `CallLi`-dir; paralel siyahılar müvafiq olaraq çağırışın ardıcıllıq nömrəsini, funksiya ID-sini və icode ilə kodlaşdırılmış giriş arqumentlərini təmin edir; dekodlama zamanı onların uzunluqlarının uyğun gəldiyi, çağırış ardıcıllıq nömrələrinin sıfırdan fərqli və unikal olduğu, eləcə də partiya sayı və bayt limiti qaydalarına riayət edildiyi yoxlanılır; limiti aşan sorğu gövdəsi sütunvari dekodlama yaddaş ayırmazdan əvvəl rədd edilir.
- Cavab axını HTTP-nin parçalara bölünmüş gövdəsində aydın çərçivələmədən istifadə edir: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; çağırış ardıcıllıq nömrələri 1-dən başlayır, 0 isə partiya səviyyəli protokol xətaları üçün ehtiyatda saxlanılır; ayırdetmə nəqliyyat təbəqəsinin paket sərhədlərindən asılı deyil; dəyişən uzunluqlu tam ədədlər yığcam LEB128 formatından istifadə edir, tam ədədin genişliyini aşan və ya artıq baytlardan istifadə edən minimal olmayan kodlaşdırmalar protokol xətası kimi rədd edilir.
- Çərçivənin ayırdetməsi məlumat bloklarını kopyalamadan birbaşa cavab buferindən istifadə edir, bu da çağırışçıların çərçivələri gəliş ardıcıllığı ilə oxumasına imkan verir. Dekodlama uğursuz olduqda çağırışçının kursoru irəliləmir.
- Status kodları uğuru, axın girişini, axın sonunu, biznes xətasını, yoxlama kodunu, autentifikasiya olunmamışlığı, icazəsizliyi, sürət limitinin aşılmasını, funksiyanın tapılmamasını, etibarsız girişi, partiya limitinin aşılmasını, daxili xətanı və aralıq proqram xətasını əhatə edir.
- Xata modeli çərçivə statusunu güclü tipləndirilmiş biznes xətalarından ayırır. Biznes xətaları `?` ilə avtomatik çevrilə bilər; status kodları təkbaşına qaytarıla və ya kodlaşdırılmış məlumat bloku daşıya bilər. Eksktraktorlar tərəfindən qaytarılan statuslar da istənilən biznes xətası tipinə çevrilə bilər.
- Eyni partiyada eyni anda alt çağırışlar sorgu kontekstini paylaşır. Xüsusi ekstraktorlar tipə görə keşlənir: bir neçə alt çağırış eyni anda eyni tipi çıxaranda, `from_ctx` yalnız bir dəfə işləyir, qalanları nəticəni yenidən istifadə etmək üçün gözləyir. Nəticəsizliklər də paylaşılır; çıxarma tapşırığı ləğv edildikdə gözləyənlər sonsuzluğa qədər asılı qalmaq əvəzinə xətanı alırlar.
- `Ctx::attr` middleware tərəfindən quraşdırılan sorgu atributlarını açıq edir, beləliklə xarici `Extract` tətbiqləri onları oxuya bilər, kernelin hər hansı biznes sahələri haqqında məlumatlı olmasına ehtiyac qalmır. Cihaz çərəzləri, yoxlama kodları və etibarlı müştəri IP-ləri müvafiq olaraq [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) və [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) tərəfindən təmin edilir.
- Başlıq-yazma maneəsi kompilyasiya zamanı imzaya görə işarələnir: partiyada başlıq yazan çağırışlar yoxdursa, cavab başlıqları dərhal göndərilir. Əgər varsa, bütün alt çağırışlar əvvəlcə eyni anda icra olunur, adi çağırışlardan gələn nəticə çərçivələri saxlanılır və son başlıq yazan çağırış tamamlandıqda, başlıqlar birləşdirilərək bir anda buraxılır. Maneə çağırış göndərən tərəfin `Drop` metodu ilə həll olunur, ona görə də başlıq yazan çağırış panik etsə və ya ləğv edilsə belə, başlıqlar yenə də buraxılır.
- Çağırış sonlanma çərçivəsindən sonra bağlanır; sonrakı təkrar göndərişlər nəzərə alınmır.
- Server tərəfli axın interfeysi `StreamTx` vasitəsilə girişləri davamlı göndərir; müştəri bağlantını kəsib əsas kanalı bağladıqda, göndəriş dərhal xəta qaytarır və biznes tapşırığının çıxış etməsinə imkan verir.
- Bütün vəziyyət `Rc`, `Cell` və `RefCell` istifadə edir; çəpər-çəpər kilidlər, atomik əməliyyatlar və qutulanmış gələcəklər tətbiq edilmir.

## İstifadə

Aşağıdakı nümunə `examples/rpc.rs` faylına uyğundur.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Dispetçeri nümayiş etdirir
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

// Giriş etmiş istifadəçini hər partiyada bir dəfə çıxarır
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

// Biznes səhvlərini nümayiş etdirir
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Biznes funksiyası: `?` extractor statusunu `Result<_, BizErr>`-ə ötürür
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// UTF-8 parametrini geri qaytarır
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

`Extract::from_ctx` kretanın `Result`-unu qaytarır; `Ctx::extract` isə `StatusErr` qaytarır. Hər iki çevirmə biznes funksiyasına `?` vasitəsilə səhvləri birbaşa ötürməyə imkan verir – nəticə `Result<T>` və ya `Result<T, BizErr>` olsun.

## İnterfeyslər

- `RpcHandler`: `writes_head` və `call`; yaradılan kod hər funksiya qrupu üçün dispersanı həyata keçirir.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; `Handler`-i həyata keçirir və əlavə middleware qatları ilə birbaşa `Router::put`-a quraşdırıla bilər.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` və `Ext`: xüsusi extractorlar üçün müqavilə və biznes funksiyaları üçün sarğı tipi.
- `SetHeader`: cavab başlıqlarını əlavə edir və status kodunu əvəz edir. `SetCookie`: cookie əlavə edir.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, `StreamItem` çərçivəsini göndərir.
- `State`, `ApiErr`, `StatusErr`, `Result`: status kodları, səhv daşıyıcıları, extractor statusu və nəticə aliasları.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` və `decode_frame_li`: cavab çərçivəsinin kodlaşdırılması/dekodlaşdırılması; `FrameRef` mənbə buferini sıfır kopyalama ilə borc alır.
- `CallLi` və `RpcCfg`: zəng sayı, uzunluq və xam sorğu gövdəsi ölçüsü üzrə limitləri olan sorğu partiyası.
