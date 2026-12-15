[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angol](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Egyszerűsített kínai](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Egy nullamakrós szkennelő- és kódgeneráló eszköz az hio API-készlethez.

A szokásos könyvtárból beolvassa a Rust-forráskódot, meghatározza az összes olyan hálózati formátumú típust, amely elérhető a nyilvános aszinkron függvényekből, majd stabil Rust-diszpécser-t és böngészőbeli kódolási- és dekódolási modulokat állít elő, amelyek bájt szintjén kompatibilisek a Rust icode-akkal.

## Telepítés

```sh
cargo install --path gen
```

## Használat

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Paraméterek:

- `<api_dir>`: Az a könyvtár, amelyben `mod.rs` vagy `lib.rs` található; az alatta lévő minden nyilvános almodul egy útvonalcsoporthoz rendelt.
- `--rs`: A `func.rs`, a `mod.rs` és az egyes útvonalakhoz tartozó diszpécserfájlok kimeneti könyvtára.
- `--js`: A kódolási- és dekódolási modulok, az állandók és a `.d.ts`-deklarációk kimeneti könyvtára.
- `--runtime`: A frontend-runtime importútvonala, alapértelmezett érték: `./_.js`.
- `--icode-pkg`: A frontend icode-runtime csomaneve vagy forrásútvonala, alapértelmezett érték: `@i18n.site/icode`.
- `--bigint-type`: Olyan típusaliasok, amelyek az `u64n` vagy `i64n` BigInt kódoláshoz és dekódoláshoz rendelve használhatók; többször vagy vesszővel elválasztva is megadhatók.

## Szkennelési konvenciók

Az útvonalak az `api_dir` alatti nyilvános almodulok; egy modulon belüli minden nyilvános `async fn` egy interfészt képvisel, a paraméterek sorrendje pedig meghatározza a hálózati formátum szerinti sorrendet. Egy útvonal alatti beágyazott nyilvános modulok továbbra is ahhoz az útvonalcsoporthoz tartoznak.

A keretrendszer-paraméterek nem kerülnek be a frontend-aláírásokba:

- `&Ctx`.
- `SetCookie` és `SetHeader` — ha bármelyik megjelenik, az interfészt válaszfejlékek írására képesként jelölik.
- `Ext<T>` — a kérés kontextusából kinyerhető, és `Ext(Rc<T>)` formájában kerül átadásra.
- `StreamTx<T>` — az interfészt szerveroldali streamhívásként jelöli; a belépési típus `T`.

Minden egyéb paraméter üzleti bemeneti paraméter. A függvény `hio_api_core::Result<T>` vagy `hio_api_core::Result<T, E>` értéket ad vissza; a streamfüggvények `hio_api_core::Result<()>` vagy `hio_api_core::Result<(), E>` értéket adnak vissza. A hálózati szintű `Result<T, E>` bemeneti paramétereket vagy streamelemeket mindkét típusparaméterükkel együtt kell kifejezetten megadni, és `core::result::Result` formájában jelennek meg.

Az előállított artefaktumok elérési útjainak ASCII-kódolásúnak kell lenniük. Az ASCII szerinti kisbetűs alakba konvertálás után az elérési utakat mind a beépített fájlok, mind egymáshoz képest ellenőrizzük; a nem ASCII-kódolású elérési utak vagy az ütközések miatt a művelet még az első fájl kiírása előtt megszakad.

## Stabil függvényszámok

Az előállítás előtt betöltjük az előző `Func` enumot. A meglévő változatok megtartják a számukat; a törölt változatok `// Variant = Id,` megjegyzések formájában megmaradnak; az új változatok a legnagyobb korábbi szám után folytatódnak. A számokat soha nem rendeljük újra más függvényekhez, így a régi kliensek a canary-frissítések során is kompatibilisek maradnak. A számok kizárólag a kimeneti könyvtárban található `func.rs` fájlból származnak: ha ez hiányzik, miközben más előállított fájlok még jelen vannak, nem olvashatók vagy nem elemezhetők, az előállítás az újraszámítás helyett azonnal sikertelenül zárul; az újraszámítás kifejezett módja a teljes kimeneti könyvtár törlése.

## Bemeneti paraméterek beburkolása

A üzleti bemeneti paramétereket egységesen, egyetlen ponton dekódoljuk:

- Nincs üzleti bemeneti paraméter: a lekérdezés terhe üres.
- Az egyetlen üzleti bemenet egy struct: a struct-ot közvetlenül dekódoljuk.
- Az egyetlen üzleti bemenet egy skalár, konténer, tuple vagy enum, vagy több bemenet van: létrejön egy rejtett `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- A `&str` kölcsönzések megmaradnak, ezért a burkoló struct élettartamot hordoz; a `&[u8]` értéket `Vec<u8>` formájában tároljuk, és a hívás időpontjában kölcsönözzük vissza.
- A végén egymást követő `Option<T>` mezők automatikusan megkapják a `#[icode(default)]` attribútumot, így a régebbi kliensek elhagyhatják őket.

Minden útvonalhoz létrejön továbbá egy `RpcHandler` interfészt megvalósító `Service`, valamint egy `service()` konstruktor, amely a `Router::put` használatához szolgál.

## Típusok elérhetősége

A szkennelő végigköveti a `mod`, `use` és `pub use` utalásokat a bemeneti paraméterek, a visszatérési értékek, a streamelési elemek és az üzleti hibák mentén, figyelembe véve a munkaterületen belüli elérési útfüggéseket, és kizárólag az ténylegesen elérhető típusokat állítja elő.

- A generikus structokat és enumokat konkrét típusargumentumaik alapján monomorfizáljuk.
- A `type` aliasokat automatikusan kibontjuk; a `--bigint-type` segítségével megadott aliasok nem állítanak elő fájlokat, hanem közvetlenül a BigInt-kódolót használják.
- A mezőszintű `#[icode(skip)]`, `#[icode(default)]` és a literalis `#[icode(default = ...)]` attribútumok szinkronizálva vannak a sémával; a puszta `#[icode(default)]` csak akkor származtatható, ha a `Default::default()` statikusan reprodukálható.
- A konténerszintű és a mezőszintű `#[icode(...)]` attribútumok szigorúan kerülnek elemzésre; az ismeretlen attribútumok és a `default = ...` mindig hibát eredményeznek.
- A generálás akkor hibával zárul, ha megadja a forrásfájl és a sorszámt, amikor egy `Default` implementációt kézzel írtak, egy enum hiányzik a `#[default]` jelölő vagy többet tartalmaz, van `Result` mező, az alapértelmezett érték nem literál, egy explicit alapértelmezéssel nem rendelkező mező egy alapértelmezett mező után következik, vagy egy elérhető típus nem rendelkezik `Encode`/`Decode` derive-okkal.

## Frontend-artefaktumok

A frontend-artefaktumok tükrözik az `icode.js`-t:

- A többször visszatérő összetett kifejezéseket az `_e.js`-be és `_d.js`-be extrahálják, `/*#__PURE__*/` jelöléssel látva; az azonos hálózati formátumú típusok ugyanazon a névtéren belül közvetlenül újraküldik az első kódelőt.
- Minden névvel ellátott típus generál egy `<Name>E.js`-t és egy `<Name>D.js`-t.
- A struct mezőinek indexeit `export const Name = { field: 0 }` formában exportálják; az enum változatainak számozását hasonlóképpen exportálják.
- Minden útvonal generál egy `<route>.js`-t, amely a `req`-et és a `stream`-et importálja a `--runtime`-ból, és megköti a függvényszámot, a bemeneti kódolót, az eredmény dekódolóját és a hiba dekódolóját.
- A `ty.d.ts` deklarálná a structok nevezett tuple-jeit, a csak olvasható index-állandókat, az enum uniókat és a teheranyagot hordozó változatokat.
- A `///` dokumentációs megjegyzések átkerülnek a JS-be és a `.d.ts`-be, JSDoc formátumra konvertálva.

## Korlátozások

- A `HashMap`-nek és a `HashSet`-nek nincs icode-kódelője; használjon `BTreeMap`-ot és `BTreeSet`-et.
- A rekurzív típusokat elutasítják, mert a generált JS-kódelő nem tudja kifejezni a ciklusokat.
- A `&[u8]` bemeneteket a csomagoló structban `Vec<u8>`-ként dekódolják, majd meghíváskor újra kölcsönzik, mert az icode-nak nincs dekódolója kölcsönzött bájtszeletekhez.
- A `Cow` csak a `str`-t támogatja; az explicit élettartamok közül csak az `'_` megengedett, míg a `'static` és a nevezett élettartamok elutasítva vannak; a módosítható kölcsönzési bemenetek nem támogatottak.
- A `cfg` és a `cfg_attr` nem használható API-elemek, struct-mezők vagy enum-változatok feltételes korlátozására; a generátor nem tudja kiértékelni a célfunkciót a parancssorban, és hibaüzenetet ad a forráskód helyét megjelölve.
