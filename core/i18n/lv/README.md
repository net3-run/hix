# hio_api_core

Izveidots, pamatojoties uz hio viena kodola izpildlaiku un straumju partiju RPC kodolu no [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), uz [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Vienīgais PUT pieprasījums satur icode kodētu izsaukumu partiju. Serveris paralēli izpilda visus apakšizsaukumus kodolā, kas pieņēmis savienojumu, un raksta rezultātus skaidri ietvertā atbildes straumē pabeigšanas secībā; atsevišķi izsaukumi var arī nepārtraukti nosūtīt datus. Ja partijā ir izsaukumi, kas raksta atbildes galviņas, galviņas tiek saglabātas līdz pēdējais galviņas rakstošais izsaukums pabeigts, pēc tam nosūtītas kopā.

## Galvenās iespējas

- Pieprasījuma ķermenis ir `CallLi`; paralēlie saraksti attiecīgi nodrošina izsaukuma secības numuru, funkcijas ID un icode kodētus ievaddatus; dekodēšanas laikā jāpārbauda, vai to garumi sakrīt, izsaukumu secības numuri nav nulle un ir unikāli, un vai partiju skaits un baistu ierobežojums tiek ievēroti; ierobežojumu pārsniegušu pieprasījuma ķermeni noraida pirms kolonnu dekodēšanas atvēl atmiņu.
- Atbildes straume izmanto skaidru ietvarošanu HTTP fragmentētajā ķermenī: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; izsaukumu secības numuri sākas no 1, bet 0 ir rezervēts partijas līmeņa protokola kļūdām; parsēšana nav atkarīga no transporta slāņa pakotņu robežām; mainīga garuma veseli skaitļi izmanto kompaktu LEB128, un ne-minimālie kodējumi, kas pārsniedz veselo skaitli bitu platumu vai izmanto liekus baitus, tiek noraidīti kā protokola kļūdas.
- Ietvaru parsēšana izmanto atbildes buferi tieši, nekopējot lietderīgos datus, ļaujot izsaukējiem lasīt ietvarus to ierašanās secībā. Dekodēšanas kļūdas gadījumā izsaukēja kursors netiek pārvietots.
- Statusa kodi aptver veiksmi, straumes ieeju, straumes beigas, biznesa kļūdu, verifikācijas kodu, neautentificēšanu, neautorizēšanu, ātruma ierobežojumu, neatrastu funkciju, nederīgus ievaddatus, pārsniegtu partijas ierobežojumu, iekšēju kļūdu un vidusslāņa kļūdu.
- Kļūdu modelis nošķir ietvara statusu no stingri tipizētām biznesa kļūdām. Biznesa kļūdas var automātiski konvertēt ar `?`; statusa kodus var atgriezt kā tālus vai kopā ar kodētu lietderīgo datu bloku. Statuss, ko atgriež ekstraktori, var tikt konvertēts arī par jebkura biznesa kļūdas tipa kļūdu.
- Vienlaicīgas apakšzvanas tajā pašā partijā koplieto pieprasījuma kontekstu. Pielāgotie ekstraktori tiek kešoti pēc tipa: kad vairākas apakšzvanas vienlaikus izvelk to pašu tipu, `from_ctx` tiek izpildīts tikai vienu reizi, un pārējās gaida, lai atkārtoti izmantotu rezultātu. Kļūdas tiek koplietotas līdzīgi; ja izvilkšanas uzdevums tiek atcelts, gaidītāji saņem kļūdu, nevis gaida bezgala ilgi.
- `Ctx::attr` atver pieprasījuma atribūtus, kurus pievieno viduskārthene (middleware), tāpēc ārējas `Extract` implementācijas var tos lasīt, kodolam nebūt nejāzina par biznesa laukiem. Ierīču sīkdatnes, verifikācijas kodi un uzticamās klijenta IP adreses nodrošina attiecīgi [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) un [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Galvenes rakstīšanas barjera tiek atzīmēta kompilācijas laikā pēc paraksta: ja partijā nav neviena galvenes rakstīšanas zvana, atbildes galvenes tiek nosūtītas nekavējoties. Ja tādas ir, vispirms vienlaikus tiek izpildītas visas apakšzvanas, parasto zvanu rezultātu rāmji tiek noturēti, un, kad pēdējais galvenes rakstīšanas zvans beidzas, galvenes tiek sapinotas un izlaistas vienā operācijā. Barjera tiek atrisināta, izmantojot zvana nosūtītāja `Drop`, tāpēc galvenes tiek izlaistas pat tad, ja kāds galvenes rakstīšanas zvans izraisa paniku vai tiek atcelts.
- Zvans tiek aizvērts pēc tā terminācijas rāmja; turpmāki dublēti nosūtījumi tiek ignorēti.
- Servera puses straumes saskarne nepārtraukti nosūta ierakstus, izmantojot `StreamTx`; kad klienta atvienošana aizver pamatā esošo kanālu, nosūtīšana nekavējoties atgriež kļūdu, ļaujot biznesa uzdevumam beigties.
- Visa stāvokļa informācija izmanto `Rc`, `Cell` un `RefCell`; netiek ieviesti starp kodolu bloķētāji, atomāras operācijas vai iesaiņotas nākotnes.

## Lietošana

Zemāk redzamais piemērs atbilst `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Parāda dispečeru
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
        let _ = tx.ok(&"pierakstīts").await;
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

// Iegūst pieslēgtos lietotāju reizi vienā paketē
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

// Parāda biznesa kļūdas
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Biznesa funkcija: `?` pārraida ekstraktora statusu uz `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Atgriež UTF-8 parametru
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

`Extract::from_ctx` atgriež kastes `Result`; `Ctx::extract` atgriež `StatusErr`. Abas konversijas ļauj biznesa funkcijai izmantot `?`, lai pārraidītu kļūdas tieši, neatkarīgi no tā, vai tā atgriež `Result<T>` vai `Result<T, BizErr>`.

## Saskarnes

- `RpcHandler`: `writes_head` un `call`; ģenerētais kods īsteno izplatīšanu katrai funkciju grupai.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; īsteno `Handler` un var tikt uzstādīts tieši uz `Router::put` ar papildu starpniekprogrammatūras slāņiem.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` un `Ext`: līgums par pielāgotiem ekstraktoriem un ietvēra veids biznesa funkcijām.
- `SetHeader`: pievieno atbildes galvenes un pārraksta statusa kodu. `SetCookie`: pievieno sīkfailu.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, kas nosūta `StreamItem` kadru.
- `State`, `ApiErr`, `StatusErr`, `Result`: statusa kodi, kļūdu nesēji, ekstraktora statuss un rezultātu aliasi.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` un `decode_frame_li`: atbildes kadru kodēšana/dekodēšana, kur `FrameRef` aizņemas avota buferi bez kopēšanas.
- `CallLi` un `RpcCfg`: pieprasījumu pakete ar ierobežojumiem izsaukumu skaitam, garumam un sākotnējā pieprasījuma ķermeņa izmēram.
