# hio_api_core

Srautinio dalinio apdorojimo RPC branduolys, pagrįstas hio vieno branduolio vykdytuvu ir [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), statytas ant [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Viena PUT užklausa neša icode koduotų kvietimų partiją. Serverio pusė branduolyje, priimančiame jungtį, lygiagrečiai vykdo visus pakartinius kvietimus ir pagal užbaigimo tvarką įrašo rezultatus į aiškiai rėguotą atsakymo srautą; atskiras kvietimas taip pat gali nuolat siųsti duomenis. Kai partijoje yra kvietimas, rašantis atsakymo antraštę, antraštė laukiama, kol paskutinis antrašties rašymo kvietimas užbaigs, ir tada išsiunčiama vienu metu.

## Pagrindinės savybės

- Užklausos kūnas yra `CallLi`, išlygiuotas sąrašas atskirai pateikia kvietimo numerį, funkcijos kodą ir icode koduotus įvesties parametrus; dekoduojant patikrinama ilgio atitikimas, kad kvietimo numeris nebūtų 0 ir nekartotųsi, bei partijos kiekis ir bajtų riba; ribas viršijančius užklausos kūnus atmetama dar prieš stulpeliniam dekodavimui priskyrus atmintį.
- Atsakymo srautas HTTP skirtyje naudoja aiškų rėgavimą `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`, kvietimo numeriai prasideda nuo 1, 0 palikta partijos lygio protokolo klaidoms; analizė nepriklauso nuo perdavimo sluansio paketo ribų; kintamo ilgio skaičiai naudoja kompaktinį LEB128, skaičiaus plotį viršijančius arba turinčius perteklinių bajtų ne minimalius kodavimus atmetama kaip protokolo klaida.
- Rėgavimo analizė tiesiog pasiskolina atsakymo buferį, nekopijuoja krovinio, kviečiančioji pusė gali skaidyti rėgą po rėgo pasiekimo tvarka; dekodavimo nepavykus kviečiančiosios pusės žymuo neperkeliamas.
- Būsenos kodai apima sėkmę, srautinį įrašą, srauto pabaigą, verslo klaidą, patikrinimo kodą, nesautuotą, be prieigos, srauto apribojimą, funkcijos nebuvimą, įvesties parametrų klaidą, partijos viršijimą, vidinę klaidą ir tarpinio sluansio klaidą.
- Klaidų modelis atskiria rėmo būsenas nuo stipriai tipizuotų verslo klaidų; verslo klaidas galima automatiškai konvertuoti su `?`, būsenos kodus galima grąžinti nuogai arba su koduotu krovinio, ekstraktoriaus grąžinta būsena taip pat konvertuojama į bet kurį verslo klaidos tipą.
- Lygiagretūs tos pačios partijos pakartiniai kvietimai dalijasi užklausos kontekstu. Pritaikyti ekstraktorius kešiuojami pagal tipą, kai keli pakartiniai kvietimai vienu metu atkuria tą patį tipą, `from_ctx` vykdomas tik vieną kartą, kiti laukia ir panaudoja rezultatą; nesėkmė taip pat panaudojama, kai ekstrakcijos užduotis atšaukiama, laukiantys gauna klaidą, o ne amžinai kabina.
- `Ctx::attr` atveria tarpinio sluansio pridėtus užklausos atributus, išoriniai `Extract` realizavimai pagal tai skaito atributus, branduoliui nereikia žinoti jokių verslo laukų. Įrango Cookie, patikrinimo kodas ir patikimas kliento IP atitinkamai [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) ir [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Antrašties rašymo barjeras žymimas pagal kompiliavimo laiką pasirašymą: kai partija neturi antrašties rašymo kvietimo, atsakymo antraštė išsiunčiama iškart; kai yra antrašties rašymo kvietimas, pirmiausia lygiagrečiai vykdomi visi pakartiniai kvietimai, įprastų kvietimų rezultato rėgai laikinai saugomi, kai paskutinis antrašties rašymo kvietimas užbaigiamas, atsakymo antraštės sujungiamos ir išsiunčiamos vienu metu. Barjeras baigiamas per kvietimo siuntėjo `Drop`, net antrašties rašymo kvietimo panikos ar atšaukimo atveju atsakymo antraštė vis tiek išsiunčiama.
- Kvietimas uždaromas po baigiamojo rėgo, vėlesni pakartotinai siuntami ignoruojami.
- Serverio srautinio tinklo sąsaja per `StreamTx` nuolat siunčia įrašus; kai kliento atjungimas sukelia pagrindinio kanalo uždarymą, siuntimas iškart grąžina klaidą, verslo užduotis gali baigtis.
- Visos būsenos naudoja `Rc`, `Cell` ir `RefCell`, neįvedamos tarpbranduolinės raktai, atominės operacijos arba į dėžutę pakuotas future.

## Naudojimas

Žemiau esantys pavyzdžiai atitinka `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstruoja išplatintoją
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

// Kiekvienoje partijoje vieną kartą atkuria prisijungusį vartotoją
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

// Demonstruoja verslo klaidą
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Verslo funkcija: `?` perduoda ekstraktoriaus būseną per `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Atkartoja UTF-8 parametrą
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

`Extract::from_ctx` grąžina modulis `Result`, `Ctx::extract` grąžina `StatusErr`; dviejų vietojų konversijos leidžia verslo funkcijoms, nepriklausomai ar grąžina `Result<T>`, ar `Result<T, BizErr>`, tiesiogiai naudoti `?` perdavimui.

## Sąsajos

- `RpcHandler`: `writes_head` ir `call`, generuotas kodas realizuoja kiekvienos funkcijų grupės išplatymą.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; realizuoja `Handler`, tiesiogiai pakabinama ant `Router::put`, galima toliau sluoksniuoti tarpinio sluansio sluoksnius.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` ir `Ext`: pritaikyto ekstraktoriaus susitarimas ir verslo funkcijoms skirtas apvalkalo tipas.
- `SetHeader`: pridėti atsakymo antraštes ir perraidyti būsenos kodą. `SetCookie`: pridėti Cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, siunčia `StreamItem` rėgą.
- `State`, `ApiErr`, `StatusErr`, `Result`: būsenos kodas, klaidos nešiklis, ekstraktoriaus būsena ir rezultato pseudonimas.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` ir `decode_frame_li`: atsakymo rėgavimo kodavimas ir dekodavimas, kur `FrameRef` atlieka nulinio kopijavimo paskolavimą iš šaltinio buferio.
- `CallLi` ir `RpcCfg`: užklausos partija ir kiekis, ilgis, pradinio užklausos kūno riba.
