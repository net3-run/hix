[![licència](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglès](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Xinès simplificat](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Una eina d'escaneig i generació de codi sense macros per a la pila d'API hio.

Llegeix el codi font de Rust des d'un directori convencional, resol tots els tipus de format de sèrie accessibles des de funcions async públiques i genera un distribuïdor Rust estable, juntament amb mòduls de codificació/descodificació per al navegador que són compatibles a nivell de bytes amb icode de Rust.

## Instal·lació

```sh
cargo install --path gen
```

## Ús

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Paràmetres:

- `<api_dir>`: El directori que conté `mod.rs` o `lib.rs`; cada submòdul públic que hi ha sota es correspon amb un grup de rutes.
- `--rs`: Directori de sortida per a `func.rs`, `mod.rs` i els fitxers distribuïdors per ruta.
- `--js`: Directori de sortida per als mòduls de codificació/descodificació, les constants i les declaracions `.d.ts`.
- `--runtime`: Ruta d'importació del temps d'execució del frontend; per defecte, `./_.js`.
- `--icode-pkg`: Nom del paquet o ruta d'origen del temps d'execució icode del frontend; per defecte, `@i18n.site/icode`.
- `--bigint-type`: Aliases de tipus a mapejar a la codificació/descodificació de BigInt `u64n` o `i64n`; es poden especificar diverses vegades o separats per comes.

## Convencions d'escaneig

Les rutes són submòduls públics dins de `api_dir`; cada `async fn` pública d'un mòdul constitueix una interfície, i l'ordre dels paràmetres defineix l'ordre del format de sèrie. Els mòduls públics anidats dins d'una ruta es mantenen dins d'aquest grup de rutes.

Els paràmetres del marc de treball s'exclouen de les signatures del frontend:

- `&Ctx`.
- `SetCookie` i `SetHeader`: si n'apareix algun, la interfície es marca com a escriptora d'encapçalaments de resposta.
- `Ext<T>`: s'extreu del context de la sol·licitud i es passa com a `Ext(Rc<T>)`.
- `StreamTx<T>`: marca la interfície com a crida de transmissió del costat del servidor; el tipus d'entrada és `T`.

Tots els altres paràmetres són paràmetres d'entrada de negoci. La funció retorna `hio_api_core::Result<T>` o `hio_api_core::Result<T, E>`; les funcions de transmissió retornen `hio_api_core::Result<()>` o `hio_api_core::Result<(), E>`. Els paràmetres d'entrada o els elements de transmissió de tipus `Result<T, E>` a nivell de sèrie han d'especificar explícitament tots dos paràmetres de tipus i es representen com a `core::result::Result`.

Les rutes dels artefactes generats han de ser ASCII. Després de convertir les rutes a minúscules segons ASCII, es comprova que no hi hagi duplicats respecte dels fitxers integrats ni entre elles mateixes; les rutes que no siguin ASCII o els conflictes provoquen l'abandonament abans d'escriure cap fitxer.

## Numeració estable de les funcions

Abans de la generació, es llegeix l'enumeració `Func` anterior. Les variants existents conserven els seus números; les variants eliminades es mantenen com a comentaris `// Variant = Id,`; les variants noves continuen després del número històric més alt. Els números no es reassignen mai a altres funcions, de manera que els clients antics continuen sent compatibles durant les actualitzacions canari. Els números només provenen de `func.rs` del directori de sortida: si aquest fitxer falta mentre encara hi ha altres fitxers generats presents, no legibles o no analitzables, la generació falla directament en lloc de renumerar; esborrar tot el directori de sortida és l'única manera explícita de renumerar.

## Embolcallament dels paràmetres d'entrada

Els paràmetres d'entrada de negoci es descodifiquen de manera uniforme en un únic punt:

- No hi ha paràmetres d'entrada de negoci: la càrrega útil de la sol·licitud és buida.
- L'únic paràmetre d'entrada de negoci és una estructura: l'estructura es descodifica directament.
- L'únic paràmetre d'entrada de negoci és un escalar, un contenidor, una tupla o una enumeració, o bé hi ha múltiples entrades: es genera una estructura oculta `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- Els préstecs de tipus `&str` es conserven, de manera que l'estructura d'embolcall porta un termini de vida; `&[u8]` s'emmagatzema com a `Vec<u8>` i es torna a prendre com a préstec en el moment de la crida.
- Els camps consecutius finals de tipus `Option<T>` reben automàticament `#[icode(default)]`, de manera que els clients antics poden ometre'ls.

Cada ruta també genera un `Service` que implementa `RpcHandler` i un constructor `service()` per utilitzar-lo amb `Router::put`.

## Alcançabilitat dels tipus

L'escàner rastreja `mod`, `use` i `pub use` al llarg dels paràmetres d'entrada, els valors de retorn, les entrades de transmissió i els errors de negoci, cobrint les dependències de ruta dins de l'espai de treball, i només genera els tipus realment accessibles.

- Les estructures i enumeracions genèriques es monomorfitzen segons els seus arguments de tipus concrets.
- Les àlies de tipus `type` s'expandeixen automàticament; les àlies especificades mitjançant `--bigint-type` no generen fitxers i utilitzen directament el codificador BigInt.
- Les `#[icode(skip)]`, `#[icode(default)]` i el literal `#[icode(default = ...)]` a nivell de camp es sincronitzen amb l'esquema; un simple `#[icode(default)]` només es deriva d'un `Default::default()` que es pugui reproduir estàticament.
- Tant les `#[icode(...)]` a nivell de contenidor com les de nivell de camp s'analitzen estrictament; els atributs desconeguts i `default = ...` sempre produeixen errors.
- La generació falla mostrant el fitxer font i el número de línia quan una implementació de `Default` està escrita a mà, quan a un enum li falta `#[default]` o en té múltiples, quan hi ha un camp de tipus `Result`, quan el valor per defecte no és un literal, quan un camp sense un per defecte explícit segueix un camp amb per defecte, o quan un tipus accessible no té els derivats `Encode`/`Decode`.

## Artefactes del frontend

Els artefactes del frontend reflecteixen `icode.js`:

- Les expressions compostes repetides s'extreuen a `_e.js` i `_d.js`, marcades amb `/*#__PURE__*/`; els tipus amb formats de sèrie idèntics dins del mateix espai de noms reexporten directament el primer còdec.
- Cada tipus amb nom genera `<Name>E.js` i `<Name>D.js`.
- Els índexs dels camps d'una estructura s'exporten com `export const Name = { field: 0 }`; els números de les variants d'un enum s'exporten de manera similar.
- Cada ruta genera `<route>.js`, important `req` i `stream` de `--runtime`, i vinculant el número de la funció, el codificador d'entrada, el descodificador de resultats i el descodificador d'errors.
- `ty.d.ts` declara tuples anomenades d'estructures, constants d'índex de només lectura, unions d'enum i variants que porten càrrega útil.
- Els comentaris de documentació `///` es transmeten al JS i al `.d.ts`, convertits a JSDoc.

## Limitacions

- `HashMap` i `HashSet` no tenen cap còdec icode; utilitzeu `BTreeMap` i `BTreeSet` en el seu lloc.
- Els tipus recursius es rebutgen perquè el còdec JS generat no pot expressar cicles.
- Les entrades de tipus `&[u8]` es descodifiquen com a `Vec<u8>` a l'estructura envoltant i es torna a prendre el préstec en el moment de la crida, perquè icode no té cap descodificador per a talls de bytes prestats.
- `Cow` admet només `str`; els lifetimes explícits només permeten `'_`, mentre que `'static` i els lifetimes amb nom es rebutgen; les entrades de préstec mutable no són compatibles.
- `cfg` i `cfg_attr` no es poden utilitzar per condicionar elements de l'API, camps d'estructures o variants d'enum; el generador no pot avaluar la característica objectiu des de la línia d'ordres i informarà d'un error amb la ubicació del codi font.
