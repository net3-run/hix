# hio_api_core

hio tek çekirdekli çalışma zamanı ve [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) kaynaklı akış toplu RPC çekirdeği üzerine, [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) tabanında inşa edilmiştir.

Tek bir PUT isteği, icode kodlanmış çağrıların bir toplu grubunu taşır. Sunucu, tüm alt çağrıları bağlantıyı kabul eden çekirdekte eşzamanlı olarak çalıştırır ve sonuçları tamamlanma sırasına göre açıkça çerçevelenmiş bir yanıt akışına yazar; bireysel çağrılar ayrıca sürekli veri gönderebilir. Toplu grupta yanıt başlıklarını yazan çağrıların bulunması durumunda, başlıklar son başlık-yazan çağrı tamamlanana kadar bekletilir, ardından birlikte gönderilir.

## Öne Çıkan Özellikler

- İstek gövdesi `CallLi`'dir; paralel listeler sırasıyla çağrı sıra numarasını, işlev kimliğini ve icode kodlanmış girdi argümanlarını sağlar; çözümleme sırasında bu listelerin uzunluklarının eşleştiği, çağrı sıra numaralarının sıfırdan farklı ve benzersiz olduğu, toplu sayı ve bayt sınırına uyulduğu doğrulanır; sınırı aşan bir istek gövdesi, sütunsal çözümleme bellek ayırmadan önce reddedilir.
- Yanıt akışı, HTTP parçalı gövde içinde açık çerçeveleme kullanır: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; çağrı sıra numaraları 1'den başlar, 0 toplu düzeyde protokol hataları için ayrılmıştır; çözümleme, taşıma katmanı paket sınırlarına bağımlı değildir; değişken uzunluklu tamsayılar kompakt LEB128 kullanır ve tamsayı genişliğini aşan veya gereksiz baytlar içeren asgari olmayan kodlamalar, protokol hatası olarak reddedilir.
- Çerçeve çözümleme, yükleri kopyalamadan yanıt tamponunu doğrudan ödünç alarak çağıranların çerçeveleri geliş sırasına göre okumasına olanak tanır. Bir çözümleme hatası durumunda çağıranın imleci ileriye taşınmaz.
- Durum kodları; başarı, akış girişi, akış sonu, iş hatası, doğrulama kodu, kimlik doğrulanmamış, yetkisiz, hız sınırı aşılmış, işlev bulunamadı, geçersiz girdi, toplu sınır aşıldı, iç hata ve orta katman hatası durumlarını kapsar.
- Hata modeli, çerçeve durumunu güçlü tiplemiş iş hatalarından ayırt eder. İş hataları `?` ile otomatik olarak dönüştürülebilir; durum kodları tek başına veya kodlanmış bir yük taşıyarak döndürülebilir. Çekiciler tarafından döndürülen durumlar da herhangi bir iş hata türüne dönüştürülebilir.
- Aynı parti içindeki eşzamanlı alt çağrılar istek bağlamını paylaşır. Özel çıkarıcılar tipte önbelleğe alınır: birden fazla alt çağrı aynı tipi eşzamanlı olarak çıkarırken `from_ctx` yalnızca bir kez çalışır, diğerleri sonucu yeniden kullanmak için bekler. Hatalar da aynı şekilde paylaşılmaktadır; çıkarma görevi iptal edilirse bekleyenler sonsuza kadar takılmak yerine hatayı alır.
- `Ctx::attr`, ara katmanlar tarafından bağlanan istek özniteliklerini açığa çıkar; böylece dış `Extract` uygulamaları bunları okuyabilir, çekirdeğin herhangi bir işletme alanı hakkında bilgi edinmesine gerek kalmaz. Cihaz çerezleri, doğrulama kodları ve güvenilir istemci IP'leri sırasıyla [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) ve [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) tarafından sağlanır.
- Başlık-yazma bariyeri derleme zamanında imza ile işaretlenir: partiye başlık yazan çağrılar içermediğinde yanıt başlıkları derhal gönderilir. İçeriyorsa, önce tüm alt çağrılar eşzamanlı olarak çalıştırılır, sıradan çağrılardan gelen sonuç çerçeveleri tutulur ve son başlık-yazan çağrı tamamlandığında başlıklar birleştirilip tek seferde serbest bırakılır. Bariyer, çağrı göndericisinin `Drop`'u ile çözümlenir; bu nedenle bir başlık-yazan çağrı panik yaparsa ya da iptal edilirse bile başlıklar hâlâ serbest bırakılır.
- Bir çağrı, sonlanma çerçevesinden sonra kapatılır; sonraki yinelenen gönderimler yoksayılır.
- Sunucu tarafındaki akış arayüzü, girdileri `StreamTx` aracılığıyla sürekli olarak gönderir; bir istemci bağlantısını kestiğinde altta yatan kanal kapatılır, gönderim derhal hata döndürür ve işletme görevinin sonlandırılmasına olanak tanır.
- Tüm durum; `Rc`, `Cell` ve `RefCell` kullanır; çekirdekler arası kilitler, atomik işlemler veya kutulu future'lar getirilmez.

## Kullanım

Aşağıdaki örnek, `examples/rpc.rs` dosyasıyla eşleşmektedir.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Dağıtıcıyı gösterir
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

// Her bir yığın için giriş yapmış kullanıcıyı bir kez çıkarır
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

// İş hatalarını gösterir
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// İşlev: `?` operatörü, çıkarıcı durumunu `Result<_, BizErr>`'e iletir
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// UTF-8 parametresini geri yansıtır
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

`Extract::from_ctx` kütüphanenin `Result`'ını döndürür; `Ctx::extract` ise `StatusErr` döndürür. Her iki dönüşüm de bir işlevin `?` operatörünü kullanarak hataları doğrudan iletmesine olanak tanır, ister `Result<T>` ister `Result<T, BizErr>` dönsün.

## Arayüzler

- `RpcHandler`: `writes_head` ve `call`; oluşturulan kod her bir işlev grubu için dağıtım uygular.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; `Handler`'ı uygular ve ek ara katmanlarla birlikte `Router::put` üzerinde doğrudan monte edilebilir.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` ve `Ext`: özel çıkarıcılar için sözleşme ve işlevler için bir sarmalayıcı tür.
- `SetHeader`: yanıt başlıklarını ekler ve durum kodunu değiştirir. `SetCookie`: bir çerez ekler.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, bir `StreamItem` çerçevesi gönderir.
- `State`, `ApiErr`, `StatusErr`, `Result`: durum kodları, hata taşıyıcıları, çıkarıcı durumu ve sonuç takma adları.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` ve `decode_frame_li`: yanıt çerçevesi kodlama/çözme işlemleri; `FrameRef` kaynak tamponu sıfır kopyalama ile ödünç alır.
- `CallLi` ve `RpcCfg`: çağrı sayısı, uzunluk ve ham istek gövdesi boyutu sınırlarıyla istek yığını.
