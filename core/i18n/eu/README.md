# hio_api_core

hio nukleo bakarreko runtimean eta [icode](https://atomgit.com/i18n-site/rs/tree/main/icode)-ko RPC sorta-kernele estrimatuan oinarritua, [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) gainean.

PUT eskaera bakar batek icode bidez kodetutako deialdi-sorta bat eramaten du. Zerbitzariak deialdi azpiko guztiak aldi berean exekutatzen ditu konexioa onartu duen nukleoan, eta emaitzak argi markatutako erantzun-fluxu batera idazten ditu amaitze-ordena jarraian; deialdi banatuek datuak etengabe bidali ditzakete ere. Sortan erantzun-berbigerak idazten dituzten deialdiak baditu, berbigerak gorde egiten dira azken berbigerak-idazteko deialdia amaitu arte, eta ondoren batera bidaltzen dira.

## Ezaugarri nagusiak

- Eskaeraren gorputza `CallLi` da; zerrenda paraleloek, hurrenez hurren, deialdiaren sekuentzia-zenbakia, funtzioaren IDa eta icode bidez kodetutako sarrera-argudioak ematen dituzte; deskodifikazioan egiaztatu behar da haien luzerak bat datozela, deialdi-zenbakiak ez zeroak eta bakarrak direla, eta sortaren kopurua eta byte-muga betetzen direla; muga gainditzeko eskaera-gorputz bat baztertzen da deskodifikazio zutabekoak memorian esleitzen duen aurretik.
- Erantzun-fluxuak markaketa argia erabiltzen du HTTPko gorputz zatikatuan: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; deialdi-zenbakiak 1etik hasten dira, eta 0 atxikia dago sortaren mailako protokolo-erroreentzat; deskodifikazioak ez du garraio-geruzako pakete-mugen mende egiten; luzera aldagaiako zenbaki osoek LEB128 trinkoa erabiltzen dute, eta zenbaki-osoko zabaleratik gorako edo byte soberakinak erabiltzen dituzten kodetze ez-minimoak protokolo-errore gisa baztertzen dira.
- Marken deskodifikazioak erantzun-buferra zuzenean mailegura hartzen du, payloadak kopiatu gabe, deitzaileek markak iritsi-ordenean irakur ditzaten. Deskodifikazio-errore bat gertatzean, deitzailearen kursora ez da aurreratu.
- Egoera-kodeek arrakasta, estrimatzeko sarrera, estrimaren amaiera, negozio-errorea, egiaztapen-kodea, autentifikatu gabea, baimenik gabea, abiadura-mugatura, funtzioa ez aurkitua, sarrera baliogabea, sortaren muga gainditua, barne-errorea eta bitartekari-errorea hartzen dituzte barne.
- Errore-ereduak bereizten ditu markoaren egoerak eta mota sendoetako negozio-erroreak. Negozio-erroreak automatikoki bihur daitezke `?` erabiliz; egoera-kodeak zuzenean itzul daitezke edo payload kodetua daramatzate. Erauztiletak itzulitako egoera edozein negozio-errore motatan bihur daiteke ere.
- Batch bere barruko azpipetzekuntza konkurrenteek eskaeraren testuinguru bera partekatzen dute. Erauzketa pertsonalizatuak motaren arabera cache egiten dira: azpipetzekuntza batzuek mota bera aldi berean erauzten dutenean, `from_ctx` behin bakarrik exekutatzen da, eta gainerakoek emaitza berrerabiltzeko itxaroten dute. Hutsak ere partekatzen dira; erauzketa-taskeari bertan behera uzten bazaio, itxaroten ari direnek errorea jasotzen dute, eta ez dira amaigabean zintzilik geratzen.
- `Ctx::attr`-ek middlewareak muntatutako eskaeraren atributuak eskuragarri jartzen ditu; beraz, kanpoko `Extract` inplementazioek haiek irakur ditzakete, kernelak inolako negozio-eremuren berri izan beharrik gabe. Gailuaren cookieak, egiaztapen-kodeak eta bezero fidatuen IPak [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) eta [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) erabiliz eskaintzen dira, hurrenez hurren.
- Headerak idazteko hesia konpilazioan markatzen da sinaduraren bidez: batchak headerak idazten dituzten deirik ez badu, erantzuneko headerak berehala bidaltzen dira. Baditu halako deirik, berriz, lehenik azpipetzekuntza guztiak konkurrenteki exekutatzen dira, deiki arrunten emaitza-markoak atxikitzen dira, eta headerak idazten dituen azken deia amaitutakoan, headerak bateratu eta behin bakarrik askatzen dira. Hesia deialdiaren bidaltzailearen `Drop`-ek konpontzen du; beraz, headerak askatzen dira, headerak idazten dituen deia panic bat jasotzen edo bertan behera uzten bada ere.
- Dei bat itxi egiten da haren amaiera-markoa bidali ondoren; ondorengo bikoizketa-bidalketak baztertu egiten dira.
- Zerbitzari-aldeko streaming-interfazeak sarrera etengabe bidaltzen ditu `StreamTx` bidez; bezero batek deskonektatzeak azpiko kanala ixten duenean, bidalketak berehala errorea itzultzen du, eta horri esker negozio-taskeak amai daiteke.
- Egoera guztiek `Rc`, `Cell` eta `RefCell` erabiltzen dituzte; ez da inolako nukleoarteko blokeorik, eragiketa atomikorik edo boxatutako future-rik sartzen.

## Erabilera

Hona hemen adibidea `examples/rpc.rs`-aren parekoa da.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Dispatxerra erakusten du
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

// Bachean behin saioa hasita dagoen erabiltzailea ateratzen du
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

// Negozio-erroreak erakusten ditu
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Negozio-funtzioa: `?` operadoreak hartzailearen egoera `Result<_, BizErr>`-ra hedatzen du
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

`Extract::from_ctx`-ek kargamentuaren `Result`-a itzultzen du; `Ctx::extract`-ek `StatusErr` itzultzen du. Bi bihurketa horiek aukera ematen diote negozio-funtzioari `?` erabiliz zuzenean erroreak hedatzeko, `Result<T>` edo `Result<T, BizErr>` itzultzen duen ala ez.

## Interfazeak

- `RpcHandler`: `writes_head` eta `call`; sortutako kodeak funtzio-talde bakoitzeko bidalketa inplementatzen du.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; `Handler` inplementatzen du, eta zuzenean muntatu daiteke `Router::put`-ean, gainean middleware-geruza gehigarriak pilatuta.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` eta `Ext`: hartzaile pertsonalizatuetarako kontratua eta negozio-funtzioetarako bildu mota.
- `SetHeader`: erantzuneko kabeserak gehitzen ditu eta egoera-kodea ordezten du. `SetCookie`: cookie bat gehitzen du.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, `StreamItem` marka bat bidaltzen duena.
- `State`, `ApiErr`, `StatusErr`, `Result`: egoera-kodeak, erroenen ontziak, hartzailearen egoera eta emaitzen aliasak.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` eta `decode_frame_li`: erantzun-marken kodetzea/deskodetzea; `FrameRef`-ek iturburu-buferra kopiarik gabe maileguan hartzen du.
- `CallLi` eta `RpcCfg`: eskaera-batxekoa, deien kopuruaren, luzeraren eta eskaera-bulearen tamainaren mugekin.
