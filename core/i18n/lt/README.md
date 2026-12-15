# hio_api_core

Sukurtas remiantis hio vieno branduolio vykdomąja aplinka ir srautiniu partijų RPC branduoliu iš [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), veikiančiu ant [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Viena PUT užklausa perduoda partiją icode koduotų kvietimų. Serveris paraleliai atlieka visus subkvietimus branduolyje, priėmusiame ryšį, ir užbaigimo tvarka įrašo rezultatus į aiškiai apribotą atsakymo srautą; atskiri kvietimai taip pat gali nuolat siųsti duomenis. Jei partijoje yra kvietimų, rašančių atsakymo antraštes, antraštės laikomos tol, kol baigiamas paskutinis antraštes rašantis kvietimas, o tada siunčiamos kartu.

## Pagrindinės funkcijos

- Užklausos kūnas yra `CallLi`; lygiagrečiosios sąrašos atitinkamai pateikia kvietimo sekos numerį, funkcijos ID ir icode koduotus įvesties argumentus; dekoduojant patikrinama, ar jų ilgiai sutampa, ar kvietimų sekos numeriai nėra lygūs nuliui ir yra vienareikšmiai, taip pat ar laikomasi partijų skaičiaus ir baitų ribos; užklausos kūnas, viršijantis ribą, atmetamas dar prieš stulpeliniu dekoduojant priskirti atmintį.
- Atsakymo srautas naudoja aiškiai apribotą struktūrą HTTP fragmentuotame kūne: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; kvietimų sekos numeriai prasideda nuo 1, o 0 yra rezervuotas partijos lygio protokolo klaidoms; analizavimas nepriklauso nuo transporto sluoksnio paketų ribų; kintamojo ilgio sveikieji skaičiai naudoja kompaktišką LEB128 formatą, o neminimalios koduotės, viršijančios sveikojo skaičiaus plotį arba naudojamos perteklinius baitus, atmetamos kaip protokolo klaidos.
- Kadro analizavimas tiesiogiai pasiskolina atsakymo buferį, nekopijuodamas naudingosios apkrovos, todėl kviečiantys komponentai gali skaityti kadrus jų atėjimo tvarka. Dekodavimo klaidos atveju kviečiančio komponento žymeklis nepastumiamas.
- Statuso kodai apima sėkmę, srauto įrašo pradžią, srauto pabaigą, verslo klaidą, patvirtinimo kodą, neautentifikuotą naudotoją, neįgaliotą prieigą, dažnio apribojimą, nerastos funkcijos klaidą, netinkamą įvestį, partijos ribos viršijimą, vidinę klaidą ir tarpinės programinės įrangos klaidą.
- Klaidų modelis skiria karkaso statusą nuo stipriai tipizuotų verslo klaidų. Verslo klaidas galima automatiškai konvertuoti naudojant `?`; statuso kodus galima grąžinti atskirai arba kartu su koduota naudingąja apkrova. Išskaitiklų grąžintą statusą taip pat galima konvertuoti į bet kurio verslo klaidos tipą.
- Konkurentiniai subkvietimai toje pačioje partijoje dalijasi užklausos kontekstu. Individualūs ekstraktoriai kešuojami pagal tipą: kai keli subkvietimai vienu metu išskiria tą patį tipą, `from_ctx` vykdoma tik vieną kartą, o likę laukia, kad galėtų panaudoti rezultatą. Klaidos taip pat dalinamos; jei išskleidimo užduotis nutraukiama, laukiantys gauna klaidą, o ne lieka užstrigę.
- `Ctx::attr` atveria užklausos atributus, kuriuos prijungia tarpininkas, todėl išoriniai `Extract` įgyvendinimai juos gali skaityti, o branduoliui nereikia žinoti apie jokių verslo laukų. Įrenginių slapukai, patvirtinimo kodai ir patikimi kliento IP adresai teikiami atitinkamai per [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) ir [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Galvutės rašymo barjeras ženklinamas kompiliacijos metu pagal signatūrą: jei partijoje nėra galvutės rašymo kvietimų, atsakymo galvutės siunčiamos iškart. Jei yra, visi subkvietimai pirmiausia vykdomi konkurencingai, paprastų kvietimų rezultatų kadrai laikomi, o kai baigiasi paskutinis galvutės rašymo kvietimas, galvutės sujungiamos ir išleidžiamos vienu kartu. Barjeras uždaromas per kvietimo siuntėjo `Drop`, todėl galvutės išleidžiamos net ir tada, kai galvutės rašymo kvietimas patiria paniką arba yra nutraukiamas.
- Kvietimas uždaromas po jo pabaigos kadrą; vėlesni dubliuoti siuntimai ignoruojami.
- Serverio pusės srauto sąsaja nuolat siunčia įrašus per `StreamTx`; kai kliento atjungimas uždaro pagrindinį kanalą, siuntimas iškart grąžina klaidą, leidžiant verslo užduočiai pasibaigti.
- Visa būsena naudoja `Rc`, `Cell` ir `RefCell`; tarpbranduolių užraktai, atominės operacijos ar supakuotos ateities nesukuriama.

## Naudojimas

Žemiau pateiktas pavyzdys atitinka `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Parodo dispečierių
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
        leisk _ = tx.reply(profile(&ctx).await).await;
      }
      _ => {
        leisk _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

// Išskiria prisijungusį naudotoją kartą per paketą
struktūra AuthUser {
  vardas: String,
}

impl Extract už AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    leisk Some(name) = ctx.header("x-user") else {
      grąžink Err(State::NeedSignin.into());
    };
    Ok(Self {
      vardas: name.to_owned(),
    })
  }
}

// Parodo verslo klaidas
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Verslo funkcija: `?` perduoda ekstraktoriaus būseną į `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  leisk user = ctx.extract::<AuthUser>().await?;
  jeigu user.name.is_empty() {
    grąžink Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Atspindi UTF-8 parametrą
fn echo(arg: &[u8]) -> Result<String> {
  Ok(from_utf8(arg).unwrap_or_default().to_owned())
}

fn main() -> hio::IoResult<()> {
  leisk rt = Runtime::new()?;
  rt.block_on(async {
    leisk app = Router::new().put("/rpc", RpcService::new(Api));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

`Extract::from_ctx` grąžina krepšinio `Result`; `Ctx::extract` grąžina `StatusErr`. Abi konversijos leidžia verslo funkcijai naudoti `?` tiesiogiai perduoti klaidas, nesvarbu, ar ji grąžina `Result<T>`, ar `Result<T, BizErr>`.

## Sąsajos

- `RpcHandler`: `writes_head` ir `call`; generuotas kodas įgyvendina skirstymą kiekvienai funkcijų grupei.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; įgyvendina `Handler` ir gali būti tiesiogiai įdiegta ant `Router::put` su papildomomis tarpinės sluoksnio sluoksniais.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` ir `Ext`: sutartis su savitais ekstraktoriais ir apvalkalo tipas verslo funkcijoms.
- `SetHeader`: prideda atsakymo antraštes ir pakeičia būsenos kodą. `SetCookie`: prideda slapuką.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, kuris siunčia `StreamItem` kadrą.
- `State`, `ApiErr`, `StatusErr`, `Result`: būsenos kodai, klaidų nešėjai, ekstraktoriaus būsena ir rezultatų aliasai.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` ir `decode_frame_li`: atsakymo kadrų kodavimas/nukodavimas, kur `FrameRef` pasiskolina šaltinio buferį be kopijavimo.
- `CallLi` ir `RpcCfg`: užklausų paketas su ribomis skambučių skaičiui, ilgiui ir pradinės užklausos kūno dydžiui.
