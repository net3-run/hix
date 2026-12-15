# hio_api_core

Az hio egymagos futtatókörnyezetre és az [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) streaming batch RPC magjára épül, az [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) tetején.

Egyetlen PUT kérés egy icode-kódolt hívásokból álló batch-et hordoz. A szerver az összes alhívást egyidejűleg hajt végre azon a magon, amely fogadta a kapcsolatot, és az eredményeket explicit keretelésű válaszáramba írja a befejezési sorrendben; az egyes hívások folyamatosan is adatot juttathatnak. Ha a batch header-író hívásokat tartalmaz, a header-ek addig várakoznak, amíg az utolsó header-író hívás be nem fejeződik, majd együtt kerülnek kiküldésre.

## Főbb funkciók

- A kérés teste `CallLi`; a párhuzamos listák sorrendben a hívás sorszámozását, a függvény-azonosítót és az icode-kódolt bemeneti argumentumokat adják; dekódolás közben ellenőrizni kell, hogy a hosszuk megegyezik, a hívási sorszámozás nem nulla és egyedi, valamint a batch elemszám és bájt korlát betartott; a határt túllépő kérés testet az oszlopos dekódolás memóriafoglalása előtt elutasítják.
- A válaszáram explicit keretelést használ az HTTP darabolt testben: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; a hívási sorszámozás 1-től indul, 0 a batch-szintű protokollhibák számára fenntartva; az elemzés nem függ a transport-szintű csomaghatároktól; a változóhosszúságú egész számok kompakt LEB128-kódolást használnak, és a nem minimális kódolások, amelyek meghaladják az egész szám szélességét vagy redundáns bájtokat tartalmaznak, protokollhibaként elutasításra kerülnek.
- A keret-elemzés közvetlenül a válasz buffer-t használja payload-másolás nélkül, így a hívó az érkezési sorrendben olvashatja a kereteket. Dekódolási hiba esetén a hívó kurzora nem halad tovább.
- Az állapotkódok a következőket fedik le: siker, streaming belépés, stream vége, üzleti hiba, ellenőrzési kód, hitelesítetlen, nem engedélyezett, rátakorlátozott, nem található függvény, érvénytelen bemenet, batch korlát túllépése, belső hiba és middleware hiba.
- A hibamodell megkülönbözteti a keretrendszeri állapotot az erősen típusos üzleti hibáktól. Az üzleti hibák `?` segítségével automatikusan átkonvertálhatók; az állapotkódok nyers formában is visszaadhatók, vagy kódolt payload-ot tartalmazhatnak. A extractorok által visszaadott állapot bármilyen üzleti hibatípusba konvertálható.
- A ugyanabba a csomagba tartozó párhuzamos alhívások megosztják a kérelmi kontextust. Az egyedi kinyerítők típus szerint gyorsítótárazottak: ha több alhívás egyszerre kinyeri ugyanazt a típust, a `from_ctx` csak egyszer fut le, a többi pedig megvárja, hogy újrahasznosítsa az eredményt. A hibák hasonlóan megoszlanak; ha a kinyerítési feladatot megszakítják, a várakozók hibát kapnak, nem pedig végtelenségig fennakadnak.
- A `Ctx::attr` a köztestvények által rögzített kérelmi attribútumokat teszi közzé, így a külső `Extract` implementációk olvashatják azokat anélkül, hogy a magnak ismernie kellene bármely üzleti mezőt. Az eszközcookie-kat, az ellenőrzőkódokat és a megbízható kliens-IP-címeket a [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), a [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) és a [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) biztosítja.
- A fejléc-írási korlátot fordítási időben a jelvény alapján jelölik meg: ha a csomag nem tartalmaz fejléct írható hívásokat, a válasz-fejlécek azonnal kiküldésre kerülnek. Ha viszont igen, az összes alhívás először párhuzamosan fut le, a szokványos hívások eredménykeretei visszatartásra kerülnek, és amikor az utolsó fejléct írható hívás befejeződik, a fejlécek egyetlenben összeolvadnak és szabadon bocsátásra kerülnek. A korlátot a hívásküldő `Drop`-ja szavatolja, így a fejlécek akkor is szabadon bocsátásra kerülnek, ha egy fejléct írható hívás panikába kerül vagy megszakítják.
- Egy hívás a lezárókerete után befejeződik; a későbbi ismételt küldések figyelmen kívül hagyottak.
- A kiszolgálói oldali folyamatos interfész folyamatosan küldi a bejegyzéseket a `StreamTx` segítségével; ha egy kliens leköszönése bezárja az alapcsatornát, a küldés azonnal hibát ad vissza, lehetővé téve az üzleti feladat kilépését.
- Az összes állapot az `Rc`, a `Cell` és a `RefCell` használatát alkalmazza; nem vezetnek be magok közti zárolásokat, atomműveleteket vagy dobozolt jövőket.

## Használat

Az alábbi példa az `examples/rpc.rs` fájlhoz tartozik.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// A diszpécser bemutatása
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

// A bejelentkezett felhasználót adagonként egyszer kinyeri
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

// Bemutatja az üzleti hibákat
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Üzleti függvény: a `?` terjeszti a kinyerő állapotát a `Result<_, BizErr>` típusba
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

`Extract::from_ctx` a könyvtár `Result` típusát adja vissza; a `Ctx::extract` a `StatusErr` típusát adja vissza. Mindkét konverzió lehetővé teszi, hogy egy üzleti függvény a `?` operátorral közvetlenül terjeszsze a hibákat, függetlenül attól, hogy `Result<T>` vagy `Result<T, BizErr>` típusú eredményt ad vissza.

## Felületek

- `RpcHandler`: `writes_head` és `call`; a generált kód minden függvénycsoporthoz megvalósítja a dispatchelést.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; megvalósítja a `Handler` interfészt, és közvetlenül beépíthető a `Router::put` hívásba további middleware rétegekkel együtt.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` és `Ext`: a testre szabott kinyerők szerződése, valamint az üzleti függvények csomagoló típusa.
- `SetHeader`: hozzáadja a válasz fejléceit, és felülírja az állapotkódot. `SetCookie`: hozzáad egy sütit.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, amely elküld egy `StreamItem` keretet.
- `State`, `ApiErr`, `StatusErr`, `Result`: állapotkódok, hibatartók, kinyerő állapotai és eredmény-aliasok.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, valamint `decode_frame_li`: válasz keretek kódolása/dekódolása, ahol a `FrameRef` nullaköltséggel kölcsönzi a forrás puffert.
- `CallLi` és `RpcCfg`: kéréscsomag hívásszám, hossz és nyers kérés test mérete szerinti korlátokkal.
