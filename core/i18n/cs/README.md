# hio_api_core

Postaveno na jednom jádře runtime hio a na streamovacím dávkovém RPC jádře z [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), nad [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Jedna požadavková metoda PUT přenáší dávku volání zakódovaných pomocí icode. Server souběžně provádí všechna podvolání na jádře, které přijalo spojení, a zapisuje výsledky do výstupního proudu s explicitním rámcováním v pořadí dokončení; jednotlivá volání mohou také průběžně odesílat data. Pokud dávka obsahuje volání zapisující záhlaví odpovědi, záhlaví se zadržují až do dokončení posledního volání zapisujícího záhlaví a poté se odešlou společně.

## Klíčové funkce

- Tělo požadavku je `CallLi`; paralelní seznamy postupně poskytují pořadové číslo volání, ID funkce a vstupní argumenty zakódované pomocí icode; během dekódování se ověřuje, že se jejich délky shodují, pořadová čísla volání jsou nenulová a jedinečná a že je dodržován počet prvků v dávce i limit počtu bajtů; tělo požadavku překračující limit je odmítnuto ještě před alokací paměti při sloupcovém dekódování.
- Výstupní proud používá explicitní rámcování uvnitř rozděleného těla HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; pořadová čísla volání začínají hodnotou 1, přičemž 0 je rezervováno pro chyby protokolu na úrovni dávky; zpracování není závislé na hranicích paketů transportní vrstvy; celé čísla s proměnnou délkou používají kompaktní LEB128 a neoptimální kódy, které překračují šířku celého čísla nebo používají nadbytečné bajty, jsou odmítnuty jako chyby protokolu.
- Zpracování rámců přímo využívá vyrovnávací paměť odpovědi bez kopírování užitečných dat, což volajícím umožňuje číst rámce v pořadí jejich příchodu. Při selhání dekódování se kurzor volajícího neposune.
- Kódy stavu zahrnují úspěch, vstup do streamu, konec streamu, obchodní chybu, ověřovací kód, neověřený stav, neoprávněný přístup, omezení rychlosti, nenalezenou funkci, neplatný vstup, překročení limitu dávky, interní chybu a chybu middleware.
- Model chyb rozlišuje mezi stavem frameworku a silně typizovanými obchodními chybami. Obchodní chyby lze automaticky převádět pomocí `?`; kódy stavu lze vracet samostatně nebo s zakódovanou užitečnou datovou částí. Stav vrácený extraktory lze rovněž převést na libovolný typ obchodní chyby.
- Souběžná podvolání v rámci stejné dávky sdílejí kontext požadavku. Vlastní extraktory se ukládají do mezipaměti podle typu: když několik podvolání současně extrahuje stejný typ, `from_ctx` se spustí pouze jednou a zbývající čekají na opětovné použití výsledku. Stejně tak se sdílejí i chyby; pokud je úloha extrakce zrušena, čekající operace obdrží chybu místo toho, aby uvízly na neurčito.
- `Ctx::attr` zpřístupňuje atributy požadavku namontované middleware, takže externí implementace `Extract` je mohou číst, aniž by jádro muselo znát jakákoli oborová pole. Soubory cookie zařízení, ověřovací kódy a důvěryhodné IP adresy klientů poskytují rozhraní [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) a [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) respektive.
- Bariéra pro zápis hlaviček se určuje v čase kompilace podle podpisu: pokud dávka neobsahuje žádná volání zapisující hlavičky, odesílají se hlavičky odpovědi okamžitě. Pokud je nějaké volání takové přítomno, nejprve se souběžně provedou všechna podvolání, výstupní rámce běžných volání se zadrží a po dokončení posledního volání zapisujícího hlavičky se hlavičky sloučí a odešlou najednou. Bariéra se vyřeší při `Drop` odesílatele volání, takže hlavičky se odešlou i v případě, že volání zapisující hlavičky vyvolá paniku nebo bude zrušeno.
- Volání se po odeslání ukončovacího rámce uzavře; následná duplicitní odeslání jsou ignorována.
- Serverové streamovací rozhraní průběžně odesílá položky prostřednictvím `StreamTx`; když odpojení klienta uzavře podkladový kanál, odeslání okamžitě vrátí chybu, což umožní oborové úloze ukončit se.
- Veškerý stav využívá `Rc`, `Cell` a `RefCell`; nezavádějí se žádné zámky mezi jádry, atomární operace ani zabalené future.

## Použití

Níže uvedený příklad odpovídá souboru `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstruje dispatcher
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

// Vytahuje přihlášeného uživatele jednou na dávku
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

// Ukazuje obchodní chyby
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Obchodní funkce: `?` přenáší stav extraktoru do `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Zpětně odešle UTF-8 parametr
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

`Extract::from_ctx` vrací `Result` tohoto crate; `Ctx::extract` vrací `StatusErr`. Obě konverze umožňují obchodní funkci použít `?` k přímému přenosu chyb, ať již vrací `Result<T>`, nebo `Result<T, BizErr>`.

## Rozhraní

- `RpcHandler`: `writes_head` a `call`; generovaný kód implementuje dispatch pro každou skupinu funkcí.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementuje `Handler` a lze jej přímo namontovat na `Router::put` s dalšími vrstvami middleware naskládanými navrch.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` a `Ext`: smlouva pro vlastní extraktory a obalový typ pro obchodní funkce.
- `SetHeader`: doplní záhlaví odpovědi a přepíše stavový kód. `SetCookie`: doplní cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, který odešle rámec `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: stavové kódy, nosiče chyb, stav extraktoru a aliasy výsledků.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` a `decode_frame_li`: kódování/dekodování rámce odpovědi, přičemž `FrameRef` půjčuje zdrojový buffer bez kopírování.
- `CallLi` a `RpcCfg`: dávka požadavků s limity počtu volání, délky a velikosti neupraveného těla požadavku.
