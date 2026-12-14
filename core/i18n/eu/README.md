# hio_api_core

hio erloju bakarreko exekuzio-ingurunean eta [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) kodearen prozesamendu korapilatsuko RPC nukleoan oinarrituta, [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) gainean eraikita.

PUT eskaera bakar batek icode kodean kodetutako deialdi-batekadarra eramaten du. Zerbitzariak konexioa onartzen duen nukleoan deialdi azpiak guztiak aldi berean exekutatzen ditu, eta emaitzak amaitu den ordenan idazten ditu argi markatutako markatuetako erantzun-fluxu batean; deialdi bakar batek ere etengabe bultzatu ditzake datuak. Batekadarrean erantzun-buruak idazteko deialdirik badago, erantzun-buruak azken buru-idazketa-deialdia amaitu arte itxarongo du, eta gero denak batera bidaliko ditu.

## Ezaugarri nagusiak

- Eskaera-gorputza `CallLi` da; zerrenda paraleloek deialdi-zenbakia, funtzio-zenbakia eta icode kodean kodetutako sarrera-parametroak adierazten dituzte. Deskodetzean egiaztatzen dira luzera bat datorrela, deialdi-zenbakiak ez direla 0 eta ez direla errepikatu, eta batekadarren kopurua eta byte-muga gainditu ez direla; muga hausten dituzten eskaera-gorputzak zerrenda bidezko deskodetzean memoria esleitu aurretik baztertzen dira.
- Erantzun-fluxuak HTTPren blokeetan `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` markatutako egitura erabiltzen du; deialdi-zenbakiak 1etik hasten dira, eta 0 zenbakia gorde egiten da batekadar-mailako protokolo-erroreentzat. Deskodetzeak ez du garraio-geruzako pakete-mugak kontuan hartzen; luzera aldatzeko zenbaki osoak LEB128 trinkoan kodetzen dira, eta zenbaki-osotasuna gainditzen dutenak edo byte soberak erabiltzen dituzten kodeatze ez-minimoak protokolo-errore gisa baztertzen dira.
- Marka-deskodetzeak zuzenean erabiltzen du erantzun-buferra, eta ez du datu-eremua kopiatzen; deitzaileak markak iritsi diren ordenan irakur ditzake. Deskodetzea huts egiten duenean, ez da deitzailearen desplazamendua mugitzen.
- Egoera-kodeek hauek hartzen dituzte: arrakasta, korapilatzeko elementu, korapilaren amaiera, negozio-errore, egiaztapen-kode, saioa hasi gabe, baimenik gabe, abiadura-muga, funtzioa ez dagoela, sarrera-parametroen errorea, batekadarren muga gaindituta, barne-errore eta bitartekari-errorea.
- Errore-ereduak markoaren egoerak eta mota sendoetako negozio-erroreak bereizten ditu; negozio-erroreak `?` bidez automatikoki bihur daitezke, egoera-kodeak zuzenean itzul daitezke edo kodetutako datu-eremua ekarri dezakete, eta ateratzaileek itzulitako egoerak edozein negozio-errore motatan bihur daitezke.
- Batekadarreko deialdi azpi paraleloek eskaeraren testuinguru bera partekatzen dute. Ateratzaile pertsonalizatuak motaren arabera cache egiten dira; hainbat deialdi azpik aldi berean mota bera ateratzen badute, `from_ctx` behin bakarrik exekutatzen da, eta gainerakoek itxaron eta emaitza bera berrerabiltzen dute; huts egitean ere berrerabiltzen da, eta ateratze-zereginak bertan behera geratzen badira, itxaronean daudenek errorea jasotzen dute, zintzilik geratzeko ordez.
- `Ctx::attr` bitartekariek muntatutako eskaera-atributuak agerian jartzen ditu; kanpoko `Extract` inplementazioek atributu horiek irakur ditzakete, nukleoak inolako negozio-eremurik ezagutu beharrik gabe. Gailuaren cookie-ak, egiaztapen-kodeak eta bezero fidatuen IPak [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) eta [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) eremuetan daude.
- Buru-idazketaren hesia konpilazio-denborako sinaduraren arabera markatzen da: batekadarrean buru-idazketa-dealirik ez badago, erantzun-buruak berehala bidaltzen dira; buru-idazketa-dealirik badago, lehenik deialdi azpi guztiak aldi berean exekutatzen dira, deialdi arrunten emaitza-markak aldi baterako gordetzen dira, eta azken buru-idazketa-deialdia amaitzean erantzun-buruak batera bildu eta behin bakarrik bidaltzen dira. Hesia deialdi-bidaltzailearen `Drop` bidez konpontzen da; buru-idazketa-deialdiak panic egiten badu edo bertan behera geratzen bada, erantzun-buruak hala ere bidal daitezke.
- Deialdia amaiera-markaren ondoren ixten da; ondorengo berrabiarazteak baztertzen dira.
- Zerbitzariaren korapilatzeko interfazeak `StreamTx` bidez elementuak etengabe bidaltzen ditu; bezeroak lotura eten eta azpiko kanalak ixten baditu, bidalketak berehala itzultzen du errorea, eta negozio-zereginak amai daitezke.
- Egoera guztiak `Rc`, `Cell` eta `RefCell` bidez kudeatzen dira; ez da nukleoarteko blokeorik, operazio atomikorik edo ontziratutako future-rik sartzen.

## Erabilera

Hurrengo adibidea `examples/rpc.rs` fitxategiari dagokio.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Banatzailearen adibidea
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

// Batekadar bakoitzean saioa hasitako erabiltzailea behin ateratzen da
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

// Negozio-erroreen adibidea
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Negozio-funtzioa: `?` bidez, ateratzailearen egoera `Result<_, BizErr>`-ra transmititzen da
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// UTF-8 parametro bat itzultzen du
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

`Extract::from_ctx`-k kargaren `Result` itzultzen du, eta `Ctx::extract`-k `StatusErr` itzultzen du; bi bihurketek aukera ematen diote negozio-funtzioei, `Result<T>` edo `Result<T, BizErr>` itzulita, `?` erabiliz zuzenean transmititzeko.

## Interfazeak

- `RpcHandler`: `writes_head` eta `call`; sortutako kodeak funtzio-talde bakoitzaren banaketa inplementatzen du.
- `RpcService`: `new`, `with_cfg` eta `with_batch_limit`; `Handler` inplementatzen du, zuzenean `Router::put`-ean muntatzeko, eta bitartekari-geruzak gehitzen jarrai daiteke.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` eta `Ext`: ateratzaile pertsonalizatuen kontratuak eta negozio-funtzioetarako mota bilduak.
- `SetHeader`: erantzun-buruak gehitzen ditu eta egoera-kodea ordezten du. `SetCookie`: cookie-ak gehitzen ditu.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream` eta `stream_tx`.
- `StreamTx`: `send`, `StreamItem` markak bidaltzeko.
- `State`, `ApiErr`, `StatusErr` eta `Result`: egoera-kodeak, errorea-ontziak, ateratzailearen egoerak eta emaitza-aliaseak.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` eta `decode_frame_li`: erantzun-marken kodetzea eta deskodetzea; `FrameRef`-k iturburu-buferra kopiatu gabe maileguan erabiltzen du.
- `CallLi` eta `RpcCfg`: eskaera-batekadarra, kopurua, luzera eta jatorrizko eskaera-gorputzaren muga.
