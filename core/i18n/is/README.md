# hio_api_core

Byggð á hio-einkjarna-runtime og streymandi hóppakka-RPC-karni frá [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), ofan á [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Eitt PUT-fyrirspurn ber með sér hóp af icode-kóðaðum köllum. Kerfið keyrir öll undirköll samtímis á kjarnanum sem tók við tengingunni og skrifar niðurstöður í skýrt rammsett svarstreymi í fullnendingaröð; einstök köll geta einnig sent gögn stöðugt. Ef hópurinn inniheldur köll sem skrifa svaraþyrpingar eru þyrpingarnar haldnar þar til síðasti köllinn sem skrifar þyrpingar lýkur, og þær eru síðan sendar saman.

## Helstu eiginleikar

- Líkami fyrirspurnarinnar er `CallLi`; samhliða listarnir veita sömuleiðis röðunartölu kalls, virknauðkenni og icode-kóðuð inntaksgögn; við afkóðun er staðfest að lengdir þeirra passi, að röðunartölur kalla séu núllfrjálsar og einstakar, og að hópatala og bætamörk séu virt; of stór líkami fyrirspurnar er hafnaður áður en dálakaafkóðun úthlutar minni.
- Svarstreymið notar skýra rammsetningu innan HTTP-blokkalíkams: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; röðunartölur kalla byrja á 1, með 0 áskilið fyrir samskiptavillur á hópstigi; greiningin er ekki háð skilamörkum pakka á flutningarskalanum; breytilegar heiltölur nota þjappað LEB128, og ólágmarkskóðanir sem fara yfir heiltölubreidd eða nota óþarfa bætur eru hafnaðar sem samskiptavillur.
- Greining ramma notar svarið búfa beint án þess að afrita inntak, sem gerir kallarum kleift að lesa ramma í komuröð. Við afkóðunarbili er bíðla kallarar ekki færður áfram.
- Stöðukóðar ná yfir árangur, streymisupphaf, streymisloka, viðskiptavilla, staðfestingarkóða, óvottað, óheimilað, hraðamörk, virkni fannst ekki, ógilt inntak, hópmörk yfirgengin, innri villa og milligönguviðbótavilla.
- Villulíkanið aðgreinir rammaástand frá sterklega flokkuðum viðskiptavillum. Viðskiptavillur geta verið sjálfkrafa umbreyttar með `?`; stöðukóðar geta verið skilaðir berir eða borið kóðað inntak. Stöður sem útdráttarvirkar skila geta einnig verið umbreyttar í hvaða viðskiptavillutýpu sem er.
- Samhliða undirkall innan sama flokks deila beiðslusamhengi. Sérstakir útdráttarar eru geymdir eftir gerð: þegar mörg undirkall draga sömu gerð samtímis keyrir `from_ctx` aðeins einu sinni og hinir bíða eftir að endurnýta niðurstöðuna. Villur eru einnig deildar; ef útdráttarverkefnið er hætt við fá biðjendur villuna frekar en að hangja endalaust.
- `Ctx::attr` birtir beiðslueiginleika sem millilög hafa sett upp, svo ytri `Extract`-útfærslur geti lesið þá án þess að kjarninn þurfi að þekkja einhver viðskiptasvið. Tæknikökur, staðfestingarkóðar og traustir viðskiptavini-IP-talnar eru veittir af [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) og [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) í sömu röð.
- Hausaskriftarhindrunin er merkt á tölvunarleiðartíma með undirskrift: ef flokkurinn inniheldur engin kall sem skrifa hausar eru svarhausar sendir strax. Ef þeir eru til eru öll undirkall fyrst keyrð samhliða, niðurstöðuramma venjulegra kalla haldið, og þegar síðasta hausaskriftarkall lýkur eru hausarnir sameinaðir og sendir í einu lagi. Hindrunin er leyst með `Drop` á sendanda kallsins, svo hausar eru samt sendir jafnvel ef hausaskriftarkall villist eða er hætt við.
- Kall er lokað eftir lokunarramma sínum; síðari endurteknar sendingar eru hunsaðar.
- Streymisviðmót þjónustuhliðarinnar sendir stöðugt færslur í gegnum `StreamTx`; þegar viðskiptavinur er aðskilin loka undirliggjandirásin og sendingin skilar strax villu, sem gerir viðskiptaverkefninu kleift að klára sig.
- Öll staða notar `Rc`, `Cell` og `RefCell`; engir krosskjarnalásar, atómsamar aðgerðir eða kassaðar framtíðir eru innleiddar.

## Notkun

Dæmið hér fyrir neðan samsvarar `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Sýnir dreifingaraðgerðina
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

// Útdregur innritaða notandann eitt sinn í hverri röð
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

// Sýnir viðskiptavandamál
#[derive(Debug, icode::Encode)]
enum BizErr {
  Læst,
}

// Viðskiptafall: `?` miðlar stöðu útdregjans til `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Endurspeglar UTF-8-stik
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

`Extract::from_ctx` skilar `Result` úr pakkanum; `Ctx::extract` skilar `StatusErr`. Báðar umbreytingar leyfa viðskiptafalli að nota `?` til að miðla villum beint, hvort sem það skilar `Result<T>` eða `Result<T, BizErr>.`

## Viðmót

- `RpcHandler`: `writes_head` og `call`; framleitt kóðinn útfærir úthlutun fyrir hvern fallahóp.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; útfærir `Handler` og má setja beint á `Router::put` með viðbótar miðlunarlögum ofan á.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` og `Ext`: samningurinn fyrir sérsniðna útdregjara og umbúðatýpu fyrir viðskiptaföll.
- `SetHeader`: bætir við svörunarhausum og yfirskrifar stöðukóða. `SetCookie`: bætir við köku.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, sem sendur `StreamItem`-ramma.
- `State`, `ApiErr`, `StatusErr`, `Result`: stöðukóðar, villubærar, útdregjarastaða og niðurstöðuheiti.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, og `decode_frame_li`: kóðun/afkóðun svörunarramma, þar sem `FrameRef` lánar upprunabúferlið án eigin afritunar.
- `CallLi` og `RpcCfg`: beiðnaröð með takmörkunum á fjölda kalla, lengd og upprunalegum beiðnabody-stærð.
