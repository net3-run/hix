# hio_api_core

Zgrajen na enojedrnem času izvajanja hio in pretokovnem paketnem jedru za RPC iz [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), postavljen na [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Ena sama zahteva PUT prenese paket pozivov, kodiranih v icode. Strežnik sočasno izvršuje vse podpozive na jedru, ki je sprejelo povezavo, in rezultate zapisuje v odzivni tok z eksplicitnimi okvirji po vrstnem redu končanja; posamezni pozivi lahko tudi neprekinjeno pošiljajo podatke. Če paket vsebuje pozive, ki pišejo odzivne glave, se glave zadržijo, dokler se ne konča zadnji poziv, ki piše glave, nato pa se pošljejo skupaj.

## Ključne značilnosti

- Telo zahteve je `CallLi`; vzporedni spiski ustrezno podajajo zaporedno številko poziva, ID funkcije in vhodne argumente, kodirane v icode; med dekodiranjem se preveri, ali se njihove dolžine ujemajo, ali so zaporedne številke pozivov različne od nič in edinstvene ter ali sta spoštovani število pozivov v paketu in bajtna mejica; telo zahteve, ki preseže mejico, se zavrne, še preden stolpčno dekodiranje dodeli pomnilnik.
- Odzivni tok uporablja eksplicitno okvirjanje znotraj razdeljenega telesa HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; zaporedne številke pozivov se začnejo pri 1, 0 pa je rezerviran za protokolske napake na ravni paketa; razčlenjevanje ni odvisno od mej paketov na transportni ravni; celoštevilske vrednosti spremenljive dolžine uporabljajo kompaktno kodiranje LEB128, neneverbalna kodiranja, ki presegajo širino celštevilske vrednosti ali uporabljajo odvečne bajte, pa se zavrnejo kot protokolske napake.
- Razčlenjevanje okvirjev neposredno uporablja odzivni medpomnilnik brez kopiranja vsebin, kar omogoča klicateljem, da okvirje berejo po vrstnem redu prihoda. Ob neuspehu dekodiranja se kazalec klicatelja ne premakne naprej.
- Kode stanja zajemajo uspeh, vstop v pretok, konec pretoka, poslovno napako, kodo za preverjanje, nepooblaščeno identiteto, pomanjkanje dovoljenj, omejitev hitrosti, neznano funkcijo, neveljaven vhod, prekoračitev meje paketa, interno napako in napako vmesnega sloja.
- Model napak loči stanja ogrodja od strogo tipiziranih poslovnih napak. Poslovne napake je mogoče samodejno pretvoriti z `?`; kode stanja se lahko vrnejo same ali nosijo kodirano vsebino. Stanje, ki ga vrnejo izvlečevalci, je mogoče prav tako pretvoriti v poljubni tip poslovne napake.
- Vzporedni podklici znotraj iste sklopke si delijo zahtevkovni kontekst. Lastni izvlečevalci se predpomnijo po tipu: ko več podklicov hkrati izvleče isti tip, se `from_ctx` izvede le enkrat, ostali pa čakajo, da ponovno uporabijo rezultat. Napake se prav tako delijo; če se naloga izvleka prekine, čakajoči prejmejo napako namesto da bi ostali zablokirani nedoločen čas.
- `Ctx::attr` razkriva zahtevkovne atribute, ki jih namestijo posredniki, zato zunanje implementacije `Extract` lahko berejo brez tega, da bi jedro poznavalo kakšna poslovna polja. Piškotke naprave, kodne za preverjanje in zaupanja vredne IP-naslove odjemalcev zagotavljajo [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) oziroma [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Meja za pisanje glavic je v času prevajanja označena s podpisom: če sklopka ne vsebuje klicev, ki pišejo glave, se glave odziva pošljejo takoj. Če jih vsebuje, se najprej vsi podklici izvedejo vzporedno, okvirji rezultatov običajnih klicev se zadržijo, ko pa se zadnji klic, ki piše glave, konča, se glave združijo in pošljejo hkrati. Meja se poravna ob `Drop` pošiljatelja klica, zato se glave še vedno pošljejo, tudi če klic, ki piše glave, povzroči paniko ali je preklican.
- Klic se po svojem končnem okviru zapre; poznejša podvojena pošiljanja se prezrejo.
- Vmesnik za pretok na strani strežnika neprekinjeno pošilja vnose prek `StreamTx`; ko odjava odjemalca zapre osnovni kanal, pošiljanje takoj vrne napako, kar poslovnemu opravilu omogoči izstop.
- Vse stanje uporablja `Rc`, `Cell` in `RefCell`; uvedene niso nobene medjedrske zaklenitve, atomske operacije ali zapakirane prihodnosti.

## Uporaba

Spodnji primer ustreza `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Predstavlja razporejalec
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

// Izvleče prijavljenega uporabnika enkrat na paket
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

// Prikazuje poslovne napake
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Poslovna funkcija: `?` prenaša stanje izvleka v `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Vrne nazaj parameter UTF-8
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

`Extract::from_ctx` vrača `Result` te knjižnice; `Ctx::extract` vrača `StatusErr`. Obe pretvorbi omogočata poslovni funkciji, da z `?` neposredno prenese napake, ne glede na to, ali vrača `Result<T>` ali `Result<T, BizErr>`.

## Vmesniki

- `RpcHandler`: `writes_head` in `call`; ustvarjena koda implementira razpršitev za vsako skupino funkcij.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementira `Handler` in jo je mogoče neposredno namestiti na `Router::put` z dodatnimi plastmi vmesne programske opreme.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` in `Ext`: pogodba za lastne izvlekalnike in ovijalni tip za poslovne funkcije.
- `SetHeader`: doda odgovorne glave in nadomesti kodo stanja. `SetCookie`: doda piškotek.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, ki pošlje okvir `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: kode stanja, nosilci napak, stanje izvlekalnika in psevdonimi rezultatov.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` in `decode_frame_li`: kodiranje/odkodiranje odgovornih okvirjev, pri čemer `FrameRef` brez kopiranja izposodi izvorni medpomnilnik.
- `CallLi` in `RpcCfg`: paket zahtev z omejitvami števila klicev, dolžine in velikosti surovega telesa zahteve.
