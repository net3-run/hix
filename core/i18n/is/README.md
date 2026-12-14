# hio_api_core

Byggt á einkjarnahlaupumhverfi hio og streymis-hópgreindum RPC-kjarna í [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), sett ofan á [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Eitt PUT-fyrirspurn ber hóp icode-ektaðra kalla. Þjónninn keyrir öll undirköll samtímis á kjarnanum sem tók við tengingunni og skrifar niðurstöður í skýrt rammasettan svarstreymi í þeirri röð sem köllin ljúka; einnig má stöðugt senda gögn úr einu kalli. Ef hópurinn inniheldur köll sem skrifa svarshausar bíða hausarnir eftir því að síðasta slík kallið hafi lokið áður en þeir eru sendir samtímis.

## Helstu eiginleikar

- Fyrirspurnarlíkami er `CallLi`; samsíða fylki gefa hver fyrir sig upp kallnúmer, funktíonunúmer og icode-ektað inntaksgögn. Við afkóðun er gert ráð fyrir jafnri lengd, að kallnúmer séu ekki 0 og séu einstök, auk þess sem hámarksfjöldi í hóp og bítamörk eru gild; líkami sem eru of stórir eru hafnaðir áður en röðskipt afkóðun úthlutar minni.
- Svarstreymið notar skýrta ramma `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` innan HTTP-blokkra; kallnúmer byrja á 1 en 0 er varið fyrir villum á hópsstigi. Greiningin er óháð afmörkunum flutningslaga; breytilegar heiltölur eru í þjappaðri LEB128-formi, en kóðun sem fer yfir heiltölubreddu eða notar óþarfa bíta er hafnað sem protokollvilla.
- Rammagreiningin notar svarsbúferlið beint án þess að afrita gagnahlutann; kallið getur lesið ramma einn af öðrum eftir komuröð. Við afkóðunarskekkju er staðsetning kallandans ekki færð.
- Stöðukóðar ná yfir árangur, streymislið, enda streymis, viðskiptavillu, staðfestingarkóða, óskráðan notenda, skort á heimildum, hraðatakmarkun, ótilvistarvona funktíon, villu í inntaksgögnum, of stóran hóp, innri villu og villu í millihluta.
- Villulíkanið greinir á milli rammaperla og sterkt gerðar viðskiptavilla; viðskiptavillur má umbreyta sjálfkrafa með `?`, stöðukóða má skila beint eða með kóðuðum gagnahluta, og ástand sem útdráttaraðferð skilar má einnig umbreyta í hvaða viðskiptavillu gerð sem er.
- Samhliða undirköll í sama hóp deila fyrirspurnarsamhengi. Sérsniðnar útdráttaraðferðir geyma niðurstöður eftir gerð; þegar mörg undirköll draga sömu gerð að gögnum er `from_ctx` keyrt aðeins einu sinni, en hin bíða og endurnýta niðurstöðuna. Sama gildir um mistök: ef útdráttarverkefni er aflýst fá þau sem bíða villu í stað þess að hanga endalaust.
- `Ctx::attr` afhjúpar fyrirspurnareiginleika sem millihlutur hefur fest; ytri `Extract`-útfærslur lesa eiginleika út frá þeim án þess að kjarninn þurfi að þekkja neinar viðskiptaupplýsingar. Tækjaskúr, staðfestingarkóði og traust IP-tala viðskiptavinar eru í [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) og [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) í þeirri röð.
- Barriera fyrir svarshaus er merkt með undirskriftum samsetningartíma: ef hópurinn inniheldur engin köll sem skrifa haus er svarshausinum sent samstundis; ef slík köll eru til staðar eru öll undirköll fyrst keyrð samtímis, en útkoma venjulegra kalla er geymd tímabundið. Þegar síðasta kallið sem skrifar haus lýkur er svarshausnum sameinað og sent í einu lagi. Barrieran er lokað með `Drop` sendara kallsins; jafnvel þótt kallið sem skrifar haus endi með panic eða sé aflýst er svarshausinum samt sent.
- Kallið er lokað eftir lokunarramma; endurteknar sendingar eftir það eru hunsaðar.
- Streymisviðmót þjónsins sendir liði stöðugt með `StreamTx`; þegar tenging viðskiptavinar rofnar og neðri rás lokast skilar sendingunni strax villu, svo viðskiptaverkefnið geti hætt.
- Öll ástand eru útfærð með `Rc`, `Cell` og `RefCell`, án þess að innleiða læsingar milli kjarna, atómískar aðgerðir eða pakaðar framtíðar.

## Notkun

Eftirfarandi dæmi samsvarar `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Sýnir dreifara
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

// Draga innskráða notandann einu sinni í hverjum hóp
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

// Sýnir viðskiptavillu
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Viðskiptafunktíon: `?` miðlar ástandi útdráttaraðferðarinnar beint í `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Endurspeglar eitt UTF-8-stika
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

`Extract::from_ctx` skilar `Result` úr kramanum, en `Ctx::extract` skilar `StatusErr`; þessar tvær umbreytingar gera það kleift að nota `?` beint til að miðla áfram hvort sem viðskiptafunktíon skilar `Result<T>` eða `Result<T, BizErr>`.

## Viðmót

- `RpcHandler`: `writes_head` og `call`; myndaður kóði útfærir dreifingu fyrir hvern hóp funktíona.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; útfærir `Handler`, er fest beint við `Router::put` og getur haldið áfram að bæta millihlutalögum við.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` og `Ext`: samningur fyrir sérsniðnar útdráttaraðferðir og umbúðagerð fyrir viðskiptafunktíonir.
- `SetHeader`: bætir við svarshausum og yfirskrifar stöðukóða. `SetCookie`: bætir við Cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, sendir `StreamItem`-ramma.
- `State`, `ApiErr`, `StatusErr`, `Result`: stöðukóði, villugagn, ástand útdráttaraðferðar og skammnefning fyrir niðurstöðu.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` og `decode_frame_li`: kóðun og afkóðun svarsramma; `FrameRef` lænur frábúferlið án afritunar.
- `CallLi` og `RpcCfg`: fyrirspurnarhópur með hámarki fyrir fjölda, lengd og upprunalegan fyrirspurnarlíkama.
