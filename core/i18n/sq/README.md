# hio_api_core

Kerneli RPC me përpunim në grupe dhe rrjedhë, bazuar në runtime-in me një bërthamë hio dhe [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), i ndërtuar mbi [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Një kërkesë e vetme PUT mbart një grup thirrjesh të koduara me icode. Hapja e serverit i ekzekuton njëkohësisht të gjitha nënthirrjet në bërthamën që pranon lidhjen dhe i shkruan rezultatet në rrjedhën e p

## Karakteristikat kryesore

- Trupi i kërkesës është `CallLi`; listat paralele japin përkatësisht numrin e thirrjes, numrin e funksionit dhe parametrin hyrës me kodim icode. Gjatë dekodimit kontrollohet konformiteti i gjatësive, që numri i thirrjes të jetë i ndryshëm nga 0 dhe i përsëritur, si dhe kufiri i numrit të grupeve dhe i byte-ve; trupat e kërkesave që tejkalojnë kufizin refuzohen përpara se të alokohet memoria gjatë dekodimit kolonal.
- Fluksi i përgjigjes përdor kuadra të shpifur qartë `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` brenda trupit të blloqeve HTTP; numri i thirrjes fillon nga 1, ndërsa 0 rezervohet për gabimet protokolluese në nivel grupi; analiza nuk varet nga kufijtë e ndarjes së paketave në shtresën e transportit; numrat e plotë me gjatësi të ndryshme përdorin LEB128 të kompaktë, ndërsa kodimet jo-minimale që tejkalojnë gjerësinë e numrit të plotë ose përdorin byte shtesë refuzohen si gabime protokolluese.
- Dekodimi i kuadrove huazon direkt tamponin e përgjigjes pa kopjuar ngarkesën; thirrësi mund t'i lexojë kuadrot një nga një sipas rendit të mbërritjes; kur dekodimi dështon, kursori i thirrësit nuk lëviz.
- Kodat e gjendjes mbulojnë suksesin, hyrjet fluksuese, përfundimin e fluksit, gabimet e biznesit, kodin e verifikimit, mungesën e hyrjes, mungesën e lejeve, kufizimin e ritmit, mungesën e funksionit, gabimin e parametrave hyrës, tejkalimin e kufirit të grupit, gabimin e brendshëm dhe gabimin e middleware-t.
- Modeli i gabimeve ndan gjendjet e framework-ut nga gabimet e biznesit me tipe të forta; gabimet e biznesit mund të konvertohen automatikisht me `?`, kodi i gjendjes mund të kthehet i pa mbështjellë ose të mbartë një ngarkesë të koduar, dhe gjendja e kthyer nga ekstraktori mund të konvertohet në çdo lloj gabimi të biznesit.
- Thirrjet nën-dalë konkurrente të të njëjtit grup ndajnë kontekstin e kërkesës. Ekstraktorët e personalizuar ruhen me cache sipas tipit; kur shumë thirrje nën-dalë nxjerrin njëkohësisht të njëjtin tip, `from_ctx` ekzekutohet vetëm një herë, ndërsa të tjerat presin dhe ripërdorin rezultatin; dështimi poashtu ripërdoret, dhe kur detyra e ekstraktimit anulohet, pritësit marrin një gabim në vend që të mbeten të pezulluar përgjithmonë.
- `Ctx::attr` zbulon atributet e kërkesës të ngjitur nga middleware-t; implementimet e jashtme të `Extract` i lexojnë ato, ndërsa bërthama nuk ka nevojë të njohë asnjë fushë të biznesit. Cookie-t e pajisjes, kodi i verifikimit dhe IP e klientit të besueshëm gjenden përkatësisht në [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) dhe [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Barriera e kokave shënohet sipas nënshkrimit në kohën e kompilimit: kur grupi nuk përmban thirrje që shkruajnë kokë, koka e përgjigjes dërgohet menjëherë; kur përmban thirrje që shkruajnë kokë, fillimisht ekzekutohen konkurrentisht të gjitha thirrjet nën-dalë, kuadrat e rezultateve të thirrjeve të zakonshme ruhen përkohësisht, dhe kur përfundon thirrja e fundit që shkruan kokë, kokat e përgjigjes bashkohen dhe dërgohen njëherësh. Barriera përmbyllet nga `Drop` i dërguesit të thirrjeve; koka e përgjigjes dërgohet edhe kur thirrja që shkruan kokë pëson panic ose anulohet.
- Thirrja mbyllet pas kuadrit përfundimtar; dërgimet e mëvonshme të përsëritura shpërfillen.
- Interfasi fluksues i serverit dërgon vazhdimisht hyrje përmes `StreamTx`; kur ndërprerja e klientit mbyll kanalin bazë, dërgimi kthen menjëherë një gabim dhe detyra e biznesit mund të dalë.
- Të gjitha gjendjet përdorin `Rc`, `Cell` dhe `RefCell`, pa futur kyçje ndërbërthamore, operacione atomike apo future të mbështjellë.

## Përdorimi

Shembujt e mëposhtëm i përgjigjen `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstrim i shpërndarësit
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

// Nxjerr përdoruesin e hyrë një herë për çdo grup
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

// Demonstrim i gabimeve të biznesit
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Funksion i biznesit: `?` e përcjell gjendjen e ekstraktorit drejt `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Kthen një parametr UTF-8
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

`Extract::from_ctx` kthen `Result`-in e crate-it, ndërsa `Ctx::extract` kthen `StatusErr`; konversionet në këto dy vende i lejojnë funksionet e biznesit, pavarësisht nëse kthejnë `Result<T>` apo `Result<T, BizErr>`, t'i përcjellin drejtpërdrejt rezultatet me `?`.

## Interfaset

- `RpcHandler`: `writes_head` dhe `call`; kodi i gjeneruar implementon shpërndarjen për çdo grup funksionesh.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementon `Handler` dhe mund të ngjitet drejtpërdrejt në `Router::put`, duke lejuar shtimin e mëtejshëm të shtresave të middleware-t.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` dhe `Ext`: kontrata për ekstraktorët e personalizuar dhe tipi mbështjellës për funksionet e biznesit.
- `SetHeader`: shton koka përgjigjeje dhe zëvendëson kodin e gjendjes. `SetCookie`: shton Cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, dërgon kuadrot `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: kodet e gjendjes, mbajtësit e gabimeve, gjendjet e ekstraktorëve dhe aliasët e rezultateve.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` dhe `decode_frame_li`: kodimi dhe dekodimi i kuadrove të përgjigjes; `FrameRef` huazon tamponin burim pa kopjim.
- `CallLi` dhe `RpcCfg`: grupi i kërkesave, numri, gjatësia dhe kufiri i maksimumit të trupit origjinal të kërkesës.
