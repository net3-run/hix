# hio_api_core

Loodud hio ühetuumalise käituskeskkonna ja [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) voogedastava partii-RPC-kernel alusel; toetub [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Üksik PUT-päring kannab endas icode-kodeeritud kõnede partii. Server täidab paralleelselt kõik alamkõned ühenduse vastu võtnud tuumas ja kirjutab tulemused selgelt raamitud vastusevoogu lõpetamise järjekorras; üksikud kõned saavad ka pidevalt andmeid edastada. Kui partii sisaldab kõnesid, mis kirjutavad vastuse päiseid, hoiustatakse päised kuni viimase päiseid kirjutava kõne lõpuleviimiseni, seejärel saadetakse need üheskoos.

## Peamised omadused

- Päringu keha on `CallLi`; paralleelsed loendid esitavad vastavalt kõne järjestusnumbrit, funktsiooni ID-d ja icode-kodeeritud sisendargumente; dekodeerimisel kontrollitakse, et nende pikkused kattuvad, kõnede järjestusnumbrid on nullist erinevad ja unikaalsed ning partii suuruse ja baide mahu piirangud on täidetud; piiriületav päringukeha lükatakse tagasi enne veergude kaupa dekodeerimise mäluvarumist.
- Vastusevoog kasutab HTTP tükeldatud kehas selget raamimist: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; kõnede järjestusnumbrid algavad 1-st, 0 on reserveeritud partii taseme protokolivigade jaoks; analüüs ei sõltu transpordikihi paketi piiridest; muutuv pikkusega täisarvud kasutavad kompaktset LEB128-kodeeringut ja mitteminimaalsed kodeeringud, mis ületavad täisarvu laiust või kasutavad liigseid baite, lükatakse tagasi protokolivigadena.
- Raami lugemine kasutab vastuse puhvrit otse, ilma koormaid kopeerimata, mis võimaldab kõnelejatel lugeda raame vastuvõtmise järjekorras. Dekodeerimise tõrke korral kõneleja kursorit edasi ei liigutata.
- Staatuskoodid hõlmavad: edu, voogedastuse algust, voo lõppu, äritõrget, kontrollkoodi, autentimata olukorda, volitamata olukorda, kiirusepiirangut, funktsiooni puudumist, kehtetut sisendit, partii piiri ületamist, sisemist tõrget ja vahetarkvara tõrget.
- Tõrjemudel eristab raamistiku staatust tugevalt tüüpitud äritõrgetest. Äritõrjeid saab automaatselt teisendada `?` abil; staatuskoodid saab tagastada eraldi või koos kodeeritud koormaga. Tõmburite tagastatud staatusu saab samuti teisendada mis tahes äritõrje tüübiks.
- Üheaegsed alalõimed sama partii sees jagavad päringu konteksti. Kohandatud ekstraktorid on tüübi järgi vahemällu salvestatud: kui mitu alalõimet ekstraheerivad sama tüüpi üheaegselt, käivitub `from_ctx` ainult üks kord ja ülejäänud ootavad tulemuse taaskasutamist. Samamoodi jagatakse ka viga; kui ekstraheerimise ülesanne tühistatakse, saavad ootajad vea, mitte ripuvad lõpmatu aega.
- `Ctx::attr` avab vahetustarkvara poolt paigaldatud päringu atribuudid, nii et välised `Extract`-rakendused saavad neid lugeda, ilma et tuum peaks äritegevuse väljadest teadlik olema. Seadme küpsised, kontrollkoodid ja usaldusväärsed kliendi IP-aadressid pakuvad vastavalt [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) ja [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Pealkirja kirjutamise tõke märgistatakse kompileerimisel signatuuri järgi: kui partii ei sisalda pealkirju kirjutavaid kõnesid, saadetakse vastuse pealkirjad koheselt. Kui sisaldab, täidetakse kõik alalõimed esmalt üheaegselt, tavaliste kõnede tulemuse raamid hoitakse kinni ja kui viimane pealkirja kirjutav kõne lõpeb, ühendatakse pealkirjad ja vabastatakse need ühe korraga. Tõke lahendab kõne saatja `Drop`, nii et pealkirjad vabastatakse ka siis, kui pealkirja kirjutav kõne paneerub või tühistatakse.
- Kõne suletakse pärast selle lõpetusraami; järgmised dubleeritud saatmised ignoreeritakse.
- Serveripoolne voogliides saadab sisukirjeid pidevalt `StreamTx` kaudu; kui kliendi ühenduse katkestamine sulgeb aluskanali, tagastab saatmine koheselt vea, võimaldades äritegevuse ülesandel lõpetada.
- Kogu olek kasutab `Rc`, `Cell` ja `RefCell`; tuumadevahelisi lukke, aatomilisi operatsioone ega kastitud tulevikke ei kasutata.

## Kasutamine

Allpool olev näide vastab failile `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Näitab dispetšerit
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

// Tõlgendab sisselogitud kasutajat üks kord partii kohta
struct AuthUser {
  nimi: String,
}

impl Extract AuthUser jaoks {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Some(nimi) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      nimi: name.to_owned(),
    })
  }
}

// Näitab äri veid
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Äri funktsioon: `?` levitab ekstraktori oleku `Result<_, BizErr>`-i
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Tagastab UTF-8 parameetri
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

`Extract::from_ctx` tagastab kasti `Result`; `Ctx::extract` tagastab `StatusErr`. Mõlemad teisendused võimaldavad äri funktsioonil kasutada `?` märki, et levitada vead otse, olenemata sellest, kas tagastatakse `Result<T>` või `Result<T, BizErr>`.

## Liidesed

- `RpcHandler`: `writes_head` ja `call`; generaatorikood teostab jaotust iga funktsioonigrupi jaoks.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; teostab `Handler` ja võib paigaldada otse `Router::put`-ile, lisades veel vahendajakihte.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` ja `Ext`: leping isiklikeks ekstraktoriteks ja ümbristav tüüp äri funktsioonidele.
- `SetHeader`: lisab vastuse pealkirjad ja muudab olekukoodi. `SetCookie`: lisab küpsise.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, mis saadab `StreamItem` raami.
- `State`, `ApiErr`, `StatusErr`, `Result`: olekukoodid, veakandjad, ekstraktori olek ja tulemuse aliasid.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` ja `decode_frame_li`: vastuse raami kodeerimine/dekodeerimine, kus `FrameRef` laenab lähtepuhvrit null-kopeerimisega.
- `CallLi` ja `RpcCfg`: päringuparti piirangutega kõnede arvu, pikkuse ja algse päringu keha suuruse kohta.
