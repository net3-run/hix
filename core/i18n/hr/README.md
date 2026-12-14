# hio_api_core

RPC jezgro za strujnu grupnu obradu temeljeno na jednojezgrenom hio runtimeu i [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) formatu, izgrađeno na [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Jedan PUT zahtijev nosi skup poziva kodiranih u icode formatu. Poslužitelj paralelno izvršava sve podpozive na jezgri koja prima vezu te rezultate zapisuje u eksplicitno okvirirani tok odgovora redoslijedom dovršetka; pojedinačni poziv može i kontinuirano slati podatke. Ako skup sadrži poziv za zapisivanje zaglavlja odgovora, zaglavlje odgovora šalje se tek nakon što se završi posljednji takav poziv.

## Ključne značajke

- Tijelo zahtijeva je `CallLi`, a paralelni popisi odvojeno navode redni broj poziva, broj funkcije i ulazne parametre kodirane u icode formatu. Tijekom dekodiranja provjerava se podudarnost duljina, da redni brojevi poziva nisu 0 i ne ponavljaju se, te ograničenja za broj skupova i broj bajtova; tijela zahtijeva koja prekorače granice odbijaju se prije dodjele memorije pri stupčastom dekodiranju.
- Tok odgovora unutar HTTP blokiranog tijela koristi eksplicitne okvire `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; redni brojevi poziva počinju od 1, a 0 rezerviran je za protokolarne pogreške na razini skupa; parsiranje ne ovisi o granicama paketa na transportnom sloju; varijabilni cijeli brojevi koriste kompaktni LEB128, a kodiranja koja prekorače širinu cijelog broja ili koriste suvišne bajtove (neminimalna kodiranja) odbijaju se kao protokolarne pogreške.
- Parsiranje okvira izravno posuđuje predmemoriju odgovora bez kopiranja korisnog tereta; pozivatelj može čitati okvir po okvir u redoslijedu pristizanja; kod neuspjelog dekodiranja pokazivač pozivatelja ne pomiče se.
- Kodovi stanja obuhvaćaju uspjeh, strujni unos, kraj toka, poslovnu pogrešku, provjeru valjanosti, neovlašten pristup, nedostatak ovlasti, ograničavanje brzine, nepostojeću funkciju, pogrešku ulaznih parametara, prekoračenje skupa, internu pogrešku i pogrešku middlewarea.
- Model pogrešaka razlikuje stanje okvira od tipiziranih poslovnih pogrešaka; poslovne pogreške mogu se automatski pretvoriti pomoću `?`, a kodovi stanja mogu se vratiti sami ili s kodiranim korisnim teretom; stanje koje ekstraktor vrati također se može pretvoriti u bilo koju vrstu poslovne pogreške.
- Paralelni podpozivi unutar istog skupa dijele kontekst zahtijeva. Prilagodljivi ekstraktori predmemoriraju se prema tipu; kada više podpoziva istodobno izvodi ekstrakciju istog tipa, `from_ctx` izvršava se samo jednom, ostali čekaju i ponovno koriste rezultat; neuspjeh se također ponovno koristi, a ako se zadatak ekstrakcije otkaže, čekaoci primaju pogrešku umjesto da ostanu blokirani.
- `Ctx::attr` izlaže atribute zahtijeva koje je postavio middleware; vanjske implementacije `Extract` na temelju toga čitaju atribute, a jezgra ne mora znati ni jedno poslovno polje. Uređajni kolačići, provjere valjanosti i pouzdane IP adrese klijenata nalaze se u [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) i [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Barijera za zapisivanje zaglavlja označena je potpisom iz vremena kompajliranja: ako skup ne sadrži poziv za zapisivanje zaglavlja, zaglavlje odgovora šalje se odmah; ako ga sadrži, najprije se paralelno izvršavaju svi podpozivi, a okviri s rezultatima običnih poziva privremeno se pohranjuju; kada se završi posljednji poziv za zapisivanje zaglavlja, zaglavlja odgovora spajaju se i šalju u jednom potezu. Barijeru obrađuje `Drop` slatelja poziva, pa se zaglavlje odgovora može poslati čak i ako poziv za zapisivanje zaglavlja izazove panic ili ga se otkaže.
- Poziv se zatvara nakon završnog okvira; naknadne ponovljene poruke zanemaruju se.
- Strujno sučelje poslužitelja kontinuirano šalje unose putem `StreamTx`; kada prekidanje klijenta dovede do zatvaranja temeljnog kanala, slanje odmah vraća pogrešku, pa poslovni zadatak može završiti.
- Za sva stanja koriste se `Rc`, `Cell` i `RefCell`; ne uvode se zaključavanje između jezgri, atomske operacije ni futurei na heapu.

## Upotreba

Sljedeći primjer odgovara datoteci `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstracija distributera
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

// Za svaku grupu jednom se izdvaja prijavljeni korisnik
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

// Demonstracija poslovne pogreške
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Poslovna funkcija: `?` pročišćava stanje ekstraktora u `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Ponovno šalje jedan UTF-8 parametar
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

`Extract::from_ctx` vraća `Result` iz ovog paketa, a `Ctx::extract` vraća `StatusErr`; te dvije konverzije omogućuju da se poslovne funkcije, bez obzira vraćaju li `Result<T>` ili `Result<T, BizErr>`, izravno koriste s `?` za pročišćavanje pogrešaka.

## Sučelja

- `RpcHandler`: `writes_head` i `call`; generirani kod implementira distribuciju za svaku skupinu funkcija.
- `RpcService`: `new`, `with_cfg` i `with_batch_limit`; implementira `Handler` i može se izravno povezati s `Router::put`, uz mogućnost daljnjeg dodavanja slojeva middlewarea.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` i `Ext`: ugovor za prilagodljive ekstraktore i omotački tipovi za poslovne funkcije.
- `SetHeader`: dodaje zaglavlja odgovora i prebacuje kodove stanja. `SetCookie`: dodaje kolačiće.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, šalje okvire `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: kodovi stanja, nositelji pogrešaka, stanja ekstraktora i aliasi za rezultate.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` i `decode_frame_li`: kodiranje i dekodiranje okvira odgovora, pri čemu `FrameRef` bez kopiranja posuđuje izvornu predmemoriju.
- `CallLi` i `RpcCfg`: skup zahtijeva te ograničenja za broj, duljinu i izvorno tijelo zahtijeva.
