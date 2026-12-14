# hio_api_core

Stremsko jedro RPC za paketno procesiranje, ki temelji na enomednem izvedbenem okolju hio in [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), zgrajeno na [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Posamezen PUT zahtevek nosi paket icode-kodiranih klicev. Strežnik na jedru, ki sprejme povezavo, sočasno izvede vse podklice in rezultate vpisuje v stremski odziv z eksplicitnim okvirjanjem po vrstnem redu dokončanja; posamezen klic lahko tudi nenehno pošilja podatke. Če paket vsebuje klice za pisanje glave odziva, se glava odziva izposreduje enotno šele, ko se zadnji tak klic konča.

## Ključne lastnosti

- Telo zahtevka je `CallLi`; sočasni seznemi na ločenih stolpcih določijo zaporedno številko klica, številko funkcije in icode-kodirane vhodne parametre. Pri razkodovanju se preveri skladnost dolžin, da je zaporedna številka klica različna od 0 in ni podvojena, ter omejitve za število v paketu in za velikost v bajtih; telo zahtevka, ki preseže omejitve, se zavrže pred dodelitvijo pomnilnika pri stolpnem razkodovanju.
- Stremski odziv znotraj HTTP-ovih blokov uporablja eksplicitno okvirjanje `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; zaporedna številka klica se začne pri 1, medtem ko je 0 pridržana za protokolske napake na ravni paketa. Razlaga ni odvisna od mej razdelitve na pakete na ravni prenosa; spremenljive celoštevilske vrednosti uporabljajo kompaktno LEB128, kodiranja, ki presegata širino celštevila ali vsebujeta odvečne bajte (ne najmanjša kodiranja), pa se zavržejo kot protokolske napake.
- Razlaga okvirjev neposredno rabi pušter odziva brez kopiranja naložbe, zato povabilnik lahko bere okvir po okviru po vrstnem redu prihoda; ob neuspešnem razkodovanju se kazalec povabilnika ne premakne.
- Statusne kode pokrivajo uspeh, stremske postavke, konec strema, poslovno napako, kodo za preverjanje, neprijavljenost, pomanjkanje pooblastila, omejevanje hitrosti, neskončajanje funkcije, napačne vhodne parametre, preseženo omejitev paketa, notranjo napako in napako posrednika.
- Model napak loči statusne kode okvira od močno tipiziranih poslovnih napak; poslovne napake je mogoče samodejno pretvoriti z `?`, statusno kodo lahko vrnete golo ali z kodirano naložbo, status, ki ga vrne izvlačilec, pa se lahko pretvori v poljubno tip poslovne napake.
- Sočasni podklici v istem paketu delijo kontekst zahtevka. Privzeti izvlačilec se predpomni po tipu; ko več podklicev hkrati izvleče isti tip, se `from_ctx` izvede le enkrat, ostali čakajo in izkoristijo rezultat; neuspehek je prav tako izkoriščen, ko pa se naloga izvlačenja prekine, čakajoči prejemajo napako namesto da bi ostali v stalnem čakanju.
- `Ctx::attr` razkrije lastnosti zahtevka, ki jih pripne posrednik; zunanje izvedbe `Extract` po tem berejo lastnosti, jedro pa niti ne pozna poslovnih polj. Piškot za naprave, koda za preverjanje in zaupanja vredna IP klijenta so na voljo v [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) in [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Oviro pisanja glave se označi s podpisom na ravni prevajanja: če paket ne vsebuje klicev za pisanje glave, se glava odziva takoj izposreduje; če jih vsebuje, se najprej sočasno izvedejo vsi podklici, okvirji rezultatov običajnih klicev se začasno shranijo, glava odziva pa se združi in enkratno izposreduje ob koncu zadnjega klica za pisanje glave. Oviro poravna `Drop` pošiljalca klica, tako da se glava odziva izposreduje tudi, ko klic za pisanje glave povzroči paniko ali se prekliče.
- Klic se zapre po končnem okvirju; nadaljnje ponovne pošiljanje se zanemari.
- Stremski strežni vmesnik nenehno pošilja postavke prek `StreamTx`; ko odklop klijenta povzroči zaprtje osnovnega kanala, pošiljanje takoj vrne napako, poslovna naloga pa lahko konča.
- Vse stanje uporablja `Rc`, `Cell` in `RefCell`; ne uvaja medjedrskih zaklenov, atomskih operacij niti spakiranih futurejev.

## Uporaba

Naslednji primer ustreza `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Prikaz razdeljevalca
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

// V vsakem paketu se enkrat izvleče prijavljen uporabnik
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

// Prikaz poslovne napake
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Poslovna funkcija: `?` prenesе stanje izvlačila v `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Odmeva en UTF-8 parameter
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

`Extract::from_ctx` vrne `Result` cratea, `Ctx::extract` pa vrne `StatusErr`; pretvorbi na obeh mestih omogočata, da poslovne funkcije, ne glede na to, ali vrnejo `Result<T>` ali `Result<T, BizErr>`, neposredno uporabijo `?` za prenosenje.

## Vmesnik

- `RpcHandler`: `writes_head` in `call`, ki ju za vsak sklop funkcij izvede generirana koda.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; izvede `Handler`, se neposredno pripne na `Router::put`, lahko pa se nadalje naložijo plasti posrednikov.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` in `Ext`: pogodbena zahteva za privzete izvlačitelje in ovvojni tip za poslovne funkcije.
- `SetHeader`: doda glave odziva in prepiše statusno kodo. `SetCookie`: doda piškot.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, pošilja okvirje `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: statusne kode, nosilci napak, stanje izvlačitelja in vzdevnice rezultatov.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` in `decode_frame_li`: kodiranje in razkodovanje odzivnih okvirjev, pri čemer `FrameRef` brez kopiranja rabi virni pušter.
- `CallLi` in `RpcCfg`: zahtevek paketa in omejitve za število, dolžino in surovo telo zahtevka.
