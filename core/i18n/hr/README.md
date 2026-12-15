# hio_api_core

Izgrađen na hio jednojezgrenom runtimeu i jezgri striming batch RPC-a iz [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), nad [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Jedinstveni PUT zahtjev prenosi batch icode-kodiranih poziva. Poslužitelj paralelno izvršava sva podpoziva na jezgri koja je prihvatila vezu i upisuje rezultate u eksplicitno okvireni strim odgovora redom dovršavanja; pojedinačni pozivi također mogu kontinuirano slati podatke. Ako batch sadrži pozive koji pišu zaglavlja odgovora, zaglavlja se zadržavaju dok zadnji poziv koji piše zaglavlja ne dovrši, a zatim se šalju zajedno.

## Ključne značajke

- Tijelo zahtjeva je `CallLi`; paralelni popisi pritom redom daju redni broj poziva, ID funkcije i icode-kodirane ulazne argumente; tijekom dekodiranja provjerava se da su njihove duljine jednake, da redni brojevi poziva nisu nula i da su jedinstveni, te da je broj batcha i limitska granica bajtova poštovana; tijelo zahtjeva koje premašuje granice odbija se prije nego što kolonovski dekodiranje alokira memoriju.
- Strim odgovora koristi eksplicitno okvirenje unutar HTTP chunked tijela: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; redni brojevi poziva počinju od 1, pri čemu je 0 rezerviran za pogreške protokola na razini batcha; parsiranje ne ovisi o granicama paketa na sloju prijenosa; cijeli brovi varijabilne duljine koriste kompaktan LEB128, a ne-minimalne enkodiracije koje premašuju širinu cijelog broja ili koriste suvišne bajtove odbijaju se kao pogreške protokola.
- Parsiranje okvira izravno posuđuje bufer odgovora bez kopiranja podataka, što omogućuje pozivateljima čitanje okvira u redu dolaska. Pri neuspjehu dekodiranja kursor pozivatelja se ne pomiče.
- Statusni kodovi pokrivaju uspjeh, ulaz u strim, kraj strima, poslovnu pogrešku, kod provjere, neautentificirano, neovlašteno, ograničenje brzine, funkcija nije pronađena, nevažeći ulaz, premašena granica batcha, interna pogreška i pogreška middlewarea.
- Model pogreški razlikuje status frameworka od strogo tipiziranih poslovnih pogrešaka. Poslovne pogreške mogu se automatski pretvoriti s `?`; statusni kodovi mogu se vratiti golim ili s kodiranim podatkom. Status koji ekstraktori vrate također se može pretvoriti u bilo koji tip poslovne pogreške.
- Konkurentni podpozivi unutar iste serije dijele kontekst zahtjeva. Prilagođeni ekstraktori pohranjuju se u predmemoriju prema tipu: kada više podpoziva istodobno izvodi ekstrakciju istog tipa, `from_ctx` izvršava se samo jednom, a preostali čekaju da ponovno iskoriste rezultat. Pogreške se također dijele; ako se zadatak ekstrakcije otkaže, čekaoci primaju pogrešku umjesto da zauvijek ostanu u stanju čekanja.
- `Ctx::attr` omogućuje pristup atributima zahtjeva koje postavlja middleware, tako da vanjske implementacije `Extract` mogu čitati te podatke bez potrebe da jezgra zna za bilo koja poslovna polja. Uređajni kolačići, kodovi za provjeru i pouzdane IP adrese klijenata dostupni su putem [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) i [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Granična točka za ispis zaglavlja označava se pri kompilaciji na temelju potpisa: ako serija ne sadržava pozive koji ispisuju zaglavlja, zaglavlja odgovora šalju se odmah. Ako ih sadržava, svi se podpozivi najprije izvršavaju konkurentno, okviri rezultata običnih poziva zadržavaju se, a kada se završi posljednji poziv koji ispisuje zaglavlje, zaglavlja se spajaju i šalju u jednom potezu. Granična točka rješava se prilikom uništavanja predaje poziva, pa se zaglavlja i dalje šalju čak i ako poziv koji ispisuje zaglavlje izazove paniku ili se otkaže.
- Poziv se zatvara nakon okvira svog završetka; naknadne duplikate pošiljke zanemaruju se.
- Sučelje za strujni prijenos na strani poslužitelja kontinuirano šalje stavke putem `StreamTx`; kada prekid veze klijenta zatvori temeljni kanal, slanje odmah vraća pogrešku, omogućujući poslovnom zadatku da završi.
- Sva stanja koriste `Rc`, `Cell` i `RefCell`; ne uvode se zaključavanja između jezgri, atomarne operacije ni okosani futuresi.

## Upotreba

Primjer u nastavku odgovara datoteci `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstrira dispečer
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

// Izvadi prijavljenog korisnika jednom po paketu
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

// Primjer poslovnih pogrešaka
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Poslovna funkcija: `?` prenosi status ekstraktora u `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Vraća UTF-8 parametar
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

`Extract::from_ctx` vraća `Result` iz krate; `Ctx::extract` vraća `StatusErr`. Obje konverzije omogućuju da poslovna funkcija koristi `?` za izravno prenošenje pogrešaka, bez obzira na to vraća li `Result<T>` ili `Result<T, BizErr>`.

## Sučelja

- `RpcHandler`: `writes_head` i `call`; generirani kod implementira distribuciju za svaku skupinu funkcija.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementira `Handler` i može se izravno montirati na `Router::put` uz dodatne slojeve middlewarea.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` i `Ext`: ugovor za prilagođene ekstraktore i omotana vrsta za poslovne funkcije.
- `SetHeader`: dodaje zaglavlja odgovora i nadpisuje kod statusa. `SetCookie`: dodaje kolačić.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, koji šalje okvir `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: kodovi statusa, nositelji pogrešaka, status ekstraktora i sinonimi za rezultat.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` i `decode_frame_li`: kodiranje/dekodiranje okvira odgovora, pri čemu `FrameRef` posuđuje izvorni spremnik bez kopiranja.
- `CallLi` i `RpcCfg`: paket zahtjeva s ograničenjima broja poziva, duljine i veličine sirovog tijela zahtjeva.
