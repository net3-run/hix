# hio_api_core

Li ser runtime-a yek-koorî ya hio û kernela RPC-ya batch-î ya herikbar a ji [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), li ser [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv), hatiye avakirin.

Daxwaza PUT-ê yekane batchek ji bangên bi icode-ê kodkirî dihewîne. Server hemû subbangan bi awayekî hevdem li ser kooriya ku girêdanê qebûl kiriye pêk tîne û encaman bi rêza temamkirinê di herikîna bersivê ya bi awayekî eşkere çarçovekirî de dinivîse; bangên takekesî jî dikarin bi berdewamî daneyan bişînin. Dema batch bangên ku sernivîsên bersivê dinivîsin dihewîne, sernivîs heta ku bangê dawî yê sernivîs-nivîsînê biqedîne tên parastin, paşê bi hev tên şandin.

## Taybetmendiyên Sereke

- Laşê daxwazê `CallLi` ye; lîsteyên paralel bi rêzê hejmarê rêza bangê, nasnameya fonksiyonê û argumanên têketinê yên bi icode-ê kodkirî peyda dikin; di dema dekodkirinê de, tê piştrastkirin ku dirêjîyên wan li hev tên, hejmarên rêza bangê ne-sifir û yekta ne, û hejmara batchê û sînorê bytean tên rêzgirtin; laşê daxwazê ku ji sînorê derbas dibe, berî ku dekodkirina stûnî bîranînê veqetîne, tê redkirin.
- Herikîna bersivê di nav laşê chunkkirî yê HTTP-ê de çarçovekirineke eşkere bi kar tîne: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; hejmarên rêza bangê ji 1 dest pê dikin, 0 ji bo xeletiyên protokola asta batchê hatiye veqetandin; şîrovekirin bi sînorên pakêtên qata veguhastinê ve girêdayî nîne; hejmarên tam ên dirêjî-guherbar LEB128-a kompakt bi kar tînin, û kodkirinên ne-minîmal ku firehiya hejmarê derbas dikin an byteyên zêde bi kar tînin wek xeletiyên protokolê tên redkirin.
- Şîrovekirina çarçoveyê bîra bersivê rasterast bi kar tîne bêyî kopîkirina payloadan, ku dihêle bangker çarçoveyan li gorî rêza hatina wan bixwînin. Di dema têkçûna dekodkirinê de, nîşanderê bangker neyê pêşxistin.
- Kodên rewşê serkeftin, ketina herikînê, dawiya herikînê, xeletiya bazirganî, koda piştrastkirinê, ne-tescîlkirî, ne-destûrdar, bi rêjê sînorkirî, fonksiyon nehat dîtin, têketina nebaş, sînorê batchê derbas bû, xeletiya hundirîn û xeletiya navberkar dihewînin.
- Modela xeletiyê di navbera rewşa çarçoveyê û xeletiyên bazirganî yên bi awayekî xurt curekirî de cudahiyê çêdike. Xeletiyên bazirganî dikarin bi `?` bi awayekî xweber bên veguherandin; kodên rewşê dikarin bêyî tiştekî bên vegerandin an payloadeke kodkirî bi xwe re hilgirin. Rewşa ku ji aliyê ekstraktorên ve tê vegerandin jî dikare bê veguherandin bo her cureyeke xeletiya bazirganî.
- Subbanghênên hevdem di heman batchê de konteksta daxwazê bi hev re parve dikin. Ekstraktorên xwerû li gorî cureyê tên cachekirin: dema ku çend subbanghên bi awayekî hevdem heman cureyê derdixin, `from_ctx` tenê carekê tê xebitandin û yên din li bendê dimînin da ku encamê ji nû ve bi kar bînin. Şaşî jî bi heman awayî tên parvekirin; eger karê derxistinê were betalkirin, kesên li bendê şaşiyê werdigirin, ne ku bêdawî li bendê bimînin.
- `Ctx::attr` taybetmendiyên daxwazê yên ji aliyê middleware ve hatine montêkirin eşkere dike, ji ber vê yekê pêkanînên derveyî yên `Extract` dikarin wan bixwînin bêyî ku kernelê hewce be qala qadên karsaziyê bike. Cookieyên amûrê, kodên piştrastkirinê û IPyên xerîdarên pêbawer bi rêzê ji aliyê [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) û [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) ve tên peyda kirin.
- Rahêna nivîsandina headerê di dema kompîlasyonê de bi îmzê tê nîşankirin: eger batchê tu bangên ku header dinivîsin nîne, headerên bersivê yekser tên şandin. Eger hebin, pêşî hemû subbanghên bi awayekî hevdem tên xebitandin, çarçoveyên encamê yên bangên asayî tên ragirtin, û dema ku bangê dawî ya ku header dinivîse biqedîne, header tên yekxistin û di yek gavê de tên berdan. Rahên bi `Drop`a şandera bangê tê çareserkirin, ji ber vê yekê header hîn jî tên berdan, heta eger bangek ku header dinivîse panic bike an were betalkirin.
- Bang piştî çarçoveya dawîyê tê girtin; şandinên dubare yên paşê tên paşguhkirin.
- Navgîna herikîna aliyê serverê bi berdewamî entryan bi rêya `StreamTx` dişîne; dema ku qutbûna xerîdar kanalê bingehîn digire, şandin yekser şaşiyê vedigere, ku dihêle karê karsaziyê derkeve.
- Hemû rewş `Rc`, `Cell` û `RefCell` bi kar tînin; tu kilîdkirina di navbera coreyan de, operasyonên atomî an jî futûreyên di qutiyê de nayên zêdekirin.

## Bikaranîn

Mînakê li jêr bi `examples/rpc.rs` re li hev tê.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Nîşandana dispatcherê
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

// Bikarhênerê têketî carekê di her batchê de derdixe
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

// Nîşandana xeletiyên bazirganî
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Fonksiyona bazirganî: `?` rewşa extractorê ber bi `Result<_, BizErr>` ve belav dike
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Parametreke UTF-8 wekî bextaasîn vedigere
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

`Extract::from_ctx` `Result`-a crateyê vedigere; `Ctx::extract` `StatusErr` vedigere. Her du veguherandin jî dihêlin ku fonksiyoneke bazirganî `?` bikar bîne da ku xeletiyên rasterast belav bike, çi `Result<T>` û çi `Result<T, BizErr>` vedigere.

## Navrûyî

- `RpcHandler`: `writes_head` û `call`; koda hilberandî ji bo her koma fonksiyonan dispatchê pêk tîne.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; `Handler` pêk tîne û dikare rasterast li ser `Router::put` bê danîn, bi qatên middlewareyên zêde li ser hev.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` û `Ext`: peyman ji bo extractorên kesane û cureyekî wrapperê ji bo fonksiyonên bazirganî.
- `SetHeader`: sernavên bersivê zêde dike û koda rewşê diguherîne. `SetCookie`: cookieyekê zêde dike.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, ku frameyek `StreamItem` dişîne.
- `State`, `ApiErr`, `StatusErr`, `Result`: kodên rewşê, hilgirên xeletiyê, rewşa extractorê û navên alternatîf ên encaman.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, û `decode_frame_li`: kodkirin û vekodkirina frameyên bersivê, ku `FrameRef` bîfereya çavkanî bêyî kopiyekê deyn dike.
- `CallLi` û `RpcCfg`: batcha daxwazan bi sînorên hejmara gazinan, dirêjahiyê û mezinahiya laşê daxwazê ya raw.
