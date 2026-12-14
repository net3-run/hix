# hio_api_core

Balstīts uz hio viena kodola izpildlaiku un [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) straumju partiju apstrādes RPC kodolu, sistēma ir uzbūvēta virs [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Viena PUT pieprasījuma laikā tiek pārsūtīts icode kodētu izsaukumu kopums. Serveris visus apakšizsaukumus paralēli izpilda kodolā, kas pieņēmis savienojumu, un rezultātus ieraksta atbildes straumē ar skaidri norādītiem kadriem pabeigšanas secībā; arī atsevišķs izsaukums var nepārtraukti pārsūtīt datus. Ja partijā ir izsaukums, kas raksta atbildes galvenes, tās tiek nosūtītas vienlaikus tikai pēc pēdējā galvju rakstīšanas izsaukuma pabeigšanas.

## Galvenās īpašības

- Pieprasījuma ķermenis ir `CallLi`; paralēlajā sarakstā atsevišķi norādīti izsaukumu secības numuri, funkciju identifikatori un icode kodētie ieejas parametri. Dekodēšanas laikā tiek pārbaudīta garumu sakritība, tas, ka izsaukumu secības numuri nav 0 un neatkārtojas, kā arī partiju skaits un baitu robeža. Pārmērīgs pieprasījuma ķermenis tiek noraidīts vēl pirms kolonnu dekodēšanas un atmiņas piesaistes.
- Atbildes straumē HTTP fragmentētajā ķermenī tiek izmantoti skaidri norādīti kadri `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`. Izsaukumu secības numuri sākas no 1, bet 0 ir rezervēts partijas līmeņa protokola kļūdām; parsēšana nav atkarīga no transporta slāņa pakotņu robežām. Mainīga garuma veseli skaitļi tiek kodēti kompakti ar LEB128; kodējumi, kas pārsniedz veselu skaitļu bitu platumu vai izmanto liekus baitus, tiek noraidīti kā protokola kļūdas.
- Kadru parsēšana tieši izmanto atbildes buferi, neatkārtojot lietderīgos datus, un izsaukuma puse var lasīt kadrus pēc to ierašanās secības; dekodēšanas kļūdas gadījumā izsaukuma puses rādītājs netiek pārvietots.
- Stāvokļa kodi aptver panākumus, straumes ierakstus, straumes beigās, lietišķās kļūdas, verifikācijas kodus, neautorizētu piekļuvi, nepietiekamas tiesības, slodzes ierobežošanu, neesošas funkcijas, kļūdainus ieejas parametrus, partijas pārsniegšanu, iekšējas kļūdas un starpārstekļu kļūdas.
- Kļūdu modelis nošķir ietvara stāvokli no stingri tipizētām lietišķajām kļūdām. Lietišķās kļūdas var automātiski konvertēt ar `?`, bet stāvokļa kodus var atgriezt atsevišķi vai kopā ar kodētu lietderīgo slodzi; arī ekstraktora atgrieztos stāvokļus var konvertēt jebkurā lietišķās kļūdas tipā.
- Vienas partijas paralēlie apakšizsaukumi koplieto pieprasījuma kontekstu. Pielāgoti ekstraktori tiek kešoti pēc tipa; ja vairāki apakšizsaukumi vienlaikus ekstrahē viena tipa datus, `from_ctx` tiek izpildīts tikai vienreiz, bet pārējie gaida un izmanto rezultātu. Arī kļūdas tiek koplietotas: ja ekstrahēšanas uzdevums tiek pārtraukts, gaidošie saņem kļūdu, nevis paliek iekārti.
- `Ctx::attr` atklāj starpārstekļu pievienotās pieprasījuma īpašības, lai ārējās `Extract` implementācijas tās varētu nolasīt, un kodolam nav jāzina neviens lietišķais lauks. Ierīču sīkdatnes, verifikācijas kodi un uzticamu klientu IP adreses atrodas attiecīgi [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) un [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Galvju rakstīšanas barjera tiek marķēta ar kompilācijas laika parakstu: ja partija nesatur galvju rakstīšanas izsaukumus, atbildes galvenes tiek nosūtītas nekavējoties; ja tādi ir, vispirms paralēli tiek izpildīti visi apakšizsaukumi, parasto izsaukumu rezultātu kadri tiek pagaidu uzglabāti, un pēc pēdējā galvju rakstīšanas izsaukuma beigām atbildes galvenes tiek apvienotas un nosūtītas vienā reizē. Barjeru noslēdz izsaukuma sūtītāja `Drop` metode, tāpēc atbildes galvenes var tikt nosūtītas arī tad, ja galvju rakstīšanas izsaukums izraisa panic vai tiek pārtraukts.
- Izsaukums tiek aizvērts pēc beigu kadra, un turpmākus atkārtotus nosūtījumus ignorē.
- Servera straumju saskarne ar `StreamTx` nepārtraukti nosūta ierakstus; ja klienta atvienošana aizver apakšējo kanālu, nosūtīšana nekavējoties atgriež kļūdu, ļaujot lietišķajiem uzdevumiem iziet.
- Visiem stāvokļiem tiek izmantoti `Rc`, `Cell` un `RefCell`, neiekļaujot slēdzenes starp kodoliem, atomāras operācijas vai apakšā iepakotus future.

## Izmantošana

Turpmākais piemērs atbilst `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Izplatītāja demonstrācija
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

// Katrā partijā vienreiz ekstrahē autorizēto lietotāju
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

// Lietišķo kļūdu demonstrācija
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Lietišķā funkcija: `?` caurspīdīgi pārraida ekstraktora stāvokli uz `Result<_, BizErr>`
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

`Extract::from_ctx` atgriež crate `Result`, bet `Ctx::extract` atgriež `StatusErr`; šīs abas konvertācijas ļauj lietišķajām funkcijām, neatkarīgi no tā, vai tās atgriež `Result<T>` vai `Result<T, BizErr>`, izmantot `?`, lai caurspīdīgi pārraidītu rezultātus.

## Saskarne

- `RpcHandler`: `writes_head` un `call`; ģenerētais kods implementē katras funkciju grupas izplatīšanu.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementē `Handler`, var tieši pievienot `Router::put` un turpināt uzklāt starpārstekļu slāņus.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` un `Ext`: pielāgotu ekstraktoru saskarne un lietišķajām funkcijām paredzēts apvalka tips.
- `SetHeader`: pievieno atbildes galvenes un pārraksta stāvokļa kodu. `SetCookie`: pievieno sīkdatni.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, nosūta `StreamItem` kadru.
- `State`, `ApiErr`, `StatusErr`, `Result`: stāvokļa kodi, kļūdu nesēji, ekstraktora stāvoklis un rezultātu aliasi.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` un `decode_frame_li`: atbildes kadru kodēšana un dekodēšana; `FrameRef` nullekopiēti aizņem avota buferi.
- `CallLi` un `RpcCfg`: pieprasījuma partija, kā arī partiju skaits, garums un sākotnējā pieprasījuma ķermeņa augšējā robeža.
