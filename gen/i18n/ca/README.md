[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglès](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Xinès simplificat](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Eina d'escaneig sense macros i de generació de codi per a la pila tecnològica de l'API hio.

Llegeix el codi font de Rust del directori convencionat, analitza tots els tipus de format lineal accessibles a partir de les funcions asíncrones públiques i genera un distribuïdor de Rust estable, així com un mòdul de codificació i descodificació per a navegadors compatible a nivell de bytes amb l'icode de Rust.

## Instal·lació

```sh
cargo install --path gen
```

## Ús

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Paràmetres:

- `<api_dir>`: directori que conté `mod.rs` o `lib.rs`; cada submòdul públic que hi hagi correspon a un grup de rutes.
- `--rs`: directoris de sortida de `func.rs`, `mod.rs` i dels distribuïdors de cada ruta.
- `--js`: directori de sortida dels mòduls de codificació i descodificació, les constants i les declaracions `.d.ts`.
- `--runtime`: ruta d'importació del temps d'execució del front-end; per defecte, `./_.js`.
- `--icode-pkg`: nom del paquet o ruta del codi font del temps d'execució icode del front-end; per defecte, `@i18n.site/icode`.
- `--bigint-type`: alias de tipus que cal mapejar a la codificació i descodificació de BigInt `u64n` o `i64n`; es poden passar diverses vegades o separar-los per comes.

## Convencions d'escaneig

Les rutes són submòduls públics dins de `api_dir`; cada `async fn` pública del mòdul constitueix una interfície, i l'ordre dels paràmetres determina l'ordre del format lineal. Els mòduls públics anidats dins d'una ruta continuen pertanyent al mateix grup de rutes.

Els paràmetres del marc no formen part de la signatura del front-end:

- `&Ctx`.
- `SetCookie` i `SetHeader`; la presència d'un d'aquests marca la interfície com a destinada a escriure capçaleres de resposta.
- `Ext<T>`: s'extreu del context de la petició i es passa com a `Ext(Rc<T>)`.
- `StreamTx<T>`: marca la interfície com a crida amb flux al servidor, amb `T` com a tipus dels elements.

Tots els altres paràmetres són entrades de negoci. La funció retorna `hio_api_core::Result<T>` o `hio_api_core::Result<T, E>`; les funcions amb flux retornen `hio_api_core::Result<()>` o `hio_api_core::Result<(), E>`. Els paràmetres d'entrada o els elements de flux de tipus `Result<T, E>` a nivell de línia han d'especificar explícitament els dos paràmetres de tipus i renderitzar-se com a `core::result::Result`.

Les rutes dels productes generats han d'estar en ASCII. Després de plegar la caixa de les rutes segons ASCII, es comprova que no coincideixin ni amb els fitxers integrats ni entre elles; qualsevol ruta que no sigui ASCII o que presenti un conflicte interromp el procés abans que s'escrigui cap fitxer.

## Numeració estable de funcions

Abans de generar, es llegeix l'enumeració `Func` de l'execució anterior. Les variants existents conserven el seu número; les variants eliminades es conserven amb el comentari `// Variant = Id,`, i les variants noves reprenen la numeració després del número màxim històric. Els números no es reassignen a altres funcions, de manera que els clients antics continuen sent compatibles durant les actualitzacions graduals. La numeració només prové de `func.rs` del directori de sortida: si aquest fitxer falta però continuen existint altres fitxers generats, o si no es poden llegir o analitzar, la generació falla directament en lloc de renumerar; només l'eliminació de tot el directori de sortida constitueix una renumeració explícita.

## Embolcallament de les entrades

Totes les entrades de negoci es descodifiquen en un únic punt:

- Si no hi ha entrades de negoci, el cos de la petició és buit.
- Si l'única entrada de negoci és una estructura, es descodifica directament aquesta estructura.
- Si l'única entrada de negoci és un tipus escalar, un contenidor, una tupla o una enumeració, o si hi ha diverses entrades, es genera una estructura oculta `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` conserva el préstec, de manera que l'estructura d'embolcall incorpora un termini de vida; `&[u8]` s'emmagatzema com a `Vec<u8>` i es torna a prendre com a préstec en el moment de la crida.
- Les `Option<T>` consecutives al final reben automàticament `#[icode(default)]`, de manera que els clients antics poden ometre-les.

Per a cada ruta també es generen un `Service` que implementa `RpcHandler` i un constructor `service()` per a `Router::put`.

## Alcançabilitat dels tipus

L'escanejador rastreja `mod`, `use` i `pub use` a través de les entrades, els valors de retorn, els elements de flux i els errors de negoci, incloent-hi les dependències de ruta de tot l'espai de treball, i només genera els tipus que són realment accessibles.

- Estructures i enumeracions genèriques es monostimitzen segons els arguments concrets.
- Els alias `type` s'expandeixen automàticament; els alias especificats amb `--bigint-type` no generen fitxers i utilitzen directament la codificació i descodificació de BigInt.
- `#[icode(skip)]`, `#[icode(default)]` i els literals `#[icode(default = ...)]` aplicats als camps es transmeten al schema; `#[icode(default)]` sense arguments només es dedueix a partir de `Default::default()` quan aquesta es pot reproduir estàticament.
- Totes les anotacions `#[icode(...)]` a nivell de contenidor i de camp s'analitzen estrictament; els atributs desconeguts i `default = ...` provoquen errors.
- La generació falla i indica el fitxer d'origen i el número de línia si s'implementa manualment `Default`, si una enumeració no té cap variant o en té diverses amb `#[default]`, si hi ha camps de tipus `Result`, si el valor per defecte no és un literal, si després d'un camp amb valor per defecte hi ha altres camps sense l'anotació corresponent, o si algun tipus accessible no implementa `Encode` ni `Decode`.

## Productes del front-end

Els productes del front-end estan alineats amb `icode.js`:

- Les expressions compostes repetides s'extreuen a `_e.js` i `_d.js` i es marquen amb `/*#__PURE__*/`; dins del mateix espai de noms, els tipus amb el mateix format lineal reexporten directament el primer codificador.
- Per a cada tipus anomenat es generen `<Name>E.js` i `<Name>D.js`.
- Els índexs dels camps de les estructures s'exporten com a `export const Name = { field: 0 }`; els números de les variants d'enumeració també s'exporten.
- Per a cada ruta es genera `<route>.js`, que importa `req` i `stream` des de `--runtime` i els vincula al número de funció, al codificador d'entrades, al descodificador de resultats i al descodificador d'errors.
- La declaració `ty.d.ts` defineix estructures, tuples anomenades, constants d'índex de només lectura, unions d'enumeracions i variants amb càrrega útil.
- Els comentaris `///` es transmeten a JS i a `.d.ts` i es converteixen en JSDoc.

## Limitacions

- `HashMap` i `HashSet` no tenen codificació ni decodificació icode; utilitzeu `BTreeMap` i `BTreeSet` en canvi.
- Es rejectaran els tipus recursius perquè la codificació i decodificació JS generada no pot expressar cicles.
- Els paràmetres d'entrada `&[u8]` es decoden com a `Vec<u8>` dins de l'estructura empaquetadora i es presten en el moment de la crida, ja que icode no disposa d'un decodificador per a talls de bytes prestats.
- `Cow` només admet `str`; els períodes de vida explícits només permeten `'_`; `'static` i els períodes de vida amb nom es rejectaran; no s'admeten paràmetres d'entrada amb préstec mutable.
- `cfg` i `cfg_attr` no poden condicionar elements d'API, camps d'estructures ni variants d'enumeracions; el generador no pot avaluar les funcions objectiu a la línia d'ordres i emetrà un error amb la ubicació al codi font.
