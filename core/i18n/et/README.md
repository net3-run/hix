# hio_api_core

Põhineb hio ühetuumalisel käitusajal ja [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) voogpõhise partii-RPC-kerel, mis on ehitatud [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) põhjal.

Üks PUT-päring kannab endas partii icode-kodeeritud kõnesid. Server täidab kõik alamkõned paralleelselt ühenduse vastuvõtnud tuumas ja kirjutab tulemused vastavalt lõpuleviimise järjekorrale selgesõnaliselt raamitud vastusvoogu; üksik kõne võib samuti andmeid pidevalt edastada. Kui partii sisaldab päise kirjutamise kõnesid, ootab vastuse pealkiri kuni viimase päise kirjutamise kõne lõpuleviimiseni ja saadetakse seejärel ühekorraga.

## Põhiomadused

- Päringukeha on `CallLi`; paralleelsed loendid annavad vastavalt kõne järjekorranumbru, funktsiooni numbri ja icode-kodeeritud sisendparameetrid. Dekodeerimisel kontrollitakse pikkuste vastavust, seda, et kõne järjekorranumber poleks 0 ega korduks, ning partii arvu ja baitide ülempiiri. Liigse suurusega päringukeha lükatakse tagasi juba enne veergude dekodeerimist mälu eraldamist.
- Vastusvoog kasutab HTTP fragmenteeritud kehas selgesõnaliselt raamitud vormingut `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`. Kõne järjekorranumbrid algavad 1-st; 0 on reserveeritud partii tasandi protokolloveadele. Dekodeerimine ei sõltu transpordikihi pakettide jaotuspiiridest. Muutuv pikkusega täisarvud kasutavad kompaktset LEB128-kodeeringut; täisarvulaiusest ületavad või üleliigseid baite kasutavad mitte-minimaalsed kodeeringud lükatakse protokolloveena tagasi.
- Raamide dekodeerimine kasutab vahetult vastuse puhvrit ega kopeeri kasulast; kõnepool võib raame lugeda vastavalt saabumise järjekorrale. Dekodeerimise ebaõnnestumisel kõnepoolu nihet ei muudeta.
- Olekukoodid hõlmavad edu, voog-elementi, voo lõppu, äriõigust, kontrollsummat, sisselogimata olekut, õiguste puudumist, piiramist, funktsiooni puudumist, sisendparameetrite viga, partii ülempiiri ületamist, sisemist viga ja vahendistiku viga.
- Veamudel eristab raamistiku olekut ja tugevalt tüüpitud äriõigusi. Äriõigusi saab automaatselt teisendada märgiga `?`; olekukoodid võivad tagastada nii ilma kasutata kui ka kodeeritud kasulastega ning väljundaja tagastatud olek on samuti teisendatav mis tahes äriõiguse tüübiks.
- Sama partii paralleelsed alamkõned jagavad päringu konteksti. Kohandatud väljundajad vahemäluhivad tüübi järgi: kui mitu alamkõnet üritavad korraga sama tüüpi väljundada, täidetakse `from_ctx` ainult üks kord, ülejäänud ootavad ja kasutavad tulemust uuesti. Ebaõnnestumist samamoodi kasutatakse uuesti; kui väljundamisülesanne tühistatakse, saavad ootajad vea ega jää lõputult ripakile.
- `Ctx::attr` avab vahendistiku külge pandud päringu atribuudid, millest välised `Extract`-rakendused omadusi loevad; tuum ei pea tundma ühtegi äriandevälja. Seadme küpsised, kontrollsummad ja usaldusväärsed kliendi-IP-d asuvad vastavalt [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) ja [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Päise kirjutamise tõke on märgistatud kompilatsiooniaegse signatuuriga: kui partii ei sisalda päise kirjutamise kõnesid, saadetakse vastuse pealkiri kohe; kui see sisaldab selliseid kõnesid, täidetakse kõigepealt paralleelselt kõik alamkõned, tavaliste kõnede tulemusraamid hoitakse ajutiselt ning viimase päise kirjutamise kõne lõppedes ühendatakse vastuse pealkirjad ja saadetakse need ühekorraga. Tõke lahendatakse kõne saatja `Drop`-iga; isegi kui päise kirjutamise kõne paneerib või tühistatakse, saab vastuse pealkiri ikkagi saadetud.
- Kõne suletakse pärast lõppraami saatmist; järgnevad kordussaatmised ignoreeritakse.
- Serveri voogliides saadab `StreamTx` kaudu elemente pidevalt; kui kliendi katkestus põhjustab aluskanali sulgumist, tagastab saatmine kohe vea ja äriülesanne võib lõpetada.
- Kõik olekud kasutavad `Rc`-i, `Cell`-i ja `RefCell`-i, ilma tuumadevaheliste lukkude, aatomiliste operatsioonide või pakitud future'iteta.

## Kasutamine

Järgnev näide vastab failile `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demodistribuaator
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

// Iga partii korral väljundatakse sisselogitud kasutaja üks kord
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

// Demos äriõigust
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Ärifunktsioon: `?` edastab väljundaja oleku läbipaistvalt `Result<_, BizErr>`-i
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Kaja UTF-8 parameetrit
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

`Extract::from_ctx` tagastab kasti `Result`-i, `Ctx::extract` tagastab `StatusErr`-i; need kaks teisendust võimaldavad ärifunktsioonidel, olenemata sellest, kas need tagastavad `Result<T>` või `Result<T, BizErr>`, kasutada `?`-t otse edastamiseks.

## Liidesed

- `RpcHandler`: `writes_head` ja `call`; genereeritud kood rakendab iga funktsioonigrupi jaotamist.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; rakendab `Handler`-it, saab otse külge panna `Router::put`-ile ning sellele saab lisaks vahendistiku kihte.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` ja `Ext`: kohandatud väljundajate leping ning ärifunktsioonidele mõeldud pakendustüüp.
- `SetHeader`: lisab vastuse pealkirju ja üle kirjutab olekukoodi. `SetCookie`: lisab küpsiseid.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, saadab `StreamItem`-raami.
- `State`, `ApiErr`, `StatusErr`, `Result`: olekukoodid, veakandjad, väljundaja olek ja tulemuste aliasid.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` ja `decode_frame_li`: vastuse raamide kodeerimine ja dekodeerimine, millest `FrameRef` laenab allikapuhvrit nullkopeerimisega.
- `CallLi` ja `RpcCfg`: päringupartii ning partii arvu, pikkuse ja algse päringukeha ülempiirid.
