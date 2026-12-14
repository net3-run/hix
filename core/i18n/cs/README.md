# hio_api_core

Postaveno na jednom jádru běhového prostředí hio a streamovém dávkovém jádru RPC [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), běží nad [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Jedna žádost PUT nese dávku volání zakódovaných formátem icode. Server na jádru přijímajícím připojení paralelně provede všechna podvolání a výsledky zapisuje do odpovědního toku s explicitním členěním na rámce v pořadí dokončení; jednotlivé volání mohou také průběžně posílat data. Když dávka obsahuje volání zapisující záhlaví odpovědi, záhlaví se odešle najednou až po dokončení posledního takového volání.

## Klíčové vlastnosti

- Tělo žádosti je typu `CallLi`; paralelní seznam uvádí pořadové číslo volání, číslo funkce a vstupní parametry zakódované formátem icode. Při dekódování se ověřuje shoda délek, že pořadová čísla volání nejsou 0 a nejsou duplicitní, a dále limity počtu paketů a bajtů. Tělo žádosti překračující limity je odmítnuto ještě před alokací paměti pro sloupcové dekódování.
- Odpovědní tok v rámci blokového těla HTTP používá explicitní rámce `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; pořadová čísla volání začínají na 1, hodnota 0 je rezervována pro chyby protokolu na úrovni dávky; analýza není závislá na hranicích rozdělování v transportní vrstvě; proměnně dlouhá celá čísla používají kompaktní LEB128, kódování překračující šířku celého čísla nebo nepoužívající nejkratší formu s redundantními bajty je odmítnuto jako chyba protokolu.
- Analýza rámců přímo využívá vyrovnávací paměť odpovědi bez kopírování užitečných dat; volající může číst rámce po jednom v pořadí jejich doručení; při selhání dekódování se kurzor volajícího neposouvá.
- Kódy stavu pokrývají úspěch, streamovanou položku, konec toku, obchodní chybu, ověřovací kód, nepřihlášení, neoprávněný přístup, omezení rychlosti, neexistující funkci, chybu vstupních parametrů, překročení limitu dávky, interní chybu a chybu middleware.
- Model chyb rozlišuje stavy frameworku a silně typizované obchodní chyby; obchodní chyby lze automaticky převádět pomocí `?`, kódy stavu lze vracet samostatně nebo s zakódovanou užitečnou datou, a stav vrácený extraktorem lze rovněž převést na libovolný typ obchodní chyby.
- Současná podvolání v rámci stejné dávky sdílejí kontext žádosti. Vlastní extraktory se ukládají do mezipaměti podle typu; když více podvolání současně extrahuje stejný typ, `from_ctx` se provede pouze jednou a ostatní čekají na výsledek a ho opětovně použijí; při selhání se výsledek také opětovně používá, a pokud je úloha extrakce zrušena, čekající úlohy obdrží chybu místo toho, aby zůstaly uvíznuté.
- `Ctx::attr` zpřístupňuje atributy žádosti připojené middleware; externí implementace `Extract` na jejich základě čtou atributy, aniž by jádro muselo znát jakákoli obchodní pole. Cookie pro zařízení, ověřovací kódy a důvěryhodné IP adresy klientů jsou v [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) a [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Bariéra zápisu záhlaví se označuje signaturou v době kompilace: když dávka neobsahuje volání zapisující záhlaví, záhlaví odpovědi se odešle okamžitě; když obsahuje, nejprve se paralelně provedou všechna podvolání, výsledné rámce běžných volání se dočasně uloží a po dokončení posledního volání zapisujícího záhlaví se záhlaví odpovědi sloučí a odešle najednou. Bariéru uzavírá `Drop` odesílatele volání; i když volání zapisující záhlaví vyvolá panic nebo bude zrušeno, záhlaví odpovědi lze stále odeslat.
- Volání se po odeslání ukončovacího rámce uzavře; další opakované odesílání se ignoruje.
- Streamovací rozhraní serveru průběžně posílá položky prostřednictvím `StreamTx`; když odpojení klienta způsobí uzavření podkladového kanálu, odesílání okamžitě vrátí chybu a obchodní úloha může ukončit.
- Všechny stavy používají `Rc`, `Cell` a `RefCell`; neintrodukují se zámky mezi jádry, atomické operace ani zabalené future.

## Použití

Následující příklad odpovídá souboru `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Ukázka distribuátoru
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

// V každé dávce se přihlášený uživatel extrahuje pouze jednou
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

// Ukázka obchodní chyby
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Obchodní funkce: `?` propisuje stav extraktoru do `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Zpětně odešle jeden parametr v UTF-8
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

`Extract::from_ctx` vrací `Result` daného crate, zatímco `Ctx::extract` vrací `StatusErr`; tyto dva přepočty umožňují obchodním funkcím bez ohledu na to, zda vracejí `Result<T>` nebo `Result<T, BizErr>`, přímo používat `?` k propojení chyb.

## Rozhraní

- `RpcHandler`: `writes_head` a `call`; generovaný kód implementuje distribuci pro každou skupinu funkcí.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementuje `Handler`, lze jej přímo připojit k `Router::put` a dále přidávat vrstvy middleware.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` a `Ext`: smlouva pro vlastní extraktory a obalový typ pro obchodní funkce.
- `SetHeader`: přidává záhlaví odpovědi a přepisuje kód stavu. `SetCookie`: přidává Cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, odesílá rámec `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: kódy stavu, nosič chyb, stav extraktoru a alias výsledku.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` a `decode_frame_li`: kódování a dekódování rámců odpovědi, přičemž `FrameRef` nulkopírově referuje na zdrojovou vyrovnávací paměť.
- `CallLi` a `RpcCfg`: dávka žádosti a limity počtu, délky a velikosti původního těla žádosti.
