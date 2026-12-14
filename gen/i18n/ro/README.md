[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engleză](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Chineză standardă](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Utilitar de scanare fără macro-uri și generare de cod pentru stack-ul de API hio.

Citește sursa Rust din directorul convențional, analizează toate tipurile de formate de linie accesibile din funcțiile asincrone publice și produce un distribuidor Rust stabil, precum și un modul de encodare/decodare pentru navigator, identic la nivel de octet cu icode Rust.

## Instalare

```sh
cargo install --path gen
```

## Utilizare

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametri:

- `<api_dir>`: directorul care conține `mod.rs` sau `lib.rs`; fiecare submodul public din el corespunde unui grup de rutări.
- `--rs`: directorul de ieșire pentru `func.rs`, `mod.rs` și fișierele de distribuire ale fiecărei rutări.
- `--js`: directorul de ieșire pentru modulele de encodare/decodare, constantele și declarațiile `.d.ts`.
- `--runtime`: ruta de import a runtime-ului frontal; implicit `./_.js`.
- `--icode-pkg`: numele pachetului sau ruta sursei pentru runtime-ul icode frontal; implicit `@i18n.site/icode`.
- `--bigint-type`: aliasuri de tip care trebuie mapate pe encodare/decodare BigInt `u64n` sau `i64n`; pot fi furnizate repetat sau separate prin virgulă.

## Convenții de scanare

Rutările sunt submodule publice din `api_dir`; fiecare `async fn` public din modul constituie o interfață, iar ordinea parametrilor este ordinea formatului de linie. Modulele publice imbricate sub o rutare rămân în grupul respectiv de rutare.

Parametrii de cadru nu intră în semnătura frontală:

- `&Ctx`.
- `SetCookie` și `SetHeader` — prezența oricăruia marchează interfața ca scriind antete de răspuns.
- `Ext<T>` — extras din contextul cererii și transmis ca `Ext(Rc<T>)`.
- `StreamTx<T>` — marchează interfața ca apel streamizat pe server, cu tipul de element `T`.

Restul parametrilor sunt intrări de afaceri. Funcțiile returnează `hio_api_core::Result<T>` sau `hio_api_core::Result<T, E>`; funcțiile streamizate returnează `hio_api_core::Result<()>` sau `hio_api_core::Result<(), E>`. Parametrii de linie `Result<T, E>` sau elementele de stream trebuie să specifice explicit ambii parametrii de tip și se randează ca `core::result::Result`.

Calea produselor generate trebuie să fie ASCII. Căile sunt îndreptate prin ASCII case-folding, apoi verificate pentru duplicat cu fișierele încorporate și între ele; o cale non-ASCII sau un conflict încheie generarea înainte de scrierea oricărei fișiere.

## Numerotare stabilă a funcțiilor

Înainte de generare se citește enumerația `Func` din rularea anterioară. Variantele existente își păstrează numerele, variantele eliminate sunt păstrate ca comentarii `// Variant = Id,`, iar variantele noi continuă de la cel mai mare număr istoric. Numerele nu sunt reatribuite altor funcții; în timpul unei actualizări gradual, clienții vechi rămân compatibili. Numerarea provine exclusiv din `func.rs` din directorul de ieșire: dacă acesta lipsește, dar celelalte fișiere generate există, nu pot fi citite sau nu pot fi analizate, generarea eșuează direct, în loc să renumeroteze; ștergerea întregului director de ieșire constituie o renumerotare explicită.

## Împachetarea parametrilor de intrare

Parametrii de intrare de afaceri sunt decodați uniform într-un singur punct:

- Fără parametri de intrare de afaceri: sarcina cererii este goală.
- Singurul parametru de intrare de afaceri este o structură: structura este decodată direct.
- Singurul parametru de intrare de afaceri este un scalar, un container, o tuplă sau o enumerație, ori există mai mulți parametri: se generează `#[derive(icode::Decode)] struct __<Route><Fn>Args` (ascuns).
- `&str` păstrează împrumutarea, iar structura de împachetare primește implicit un timp de viață; `&[u8]` este stocat ca `Vec<u8>` și împrumutat la apel.
- Secvențele finale continue de `Option<T>` primesc automat `#[icode(default)]`, fiind omise de clienții vechi.

Pentru fiecare rutare se generează, de asemenea, un `Service` care implementează `RpcHandler` și un constructor `service()` pentru `Router::put`.

## Accesibilitatea tipurilor

Scanorul urmărește `mod`, `use` și `pub use` pe traseul parametrilor de intrare, valorilor returnate, elementelor streamizate și erorilor de afaceri, acoperind dependențele de cale ale workspace-ului respectiv, și generează doar tipurile cu adevărat accesibile.

- Structurile și enumerațiile generice sunt monomorphizate pe argumentele concrete.
- Aliasurile `type` sunt expandate automat; aliasurile specificate prin `--bigint-type` nu generează fișiere, ci folosesc direct encodarea/decodarea BigInt.
- `#[icode(skip)]`, `#[icode(default)]` și literalul `#[icode(default = ...)]` de pe câmpuri sunt sincronizate în schema; `#[icode(default)]` neînsoțit de valoare se deduce doar pe baza unui `Default::default()` care poate fi reprodus static.
- Atributele `#[icode(...)]` la nivel de container și la nivel de câmp sunt analizate strict; atributele necunoscute și forma `default = ...` generează întotdeauna eroare.
- Generarea eșuează, cu indicarea fișierului sursă și numărul de linie, în cazurile: implementare manuală a `Default`, enumerație lipsită de atributul `#[default]` sau cu mai multe `#[default]`, câmpuri `Result`, valoare implicită care nu este literală, câmpuri fără atribut de implicit după un câmp marcat cu implicit, ori tip accesibil lipsit de derivările `Encode`/`Decode`.

## Produsele front-end

Produsele front-end sunt aliniate cu `icode.js`:

- Expresiile compuse duplicate sunt extrase în `_e.js` și `_d.js`, marcate cu `/*#__PURE__*/`; în același spațiu de nume, tipurile cu același format de linie reexportă direct primul codificator.
- Pentru fiecare tip numit se generează `<Name>E.js` și `<Name>D.js>`.
- Indicele câmpurilor structurilor este exportat ca `export const Name = { field: 0 }`; numerotarea variantelor de enumerație este, de asemenea, exportată.
- Pentru fiecare rutare se generează `<route>.js`, care importă `req` și `stream` din `--runtime` și leagă numărul funcției, codificatorul parametrilor de intrare, decodificatorul rezultatului și decodificatorul erorii.
- `ty.d.ts` declară tuplile cu nume pentru structuri, constantele de indice doar-citire, uniunile de enumerație și variantele cu sarcină.
- Comentariile `///` sunt transmise în JS și `.d.ts`, fiind convertite în JSDoc.

## Limitări

- `HashMap` și `HashSet` nu au codare/decodare icode; folosiți în schimb `BTreeMap` și `BTreeSet`.
- Tipurile recursive vor fi respinse, deoarece codarea/decodarea JS generată nu poate exprima buclele.
- Parametrul de intrare `&[u8]` este decodat ca `Vec<u8>` în structura de ambalare, iar la apel se ia împrumut, deoarece icode nu are un decodor pentru împrumuturi de felii de octeți.
- `Cow` acceptă doar `str`; pentru viața explicită este permis doar `'_`, iar `'static` și viațele numite vor fi respinse; parametrul de intrare cu împrumut mutabil nu este acceptat.
- `cfg` și `cfg_attr` nu pot delimita elementele API, câmpurile structurilor și variantele enumurilor; generatorul nu poate evalua feature-ul țintă de pe linia de comandă și va raporta o eroare cu locația din codul sursă.
