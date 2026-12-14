# hio_api_core

Az hio egyetlen magos futtatókörnyezete és az [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) folyamatos kötegelt RPC-magja alapján épült keretrendszer, amely a [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) tetején áll.

Egy PUT-kérés egy icode-kódolású hívások kötegét tartalmazza. A szerver a kapcsolatot fogadó magon párhuzamosan végrehajtja az összes alhívást, majd az eredményeket a befejezési sorrendben írja egy expliciten keretezett válaszfolyamba; egyes hívások folyamatosan is küldhetnek adatot. Ha a köteg tartalmaz fejet író hívást, a válaszfejet csak az utolsó ilyen hívás befejezése után adják ki egységesen.

## Főbb jellemzők

- A kérés törzse `CallLi`, a párhuzamos lista külön-külön megadja a hívás sorszámát, a függvény azonosítóját és az icode-kódolású bemeneti paramétereket. A dekódolás során ellenőrzik a hosszak egyezését, hogy a hívásszámok nem 0 és nem ismétlődnek, valamint a kötegszám és a bájtkorlát betartását; a korlátot meghaladó kéréstörzset már a listás dekódolás memóriakialakítása előtt elutasítják.
- A válaszfolyam az HTTP tömbösített testben explicit `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` kereteket használ. A hívás sorszámai 1-től indulnak, a 0-ot a kötegszintű protokollhibák számára tartják fent. A visszafejtés nem függ a szállítási réteg csomaghatáraitól. A változó hosszúságú egész számok tömör LEB128-kódolást használnak; az egész szám szélességét meghaladó vagy felesleges bájtokat tartalmazó, nem minimális kódolást protokollhibaként utasítják el.
- A keretvisszafejtés közvetlenül a válaszpuffert használja, nem másolja át a terhelést, így a hívó a beérkezési sorrendben, keretenként olvashat. Dekódolási hiba esetén a hívó kurzora nem mozog.
- Az állapotkódok a sikert, a folyamatos elemet, a folyamat végét, az üzleti hibát, az ellenőrző kódot, a bejelentkezés hiányát, a jogosultság hiányát, a terheléskorlátozást, a nem létező függvényt, a bemeneti paraméter hibáját, a kötegtúllépést, a belső hibát és a közvetítőprogram hibáját fedik le.
- A hibamodell megkülönbözteti a keretrendszer állapotát az erősen típusos üzleti hibáktól. Az üzleti hibák a `?`-vel automatikusan konvertálhatók, az állapotkódokat nyers formában vagy kódolt terheléssel is vissza lehet adni, az extraktor által visszatérített állapot pedig tetszőleges üzleti hibatípusba konvertálható.
- Egy köteg párhuzamos alhívásai megosztják a kérés kontextusát. Az egyéni extraktorokat típusonként gyorsítótárazzák: ha több alhívás egyszerre nyer ki ugyanazt a típust, a `from_ctx` csak egyszer fut, a többiek megvárják és újrahasznosítják az eredményt; hiba esetén szintén újrahasznosítás történik, és ha az extrakciós feladatot megszakítják, a várakozók hibát kapnak, nem maradnak függőben.
- A `Ctx::attr` a közvetítőprogramok által rögzített kérésattribútumokat teszi elérhetővé; a külső `Extract`-implementációk ezek alapján olvassák az attribútumokat, a mag pedig nem ismer semmilyen üzleti mezőt. Az eszköz cookie-ja, az ellenőrzőkód és a megbízható kliens IP-cím a [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), a [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) és a [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) modulban található.
- A fejet író korlátot fordítási idejű aláírás jelöli: ha a köteg nem tartalmaz fejet író hívást, a válaszfejet azonnal kiadják; ha tartalmaz, először párhuzamosan végrehajtják az összes alhívást, az egyszerű hívások eredménykereteit átmenetileg tárolják, majd az utolsó fejet író hívás befejezésekor egyesítik a válaszfejet és egyszerre adják ki. A korlátot a hívás küldőjének `Drop`-kezelője zárja le, így a fejet író hívás panic-je vagy megszakítása esetén is kiadható a válaszfej.
- A hívás a befejező keret után bezárul; a későbbi ismételt küldések figyelmen kívül maradnak.
- A szerver folyamatos interfész a `StreamTx` segítségével küld elemeket folyamatosan; ha a kliens elszakad, és emiatt az alatta lévő csatorna bezárul, a küldés azonnal hibát ad vissza, így az üzleti feladat kiléphet.
- Minden állapotot `Rc`, `Cell` és `RefCell` segítségével tartanak, nem vezetnek be magok közötti zárolást, atomműveletet vagy dobozolt future-t.

## Használat

Az alábbi példa az `examples/rpc.rs` fájlnak felel meg.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Példa diszpécserekre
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

// Minden kötegben egyszer kinyerjük a bejelentkezett felhasználót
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

// Példa üzleti hibára
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Üzleti függvény: a `?` áttetszően továbbítja az extraktor állapotát a `Result<_, BizErr>`-be
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Visszaad egy UTF-8 paramétert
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

Az `Extract::from_ctx` a crate saját `Result` típusát adja vissza, a `Ctx::extract` pedig `StatusErr`-t; a két konverzió lehetővé teszi, hogy az üzleti függvények akár `Result<T>`, akár `Result<T, BizErr>` visszatérési típussal a `?` operátort közvetlenül használva tudják továbbadni az állapotot.

## Interfészek

- `RpcHandler`: `writes_head` és `call`; a generált kód valósítja meg az egyes függvénycsoportok diszpécserezését.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; megvalósítja a `Handler` interfészt, közvetlenül csatolható a `Router::put`-hoz, és további közvetítőprogramrétegekkel bővíthető.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` és `Ext`: az egyéni extraktorok szerződése és az üzleti függvényekhez használt csomagolótípus.
- `SetHeader`: válaszfejek hozzáadása és az állapotkód felülírása. `SetCookie`: cookie-k hozzáadása.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, amely `StreamItem` kereteket küld.
- `State`, `ApiErr`, `StatusErr`, `Result`: állapotkódok, hibatartalmak, extraktorállapotok és eredmény-aliasok.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` és `decode_frame_li`: a válaszkeretek kódolása és visszafejtése, ahol a `FrameRef` nullaköltséggel használja a forráspuffert.
- `CallLi` és `RpcCfg`: a kérésköteg, valamint a darabszám, hossz és az eredeti kéréstörzs felső korlátjai.
