# hio_api_core

Postavené na jednovláknovom runtime hio a jadre pre prúdové dávkové RPC [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), implementované nad [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Jedna požiadavka PUT nesie dávku volaní zakódovaných v icode. Server na jadre, ktoré prijalo spojenie, paralelne vykoná všetky podvolania a výsledky zapisuje do explicitne rámčekovanej odozvy v poradí dokončenia; jednotlivé volania môžu priebežne posielať údaje. Ak dávka obsahuje volanie na zápis hlavičky odozvy, hlavička sa odošle jednotne až po dokončení posledného takéhoto volania.

## Kľúčové vlastnosti

- Telo požiadavky má typ `CallLi`. V paralelnom zozname sa pre každé volanie uvádza poradové číslo, číslo funkcie a vstupné parametre zakódované v icode. Pri dekódovaní sa overuje zhoda dĺžok, že poradové číslo volania nie je 0 a nie je duplicitné, ako aj počet volaní v dávke a horná hranica počtu bajtov. Telo požiadavky, ktoré prekračuje tieto limity, sa odmietne ešte pred alokáciou pamäte pri riadkovom dekódovaní.
- Odozva v rámci blokovanej časti HTTP používa explicitné rámčeky `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`. Poradové čísla volaní začínajú hodnotou 1, pričom 0 je vyhradené pre chyby protokolu na úrovni dávky. Analýza nie je závislá od hraníc segmentácie transportnej vrstvy. Premenné dĺžky sa kódujú kompaktným LEB128; kódovanie, ktoré prekračuje bitovú šírku celočíselnej hodnoty alebo používa zbytočné bajty, sa považuje za chybu protokolu a odmieta sa.
- Analýza rámčekov priamo využíva vyrovnávaciu pamäť odozvy bez kopírovania užitočného zaťaženia a volajúci ich môže čítať postupne podľa poradia doručenia. V prípade chyby dekódovania sa kurzor volajúceho neposúva.
- Kódy stavu zahŕňajú úspech, prúdovú položku, koniec prúdu, aplikačnú chybu, overovací kód, neprihlásenie, nedostatok oprávnení, obmedzenie rýchlosti, neexistujúcu funkciu, chybu vstupných parametrov, prekročenie limitu dávky, internú chybu a chybu middleware.
- Model chýb rozlišuje medzi stavmi rámca a silno typizovanými aplikačnými chybami. Aplikačné chyby možno automaticky prevádzať pomocou `?`, kódy stavu možno vrátiť samostatne alebo spolu s zakódovaným zaťažením, a stav vrátený extraktorom možno tiež previesť na ľubovoľný typ aplikačnej chyby.
- Paralelné podvolania v rovnakej dávke zdieľajú kontext požiadavky. Vlastné extraktory sa ukladajú do vyrovnávacej pamäte podľa typu. Keď viac podvolaní súčasne extrahuje rovnaký typ, `from_ctx` sa vykoná iba raz a zvyšné čakajú a výsledok opätovne použijú. Rovnaké správanie platí aj pri chybe; ak sa úloha extrakcie zruší, čakajúce volania dostanú chybu namiesto toho, aby zostali navždy zablokované.
- `Ctx::attr` poskytuje prístup k atribútom požiadavky namontovaným middleware. Implementácie `Extract` mimo jadra podľa toho čítajú atribúty, pričom jadro nepozná žiadne aplikačné polia. Zariadeniové súbory cookie, overovacie kódy a dôveryhodné IP adresy klientov sú implementované v [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) a [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Bariéra zápisu hlavičky sa označuje podpisom počas kompilácie: ak dávka neobsahuje žiadne volanie na zápis hlavičky, hlavička odozvy sa odošle okamžite. Ak takéhoto volanie obsahuje, najprv sa paralelne vykonajú všetky podvolania, rámčeky s výsledkami bežných volaní sa dočasne uložia, a po dokončení posledného volania na zápis hlavičky sa hlavičky odozvy zlúčia a odošlú naraz. Bariéru uzatvára `Drop` odosielateľa volania, takže hlavička odozvy sa odošle aj v prípade panicu alebo zrušenia volania na zápis hlavičky.
- Volanie sa po doručení záverečného rámčeka uzavrie a ďalšie opakované odosielania sa ignorujú.
- Prúdové rozhranie servera nepretržite posiela položky prostredníctvom `StreamTx`. Keď odpojenie klienta uzavrie podkladový kanál, odosielanie okamžite vráti chybu a aplikačná úloha sa môže ukončiť.
- Na všetky stavy sa používajú `Rc`, `Cell` a `RefCell`, pričom sa nevyžadujú zámky medzi jadrami, atomárne operácie ani zabalené future.

## Použitie

Nasledujúci príklad zodpovedá súboru `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Ukážka distribútora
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

// Pri každej dávke sa raz extrahuje prihlásený používateľ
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

// Ukážka aplikačnej chyby
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Aplikačná funkcia: `?` prenáša stav extraktora do `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Odošle späť jeden parameter v UTF-8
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

`Extract::from_ctx` vráti `Result` daného crate, zatiaľ čo `Ctx::extract` vráti `StatusErr`. Tieto dva prevody umožňujú aplikačným funkciám bez ohľadu na to, či vráťajú `Result<T>`, alebo `Result<T, BizErr>`, používať `?` na priame prenosy chýb.

## Rozhrania

- `RpcHandler`: `writes_head` a `call`; generovaný kód implementuje distribúciu pre každú skupinu funkcií.
- `RpcService`: `new`, `with_cfg` a `with_batch_limit`; implementuje `Handler`, možno ho priamo namontovať na `Router::put` a ďalej pridávať vrstvy middleware.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` a `Ext`: zmluva pre vlastné extraktory a obalové typy určené aplikačným funkciám.
- `SetHeader`: pridáva hlavičky odozvy a prepisuje kód stavu. `SetCookie`: pridáva súbory cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, ktorý posiela rámčeky typu `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: aliasy pre kódy stavu, nosiče chýb, stavy extraktorov a výsledky.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` a `decode_frame_li`: kódovanie a dekódovanie rámčekov odozvy; `FrameRef` pritom bez kopírovania požičiava údaje zo zdrojovej vyrovnávacej pamäte.
- `CallLi` a `RpcCfg`: dávka požiadaviek a limity počtu, dĺžky a pôvodného tela požiadavky.
