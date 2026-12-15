# hio_api_core

I ndërtuar mbi runtime-in me një bërthamë të vetëm hio dhe mbi kernelin RPC me grumbullim rrjedhës nga [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), mbi [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Një kërkesë e vetme PUT mbart një grumbull thirrjesh të koduara me icode. Serveri i ekzekuton njëkohësisht të gjitha nënthirrjet në bërthamën që pranoi lidhjen dhe i shkruan rezultatet në një rrjedhë përgjigjesh me kornizë të qartë, sipas rendit të përfundimit; thirrjet individuale mund të dërgojnë gjithashtu të dhëna në mënyrë të vazhdueshme. Kur grumbulli përmban thirrje që shkruajnë kryefaqet e përgjigjes, këto kryefaqe mbahen derisa të përfundojë thirrja e fundit që shkruan kryefaqe, pastaj dërgohen së bashku.

## Veçoritë kryesore

- Pjesa e trupit të kërkesës është `CallLi`; listat paralele përmbajnë përkatësisht numrin e rendit të thirrjes, ID-në e funksionit dhe argumentet hyrëse të koduara me icode; gjatë dekodimit, kontrollohet që gjatësitë e tyre të përputhen, numrat e rendit të thirrjeve të jenë jzero dhe unikë, si dhe të respektohen numri i thirrjeve në grumbull dhe kufiri i baitëve; një trup kërkesie që e tejkalon kufirin refuzohet përpara se dekodimi kolonar të alokojë memorie.
- Rrjedha e përgjigjeve përdor kornizim të qartë brenda trupit të ndarë në pjesë të HTTP-së: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; numrat e rendit të thirrjeve fillojnë nga 1, ndërsa 0 rezervohet për gabimet protokolluese në nivelin e grumbullit; analizimi nuk varet nga kufijtë e paketave të shtresës së transportit; numrat e plotë me gjatësi të ndryshueshme përdorin LEB128 kompakt, ndërsa kodimet jo minimale që e tejkalojnë gjerësinë e numrit të plotë ose përdorin baitë të tepërta refuzohen si gabime protokolluese.
- Analizimi i kornizave përdor drejtpërdrejt tamponin e përgjigjes pa kopjuar ngarkesat, duke u mundësuar thirrësve t'ia lexojnë kornizat sipas rendit të mbërritjes. Në rast dështimi të dekodimit, treguesi i thirrësit nuk zhvendoset përpara.
- Kodat e statusit mbulojnë suksesin, hyrjen në rrjedhë, fundin e rrjedhës, gabimin biznesor, kodin e verifikimit, pa autentifikim, pa autorizim, kufizim të shpejtësisë, funksion të pa gjendur, hyrje të pavlefshme, tejkalim të kufirit të grumbullit, gabim të brendshëm dhe gabim të ndërmjetësit.
- Modeli i gabimeve i dallon statuset e kuadrit nga gabimet biznesore me tipa të fortë. Gabimet biznesore mund të konvertohen automatikisht me `?`; kodet e statusit mund të kthehen të vetme ose të mbartin një ngarkesë të koduar. Statusi i kthyer nga ekstraktorët mund të konvertohet gjithashtu në çdo lloj gabimi biznesor.
- Thirrjet nënore konkurrente brenda të njëjtit batch ndajnë kontekstin e kërkesës. Ekstraktorët e personalizuar mbahen në keshë sipas tipit: kur shumë thirrje nënore nxjerrin njëkohësisht të njëjtin tip, `from_ctx` ekzekutohet vetëm një herë dhe të tjerat presin për të ripërdorur rezultatin. Dështimet gjithashtu ndahen; nëse detyra e nxjerrjes anulohet, pritësit marrin gabimin në vend që të mbeten të bllokuar pafundësisht.
- `Ctx::attr` zbulon atributet e kërkesës të montuara nga middleware-ja, kështu që implementimet e jashtme të `Extract` mund t'i lexojnë ato pa u nevojitur që kerneli të dijë për ndonjë fushë biznesi. Cookie-t e pajisjes, kodet e verifikimit dhe IP-të e besuara të klientit sigurohen përkatësisht nga [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) dhe [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Barriera e shkrimit të kokave shënohet në kohën e kompilimit sipas nënshkrimit: nëse batch-i nuk përmban asnjë thirrje që shkruan koka, kokat e përgjigjes dërgohen menjëherë. Nëse ka, fillimisht të gjitha thirrjet nënore ekzekutohen konkurrentisht, kuadrat e rezultateve nga thirrjet e zakonshme mbahen, dhe kur përfundon thirrja e fundit që shkruan koka, kokat bashkohen dhe lirohen në një hap të vetëm. Barriera zgjidhet me `Drop`-in e dërguesit të thirrjes, prandaj kokat lirohen edhe nëse një thirrje që shkruan koka pëson panic ose anulohet.
- Një thirrje mbyllet pas kuadrit të saj të përfundimit; dërgesat e dyfishta pasuese shpërfillen.
- Interfacci i rrjedhës në anën e serverit dërgon vazhdimisht hyrje përmes `StreamTx`; kur një klient shkëputet dhe mbyll kanalin bazë, dërgesa kthen menjëherë një gabim, duke i lejuar detyrën e biznesit të dalë.
- Të gjitha gjendjet përdorin `Rc`, `Cell` dhe `RefCell`; nuk futen as kyçje ndërbërthame, as operacione atomike, as futures të mbështjella në kuti.

## Përdorimi

Shembulli më poshtë përkon me `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstron dispeçerit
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

// Nxjerr përdoruesin e regjistruar një herë për çdo grup
strukturë AuthUser {
  emri: String,
}

implementim Extract për AuthUser {
  asinkron funksion from_ctx(ctx: &Ctx) -> Result<Self> {
    le disa emri = ctx.header("x-user") else {
      kthe Err(State::NeedSignin.into());
    };
    Ok(Self {
      emri: name.to_owned(),
    })
  }
}

// Demonstron gabime biznesi
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Funksion biznesi: `?` përcjell statusin e ekstraktorit në `Result<_, BizErr>`
asinkron funksion profile(ctx: &Ctx) -> Result<String, BizErr> {
  le user = ctx.extract::<AuthUser>().await?;
  nëse user.name.is_empty() {
    kthe Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Përcjell përsëri një parametër UTF-8
funksion echo(arg: &[u8]) -> Result<String> {
  Ok(from_utf8(arg).unwrap_or_default().to_owned())
}

funksion main() -> hio::IoResult<()> {
  le rt = Runtime::new()?;
  rt.block_on(async {
    le app = Router::new().put("/rpc", RpcService::new(Api));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

`Extract::from_ctx` kthen `Result`-in e kretit; `Ctx::extract` kthen `StatusErr`. Të dyja konvertimet lejnë që një funksion biznesi të përdorë `?` për të përcjellë gabimet drejtpërdrejt, pavarësisht nëse kthen `Result<T>` ose `Result<T, BizErr>.`

## Ndërfaqe

- `RpcHandler`: `writes_head` dhe `call`; kodi i gjeneruar implementon shpërndarjen për çdo grup funksionesh.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementon `Handler` dhe mund të vendoset drejtpërdrejt në `Router::put` me shtresa shtesë middleware të vendosura sipër.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` dhe `Ext`: kontrata për ekstraktorët e personalizuar dhe një lloj mbështjellës për funksionet e biznesit.
- `SetHeader`: shton kryesat e përgjigjes dhe ndryshon kodin e statusit. `SetCookie`: shton një cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, i cili dërgon një kornizë `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: kode statusi, mbajtës gabimesh, statusi i ekstraktorit dhe aliasët e rezultateve.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, dhe `decode_frame_li`: kodimi/dekodimi i kornizave të përgjigjes, ku `FrameRef` huazon buferin burim pa kopjim.
- `CallLi` dhe `RpcCfg`: grup kërkesash me kufizime në numrin e thirrjeve, gjatësi dhe madhësinë e trupit të kërkesës së papërpunuar.
