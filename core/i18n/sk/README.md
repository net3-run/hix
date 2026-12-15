# hio_api_core

Postavené na jednojadrový runtime hio a streamovacie dávkové RPC jadro z [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), nad [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Jedna požiadavka PUT nesie dávku volaní zakódovaných v icode. Server súčasne vykonáva všetky podvolania na jadre, ktoré prijalo spojenie, a zapisuje výsledky do prúdu odpovedí s explicitným ohraničením v poradí dokončenia; jednotlivé volania môžu tiež priebežne posielať údaje. Ak dávka obsahuje volania, ktoré zapisujú hlavičky odpovede, hlavičky sa zadržia, kým sa nedokončí posledné volanie zapisujúce hlavičky, potom sa odošlú spoločne.

## Kľúčové funkcie

- Telo požiadavky je `CallLi`; paralelné zoznamy postupne poskytujú poradové číslo volania, ID funkcie a vstupné argumenty zakódované v icode; počas dekódovania sa overuje, či sa ich dĺžky zhodujú, či sú poradové čísla volaní nenulové a jedinečné a či sa dodržiavajú počet položiek v dávke aj limit počtu bajtov; telo požiadavky prekračujúce limit sa odmietne predtým, ako stĺpcové dekódovanie alokuje pamäť.
- Prúd odpovedí používa explicitné ohraničenie v rámci chunkovaného tela HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; poradové čísla volaní začínajú hodnotou 1, pričom 0 je vyhradené pre protokolarové chyby na úrovni dávky; parsovanie nezávisí od hraníc paketov transportnej vrstvy; celé čísla premennej dĺžky používajú kompaktné LEB128 a kódovania, ktoré nie sú minimálne a prekračujú šírku celého čísla alebo používajú prebytočné bajty, sa odmietajú ako protokolarové chyby.
- Parsovanie rámikov využíva vyrovnávaciu pamäť odpovede priamo bez kopírovania užitočných náloží, čo volajúcim umožňuje čítať rámiky v poradí príchodu. Pri zlyhaní dekódovania sa kurzor volajúceho neposunie.
- Kódy stavu zahŕňajú úspech, vstup do streamu, koniec streamu, obchodnú chybu, overovací kód, neautentifikovaný prístup, neoprávnený prístup, obmedzenie rýchlosti, nenájdenú funkciu, neplatný vstup, prekročenie limitu dávky, internú chybu a chybu middleware.
- Model chýb rozlišuje stav frameworku od silno typizovaných obchodných chýb. Obchodné chyby možno automaticky konvertovať pomocou `?`; kódy stavu možno vráť samostatne alebo s zakódovanou užitočnou náložou. Stav vrátený extraktormi je tiež možné konvertovať na ľubovoľný typ obchodnej chyby.
- Konkurentne podklice znotraj istega paketa delijo kontekst zahtevka. Lastni izvajalci so shranjeni po tipu: ko več podklicov hkrati izvaja isti tip, se `from_ctx` izvede le enkrat, preostali pa čakajo, da ponovno uporabijo rezultat. Tudi napake so deljene; če je naloga izvajanja preklicana, čakajoči prejmejo napako, namesto da bi ostali v neskončnem čakanju.
- `Ctx::attr` izpostavi atribute zahtevka, ki jih namesti vmesna plast, zato zunanje implementacije `Extract` lahko prebirajo, ne da bi jedro moralo poznati posamezne poslovne polja. Piškotki naprave, verifikacijski kodi in zaupani IP naslovi odjemalcev so na voljo prek [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) oziroma [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Zapora za pisanje glave je označena že med prevajanjem po signaturi: če paket ne vsebuje klicev, ki pišejo glavo, se odzivne glave pošljejo takoj. Če jih vsebuje, se najprej vsi podklici izvedejo konkurentno, rezultati običajnih klicev se zadržijo, ko pa se zadnji klic, ki piše glavo, konča, se glave združijo in pošljejo v enem koraku. Zapora se določi z `Drop` pošiljatelja klica, zato se glave še vedno pošljejo, tudi če klic, ki piše glavo, povzroči paniko ali je preklican.
- Klic je zaprt po svojem končnem okviru; poznejše ponovljene pošiljke so prezrte.
- Vmesnik za pretok na strežniku neprekinjeno pošilja zapise prek `StreamTx`; ko odjemalec prekine povezavo in s tem zapre osnovni kanal, pošiljanje takoj vrne napako, kar omogoči poslovni nalogi, da se konča.
- Vse stanje uporablja `Rc`, `Cell` in `RefCell`; ne uvajajo se zaklepanja med jedri, atomarne operacije ali ovojene prihodnosti.

## Uporaba

Spodnji primer ustreza `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Prikazuje razdelilnik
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

// Vleče prijavljenega uporabnika enkrat na paket
struct AuthUser {
  name: String,
}

impl Extract za AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Some(name) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

// Prikazuje poslovne napake
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Poslovna funkcija: `?` prenaša status izvlečnika v `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Odgovori na UTF-8 parameter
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

`Extract::from_ctx` vrača `Result` iz krate; `Ctx::extract` vrača `StatusErr`. Obe konverziji omogočata poslovni funkciji uporabo `?` za neposredno prenašanje napak, ne glede na to, ali vrača `Result<T>` ali `Result<T, BizErr>`.

## Vmesniki

- `RpcHandler`: `writes_head` in `call`; generirana koda implementira razporejanje za vsako skupino funkcij.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementira `Handler` in se lahko neposredno namesti na `Router::put` z dodatnimi sloji posrednikov, ki so nanj naloženi.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` in `Ext`: pogodba za lastne izvlečnike in ovitek za poslovne funkcije.
- `SetHeader`: dodaja odgovorne glave in nadomešča kodo stanja. `SetCookie`: dodaja piškotek.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, ki pošlje okvir `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: kode stanja, nosilci napak, status izvlečnika in nadomestki rezultatov.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` in `decode_frame_li`: kodiranje/odkodiranje odgovornih okvirjev, pri čemer `FrameRef` izposoja izvorni pomnilnik brez kopiranja.
- `CallLi` in `RpcCfg`: paket zahtev z omejitvami števila klicev, dolžine in velikosti surovega telesa zahteve.
