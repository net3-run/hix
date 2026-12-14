# hio_api_core

hio tek çekirdek çalışma zamanı ve [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) akışlı toplu işleme RPC çekirdeği; [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) üzerine inşa edilmiştir.

Tek bir PUT isteği, icode ile kodlanmış bir dizi çağrı taşır. Sunucu, bağlantıyı kabul eden çekirdekte tüm alt çağrıları eşzamanlı yürütür ve sonuçları tamamlanma sırasına göre açık çerçeveli yanıt akışına yazar; tek bir çağrı da sürekli veri gönderebilir. Toplu işlemin içinde yanıt başlığı yazan bir çağrı bulunursa, yanıt başlığı son başlık yazma çağrısı bitene kadar bekletilip tek seferde gönderilir.

## Temel özellikler

- İstek gövdesi `CallLi` biçimindedir; paralel listeler çağrı sıra numarası, fonksiyon numarası ve icode ile kodlanmış girdi parametrelerini ayrı ayrı belirtir. Çözümlemede uzunlukların tutarlılığı, çağrı sıra numaralarının 0 olmaması ve tekrarlamaması, toplu işlem sayısı ile bayt üst sınırı doğrulanır; bu sınırları aşan istek gövdeleri, sütunlu çözümlemede bellek tahsisi yapılmadan önce reddedilir.
- Yanıt akışı, HTTP parçalı gövde içinde `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` biçiminde açık çerçeveler kullanır. Çağrı sıra numaraları 1'den başlar; 0, toplu işlem düzeyindeki protokol hataları için saklı tutulur. Ayrıştırma, aktarım katmanının paket sınırlarına bağlı değildir. Değişken uzunluklu tamsayılar kompakt LEB128 ile kodlanır; tamsayı genişliğini aşan veya gereksiz bayt içeren en kısa olmayan kodlamalar protokol hatası olarak reddedilir.
- Çerçeve ayrıştırması, yükü kopyalamadan doğrudan yanıt arabelleğini kullanır; çağıran taraf çerçeveleri geldikleri sırayla tek tek okuyabilir. Çözümleme başarısız olduğunda çağıran tarafın imleci değiştirilmez.
- Durum kodları; başarı, akış öğesi, akış sonu, iş hatası, doğrulama kodu, oturum açılmamış, yetkisiz, hız sınırlaması, fonksiyon bulunamadı, girdi hatası, toplu işlem sınırı aşımı, dahili hata ve ara katman hatasını kapsar.
- Hata modeli, çerçeve durumlarını güçlü tipli iş hatalarından ayırır. İş hataları `?` ile otomatik dönüştürülebilir; durum kodları tek başına döndürülebilir veya kodlanmış bir yük taşıyabilir. Çıkarıcının döndürdüğü durumlar da herhangi bir iş hatası türüne dönüştürülebilir.
- Aynı toplu işlemin eşzamanlı alt çağrıları istek bağlamını paylaşır. Özel çıkarıcılar türe göre önbelleğe alınır; birden fazla alt çağrı aynı türü aynı anda çıkarmaya çalıştığında `from_ctx` yalnızca bir kez yürütülür, diğerleri bekleyerek sonucu yeniden kullanır. Hatalarda da aynı yeniden kullanma geçerlidir; çıkarma görevi iptal edildiğinde bekleyenler sonsuza dek askıda kalmak yerine bir hata alır.
- `Ctx::attr`, ara katmanların bağladığı istek niteliklerini dışarıya açar; harici `Extract` uygulamaları bu nitelikleri okumak için kullanır, çekirdeğin herhangi bir iş alanını bilmesi gerekmez. Cihaz çerezleri, doğrulama kodları ve güvenilir istemci IP'leri sırasıyla [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) ve [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) bileşenlerinde bulunur.
- Başlık yazma bariyeri, derleme zamanı imzasıyla belirlenir: toplu işlemde başlık yazan çağrı yoksa yanıt başlığı hemen gönderilir; başlık yazan çağrı varsa önce tüm alt çağrılar eşzamanlı yürütülür, normal çağrıların sonuç çerçeveleri geçici olarak saklanır ve son başlık yazma çağrısı bittiğinde yanıt başlıkları birleştirilip tek seferde serbest bırakılır. Bariyer, çağrı göndericisinin `Drop` işleminde tamamlanır; başlık yazma çağrısı panic verirse veya iptal edilirse bile yanıt başlığı yine de gönderilir.
- Çağrı, sonlandırma çerçevesinden sonra kapatılır; sonraki tekrarlı gönderimler yoksayılır.
- Sunucu tarafı akış arayüzü, `StreamTx` üzerinden öğeleri sürekli olarak gönderir; istemci bağlantıyı kopardığında alttaki kanal kapanır, gönderme derhal hata döndürür ve iş görevi sonlandırılabilir.
- Tüm durumlar `Rc`, `Cell` ve `RefCell` ile yönetilir; çekirdekler arası kilit, atomik işlemler veya kutulanmış future kullanılmaz.

## Kullanım

Aşağıdaki örnek `examples/rpc.rs` dosyasına karşılık gelir.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Dağıtıcı demosu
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

// Her toplu işlemde oturum açmış kullanıcıyı bir kez çıkar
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

// İş hatası demosu
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// İş fonksiyonu: `?`, çıkarıcı durumunu `Result<_, BizErr>` içine şeffaf aktarır
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Bir UTF-8 parametresini yankıla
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

`Extract::from_ctx`, crate'in `Result` türünü döndürürken `Ctx::extract`, `StatusErr` döndürür. Bu iki dönüşüm, iş fonksiyonlarının `Result<T>` ya da `Result<T, BizErr>` döndürmesinden bağımsız olarak `?` ile şeffaf aktarım yapmasına olanak tanır.

## Arayüzler

- `RpcHandler`: `writes_head` ve `call`; her fonksiyon grubunun dağıtımı oluşturulan kod tarafından gerçekleştirilir.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; `Handler` uygulayarak doğrudan `Router::put` üzerine bağlanır, üzerine ek ara katmanlar eklenebilir.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` ve `Ext`: özel çıkarıcı sözleşmesi ve iş fonksiyonları için sarmalayıcı türler.
- `SetHeader`: yanıt başlığı ekler ve durum kodunu değiştirir. `SetCookie`: çerez ekler.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, bir `StreamItem` çerçevesi gönderir.
- `State`, `ApiErr`, `StatusErr`, `Result`: durum kodları, hata kapsayıcıları, çıkarıcı durumu ve sonuç takma adları.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` ve `decode_frame_li`: yanıt çerçevelerinin kodlanması ve çözülmesi; `FrameRef`, kaynak arabelleği sıfır kopyalama ile kullanır.
- `CallLi` ve `RpcCfg`: istek toplu işlemleri ile adet, uzunluk ve orijinal istek gövdesi üst sınırları.
