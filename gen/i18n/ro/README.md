[![licență](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engleză](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Chineză simplificată](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Un instrument de scanare și generare de cod, fără macrocomenzi, pentru stiva API hio.

Acesta citește codul sursă Rust dintr-un director convențional, rezolvă toate tipurile de format de rețea accesibile din funcțiile async publice și generează un dispatcher Rust stabil, împreună cu module de codificare/decodificare pentru browser, compatibile la nivel de biți cu icode Rust.

## Instalare

```sh
cargo install --path gen
```

## Utilizare

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametri:

- `<api_dir>`: Directorul care conține `mod.rs` sau `lib.rs`; fiecare sub-modul public din interiorul său corespunde unui grup de rute.
- `--rs`: Directorul de ieșire pentru `func.rs`, `mod.rs` și fișierele de dispatcher per rută.
- `--js`: Directorul de ieșire pentru modulele de codificare/decodificare, constante și declarații `.d.ts`.
- `--runtime`: Calea de import pentru runtime-ul frontend, implicit `./_.js`.
- `--icode-pkg`: Numele pachetului sau calea sursă pentru runtime-ul icode frontend, implicit `@i18n.site/icode`.
- `--bigint-type`: Aliasuri de tip de mapat la codificarea/decodificarea BigInt `u64n` sau `i64n`; pot fi transmise repetat sau separate prin virgulă.

## Convenții de scanare

Rutele sunt sub-module publice din interiorul `api_dir`; fiecare `async fn` publică dintr-un modul reprezintă o interfață, iar ordinea parametrilor definește ordinea în formatul de rețea. Modulele publice imbricate sub o rută rămân în cadrul aceluia grup de rute.

Parametrii de framework sunt excluși din semnăturile frontend:

- `&Ctx`.
- `SetCookie` și `SetHeader`—dacă oricare dintre ele apare, interfața este marcată ca scriind antete de răspuns.
- `Ext<T>`—extras din contextul cererii și transmis ca `Ext(Rc<T>)`.
- `StreamTx<T>`—marchează interfața ca fiind un apel de streaming pe partea de server; tipul de intrare este `T`.

Toți ceilalți parametri sunt parametri de intrare de business. Funcția returnează `hio_api_core::Result<T>` sau `hio_api_core::Result<T, E>`; funcțiile de streaming returnează `hio_api_core::Result<()>` sau `hio_api_core::Result<(), E>`. Parametrii de intrare sau elementele de stream de tip `Result<T, E>` la nivel de rețea trebuie să specifice explicit ambii parametri de tip și sunt redați ca `core::result::Result`.

Drumurile către artefactele generate trebuie să fie în ASCII. După conversia la litere mici a ASCII, drumurile sunt verificate pentru duplicate în raport cu fișierele încorporate și între ele; drumurile care nu sunt în ASCII sau conflictele duc la abandonare înainte de a scrie orice fișier.

## Numerotare stabilă a funcțiilor

Înainte de generare, se citește enum-ul `Func` anterior. Variantele existente își păstrează numerele; variantele șterse sunt păstrate ca comentarii `// Variant = Id,`; variantele noi continuă după cel mai mare număr istoric. Numerele nu sunt niciodată reatribuite altor funcții, astfel încât clienții vechi rămân compatibili în timpul actualizărilor canary. Numerele provin exclusiv din `func.rs` din directorul de ieșire: dacă acesta lipsește în timp ce alte fișiere generate sunt încă prezente, ilizibile sau imposibil de parsat, generarea eșuează direct, în loc să renumeroteze; ștergerea întregului director de ieșire este metoda explicită de a renumerota.

## Împachetarea parametrilor de intrare

Parametrii de intrare de business sunt decodați în mod uniform într-un singur punct:

- Niciun parametru de intrare de business: încărcătura utilă a cererii este goală.
- Singura intrare de business este o structură: structura este decodată direct.
- Singura intrare de business este un scalar, un container, un tuplu sau un enum, sau există mai multe intrări: se generează o structură ascunsă `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- Împrumuturile de tip `&str` sunt păstrate, astfel încât structura de împachetare poartă un lifetime; `&[u8]` este stocat ca `Vec<u8>` și reîmprumutat la momentul apelului.
- Câmpurile consecutive finale de tip `Option<T>` primesc automat `#[icode(default)]`, astfel încât clienții mai vechi le pot omite.

Fiecare rută generează, de asemenea, un `Service` care implementează `RpcHandler` și un constructor `service()` pentru utilizare cu `Router::put`.

## Accesibilitatea tipurilor

Scannerul urmărește `mod`, `use` și `pub use` de-a lungul parametrilor de intrare, valorilor returnate, intrărilor de streaming și erorilor de business, acoperind dependențele de cale din interiorul spațiului de lucru, și generează doar tipurile cu adevărat accesibile.

- Structurile și enum-urile generice sunt monomorfizate pe baza argumentelor lor de tip concrete.
- Alias-urile de tip `type` sunt extinse automat; alias-urile specificate prin `--bigint-type` nu generează fișiere și utilizează direct codec-ul BigInt.
- Atributele la nivel de câmp `#[icode(skip)]`, `#[icode(default)]` și literalul `#[icode(default = ...)]` sunt sincronizate în schemă; un simplu `#[icode(default)]` este derivat doar dintr-un `Default::default()` care poate fi reprodus static.
- Atributele `#[icode(...)]` atât la nivel de container, cât și la nivel de câmp sunt analizate strict; atributele necunoscute și `default = ...` produc întotdeauna erori.
- Generarea eșuează cu fișierul sursă și numărul liniei atunci când o implementare `Default` este scrisă manual, un enum nu are `#[default]` sau are mai multe, un câmp de tip `Result` este prezent, valoarea implicită nu este un literal, un câmp fără o valoare implicită explicită urmează un câmp cu valoare implicită, sau un tip accesibil nu are derivatele `Encode`/`Decode`.

## Artefacte frontend

Artefactele frontend oglindesc `icode.js`:

- Expresiile compuse repetate sunt extrase în `_e.js` și `_d.js`, marcate cu `/*#__PURE__*/`; tipurile cu formate de rețea identice în același spațiu de nume reexportă direct primul codec.
- Fiecare tip denumit generează `<Name>E.js` și `<Name>D.js`.
- Indicii câmpurilor structurilor sunt exportate ca `export const Name = { field: 0 }`; numerele variantelor de enum sunt exportate similar.
- Fiecare rută generează `<route>.js`, importând `req` și `stream` din `--runtime` și legând numărul funcției, codificatorul de intrare, decodificatorul de rezultate și decodificatorul de erori.
- `ty.d.ts` declară tupluri denumite de structuri, constante de index read-only, uniuni de enum și variante care transportă date.
- Comentariile de documentație `///` sunt transmise în JS și `.d.ts`, convertite în JSDoc.

## Limite

- `HashMap` și `HashSet` nu au codec icode; utilizați în schimb `BTreeMap` și `BTreeSet`.
- Tipurile recursive sunt respinse deoarece codec-ul JS generat nu poate exprima cicluri.
- Intrările de tip `&[u8]` sunt decodate ca `Vec<u8>` în structura wrapper și reîmprumutate la momentul apelului, deoarece icode nu are un decodificator pentru felii de octeți împrumutate.
- `Cow` suportă doar `str`; duratele de viață explicite permit doar `'_`, în timp ce `'static` și duratele de viață denumite sunt respinse; intrările de tip împrumut mutabil nu sunt suportate.
- `cfg` și `cfg_attr` nu pot fi utilizate pentru a condiționa elementele API, câmpurile structurilor sau variantele enum; generatorul nu poate evalua funcționalitatea țintă de pe linia de comandă și va raporta o eroare cu locația din codul sursă.
