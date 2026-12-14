# hio_api_core

Li ser demjimêra yek-hestiyê ya hio û navoka RPC-ya herikbar a komkirî ya [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) hatiye avakirin, li ser [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) bingehdar kirî.

Her daxwaza PUT-ê ya tenê komek bangkirinên bi icode hatine kodkirin digihîne. Xizmetkar li ser hestiyê ku girêdanê qebûl dike, hemû bangkirinên binavkirî bi awayekî hevdem pêk tîne û encaman li gorî rêza temamkirinê di herikandina bersivê ya bi çarçoveyên eşkere de dinivîse; her bangkirineke tenê jî dikare bi domdarî daneyan bişîne. Heke di komekê de bangkirineke nivîsandina serşirêtan hebe, serşirêtan tenê piştî bidawîbûna bangkirina dawî ya nivîsandina serşirêtan bi yekcarî tên şandin.

## Taybetmendiyên bingehîn

- Laşê daxwazê `CallLi` ye; lîsteya paralel bi rêzê hejmara bangkirinê, hejmara fonksiyonê û parametreyên têketinê yên bi icode hatine kodkirin dide. Di dema dekodkirinê de, yekbûna dirêjahiyê, ne-0bûn û ne-dûbarebûna hejmarên bangkirinê, herwiha hejmara komên û sînorê byteyan tên kontrolkirin; laşên daxwazê yên ji sînoran derbas dibin, berî veqetandina bîra dekodkirina stûnî tên redkirin.
- Di nav parçeyên HTTP-ê de, herikandina bersivê çarçoveyên eşkere yên `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` bi kar tîne; hejmarên bangkirinê ji 1 dest pê dikin û 0 ji bo xeletiyên protokola asta komê hatiye veqetandin; dekodkirin bi sînorên parçekirina qata veguhastinê ve girêdayî nîne; hejmarên bi dirêjahiya guhêrbar bi LEB128-a kompakt tên nîşandan, û kodkirinên ku ji firehiya hejmarê derbas dibin an byteyên zêde bi kar tînin, wek xeletiyên protokolê tên redkirin.
- Dekodkirina çarçoveyan rasterast ji bîra pêşbirkê ya bersivê sûd werdigire û barê daneyan nakopiye; aliyê bangker dikare çarçoveyan li gorî rêza hatinê yek bi yek bixwîne; di dema têkçûna dekodkirinê de, nîşanderê aliyê bangker nayê livandin.
- Kodên rewşê serkeftin, ketana herikbar, dawiya herikbar, xeletiya kar, piştrastkirin, neketina hesabê, bêdestûrî, sînordarkirina rêjeyê, tunebûna fonksiyonê, xeletiya parametreyên têketinê, derbasbûna sînorê komê, xeletiya hundirîn û xeletiya navgîn dihewînin.
- Modela xeletiyê di navbera rewşa çarçoveyê û xeletiyên kar ên bi cureyên hişk de cudahiyê çêdike; xeletiyên kar dikarin bi `?` bi awayekî xweber werin veguherandin, kodên rewşê dikarin bi tenê werin vegerandin an jî barê kodkirî bi xwe re bigirin, û rewşa ku ji derxîner tê vegerandin jî dikare veguherîne her cureyeke xeletiya kar.
- Bangkirinên binavkirî yên hevdem di heman komê de konteksta daxwazê parve dikin. Derxînerên taybet li gorî cureyê têne depokirin; dema çend bangkirinên binavkirî di heman demê de heman cureyê derdixin, tenê carekê `from_ctx` tê pêkanîn û yên din li bendê dimînin û encamê ji nû ve bi kar tînin; di dema têkçûnê de jî encam tê parvekirin, û dema karê derxistinê tê betalkirin, yên li bendê xeletiyê werdigirin û ne ku her tim asê bimînin.
- `Ctx::attr` taybetmendiyên daxwazê yên ku ji aliyê navgînan ve hatine girêdan eşkere dike; pêkanînên derveyî yên `Extract` li gorî van taybetmendiyan dixwînin, bêyî ku navok pêdivî bi naskirina qadên kar hebe. Cookie-ya amûrê, piştrastkirin û IP-ya xerîdarên pêbawer bi rêzê di [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) û [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) de tên bicihkirin.
- Astengiya nivîsandina serşirêtan bi îmzeya dema berhemkirinê tê nîşankirin: heke kom bangkirineke nivîsandina serşirêtan ne dihewîne, serşirêtan yekser tên şandin; heke bangkirineke nivîsandina serşirêtan dihewîne, pêşî hemû bangkirinên binavkirî bi awayekî hevdem tên pêkanîn, çarçoveyên encamên bangkirinên asayî demkî tên depokirin, û dema bangkirina dawî ya nivîsandina serşirêtan bi dawî dibe, serşirêtan tên yekxistin û bi yekcarî tên şandin. Hesabkirina astengiyê ji aliyê `Drop`-a şandera bangkirinê ve tê kirin; heke bangkirina nivîsandina serşirêtan panic bike an bê betalkirin jî, serşirêtan dîsa dikarin bên şandin.
- Piştî çarçoveya dawî, bangkirin tê girtin û şandina dubare ya paşê tê paşguhkirin.
- Rûyê herikbar ê xizmetkar bi `StreamTx` ketanan bi domdarî dişîne; dema qutbûna xerîdar bibe sedema girtina kanalê ya binavîn, şandin yekser xeletiyê vedigerîne û karên karî dikarin derkevin.
- Hemû rewş `Rc`, `Cell` û `RefCell` bi kar tînin; qeflên di navbera hestiyan de, operasyonên atomî an futureyên pakêtkirî nayên destnîşankirin.

## Bikaranîn

Nimûneyên li jêr bi `examples/rpc.rs` re li hev tên.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Nîşandana belavker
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

// Di her komê de carekê bikarhênerê ketî derdixe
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

// Nîşandana xeletiya kar
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Fonksiyona kar: `?` rewşa derxînerê bi awayekî zelal vediguhezîne `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Parametreke UTF-8 vedigere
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

`Extract::from_ctx` `Result`-a crate-ê vedigerîne, `Ctx::extract` jî `StatusErr` vedigerîne; ev her du veguherandin dihêlin ku fonksiyonên kar, çi `Result<T>` çi jî `Result<T, BizErr>` vegerînin, bi `?` rasterast veguherînin.

## Rûyên API

- `RpcHandler`: `writes_head` û `call`; kodê hilberandî belavkirina her komeke fonksiyonan pêk tîne.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; `Handler` pêk tîne, rasterast li `Router::put` tê girêdan û dikare bi qatên navgînan re berdewam bike.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` û `Ext`: peymana derxînerên taybet û cureyên pêçanê ji bo fonksiyonên kar.
- `SetHeader`: serşirêtên bersivê zêde dike û kodê rewşê diguherîne. `SetCookie`: Cookie zêde dike.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, çarçoveyên `StreamItem` dişîne.
- `State`, `ApiErr`, `StatusErr`, `Result`: kodên rewşê, barê xeletiyê, rewşa derxînerê û navên alternatîf ên encamê.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` û `decode_frame_li`: kodkirin û dekodkirina çarçoveyên bersivê; di nav wan de `FrameRef` bê kopîkirin ji bîra çavkaniyê sûd werdigire.
- `CallLi` û `RpcCfg`: koma daxwazê, herwiha hejmar, dirêjahî û sînorê laşê daxwazê yê orîjînal.
