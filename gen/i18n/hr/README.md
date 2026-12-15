[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Alat za skeniranje i generiranje koda bez makronaredbi za hio API hrpu.

Čita Rustov izvorni kod iz standardnog direktorija, određuje sve tipove žičanog formata dostupne iz javnih asinhronih funkcija te izrađuje stabilan Rust dispatcherski modul zajedno s pregledničkim modulima za kodiranje i dekodiranje koji su bajt-kompatibilni s Rust icodeom.

## Instalacija

```sh
cargo install --path gen
```

## Upotreba

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametri:

- `<api_dir>`: Direktorij koji sadržava `mod.rs` ili `lib.rs`; svaki javni podmodul unutar njega preslikava se u grupu ruta.
- `--rs`: Izlazni direktorij za `func.rs`, `mod.rs` i datoteke dispatchera po rutama.
- `--js`: Izlazni direktorij za module za kodiranje i dekodiranje, konstante i deklaracije `.d.ts`.
- `--runtime`: Putanja za uvoz frontend runtimea, zadano `./_.js`.
- `--icode-pkg`: Naziv paketa ili putanja do izvora frontend icode runtimea, zadano `@i18n.site/icode`.
- `--bigint-type`: Aliasi tipova koji se preslikavaju u kodiranje i dekodiranje BigInt tipova `u64n` ili `i64n`; mogu se navesti više puta ili zarezom.

## Konvencije skeniranja

Rute su javni podmoduli unutar `api_dir`; svaka javna `async fn` unutar modula predstavlja sučelje, a redoslijed parametara određuje redoslijed u žičanom formatu. Ugniježđeni javni moduli unutar rute ostaju u toj grupi ruta.

Parametri okvira izostavljaju se iz frontend potpisa:

- `&Ctx`.
- `SetCookie` i `SetHeader`—ako se pojavi bilo koji od njih, sučelje se označava kao ono koje zapisuje zaglavlja odgovora.
- `Ext<T>`—izdvaja se iz konteksta zahtjeva i proslijeđuje kao `Ext(Rc<T>)`.
- `StreamTx<T>`—označava sučelje kao poziv s protokom na strani poslužitelja; ulazni tip je `T`.

Svi ostali parametri poslovni su ulazni parametri. Funkcija vraća `hio_api_core::Result<T>` ili `hio_api_core::Result<T, E>`; funkcije s protokom vraćaju `hio_api_core::Result<()>` ili `hio_api_core::Result<(), E>`. Ulazni parametri `Result<T, E>` na razini žice ili elementi protoka moraju izričito navesti oba tipna parametra i prikazuju se kao `core::result::Result`.

Putanje generiranih artefakata moraju biti u ASCII formatu. Nakon pretvaranja ASCII znakova u isto slovo, putanje se provjeravaju na duplikate u odnosu na ugrađene datoteke i međusobno; ne-ASCII putanje ili sukobi prekidaju postupak prije nego što se bilo kakve datoteke zapišu.

## Stabilno numeriranje funkcija

Prije generiranja čita se prethodni `Func` enumeracijski tip. Postojeće varijante zadržavaju svoje brojeve; izbrisane varijante ostaju kao komentari `// Variant = Id,`; nove varijante nastavljaju nakon najvišeg povijesnog broja. Brojevi se nikada ne dodjeljuju drugim funkcijama, pa stari klijenti ostaju kompatibilni tijekom nadogradnji kanarske verzije. Brojevi se uzimaju isključivo iz `func.rs` u izlaznom direktoriju: ako ta datoteka nedostaje dok su ostale generirane datoteke još uvijek prisutne, nečitljive ili se ne mogu parsirati, generiranje odmah neuspjeva umjesto da se brojevi ponovno dodijele; brisanje cijelog izlaznog direktorija izričit je način za ponovno numeriranje.

## Obuhvaćanje ulaznih parametara

Poslovni ulazni parametri dekodiraju se ujednačeno na jednom mjestu:

- Nema poslovnih ulaznih parametara: zahtjevno tijelo je prazno.
- Jedini poslovni ulaz je struktura: struktura se dekodira izravno.
- Jedini poslovni ulaz je skalar, kontejner, tupla ili enumeracijski tip, ili postoji više ulaza: generira se skrivena `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- Posudbe `&str` ostaju očuvane, pa struktura omotača nosi životni vijek; `&[u8]` pohranjuje se kao `Vec<u8>` i ponovno se posuđuje u trenutku poziva.
- Završna uzastopna polja `Option<T>` automatski dobivaju `#[icode(default)]`, tako da ih stariji klijenti mogu izostaviti.

Svaka ruta također generira `Service` koji implementira `RpcHandler` i konstruktor `service()` za uporabu s `Router::put`.

## Dostupnost tipova

Skeniranjem se prate `mod`, `use` i `pub use` duž ulaznih parametara, povratnih vrijednosti, elemenata strujanja i poslovnih pogrešaka, obuhvaćajući ovisnosti putanja unutar radnog prostora, te se generiraju samo doista dostupni tipovi.

- Generičke strukture i enumeracijski tipovi monomorfiziraju se na temelju svojih konkretnih argumenta tipa.
- Tipovni alijasi automatski se proširuju; alijasi navedeni putem `--bigint-type` ne generiraju datoteke i izravno koriste BigInt kodek.
- Atributi na razini polja `#[icode(skip)]`, `#[icode(default)]` i literalni `#[icode(default = ...)]` sinhroniziraju se u shemu; običan `#[icode(default)]` izvodiv je samo iz `Default::default()` koji se može statički reproducirati.
- I `#[icode(...)]` na razini kontejnera i na razini polja strogo se parsiraju; nepoznati atributi i `default = ...` uvijek uzrokuju pogreške.
- Generiranje ne uspijeva uz naziv izvorne datoteke i broj retka kada je implementacija `Default` ručno napisana, kada enumu nedostaje `#[default]` ili ih ima više, kada postoji polje tipa `Result`, kada zadana vrijednost nije doslovni izraz, kada polje bez eksplicitne zadane vrijednosti slijedi nakon polja sa zadanom vrijednošću ili kada dostižnom tipu nedostaju derivacije `Encode`/`Decode`.

## Frontend artefakti

Frontend artefakti preslikavaju `icode.js`:

- Ponovno upotrebljeni složeni izrazi izdvajaju se u `_e.js` i `_d.js` te se označavaju s `/*#__PURE__*/`; tipovi s identičnim formatima na mreži unutar istog prostora imena izravno ponovno izvoze prvi kodek.
- Svaki imenovani tip generira `<Name>E.js` i `<Name>D.js`.
- Indeksi polja struktura izvoze se kao `export const Name = { field: 0 }`; brojevi varijanti enuma izvoze se na sličan način.
- Svaka ruta generira `<route>.js`, uvozeći `req` i `stream` iz `--runtime` te povezujući broj funkcije, enkoder ulaza, dekodera rezultata i dekodera pogrešaka.
- `ty.d.ts` deklarira imenovane tuplove struktura, konstante indeksa samo za čitanje, unije enuma i varijante koje nose korisni podatak.
- Dokumentacijski komentari `///` prenose se u JS i `.d.ts` te se pretvaraju u JSDoc.

## Ograničenja

- `HashMap` i `HashSet` nemaju icode kodek; umjesto njih upotrijebite `BTreeMap` i `BTreeSet`.
- Rekurzivni tipovi odbijaju se jer generirani JS kodek ne može izraziti cikluse.
- Ulazi tipa `&[u8]` dekodiraju se kao `Vec<u8>` u strukturi omotač te se ponovno posuđuju u trenutku poziva jer icode nema dekodera za posuđene nizove bajtova.
- `Cow` podržava samo `str`; eksplicitni životni vijeci dopuštaju samo `'_`, dok se `'static` i imenovani životni vijeci odbijaju; ulazi s promjenjivim posudbama nisu podržani.
- `cfg` i `cfg_attr` ne mogu se upotrebljavati za ograničavanje stavki API-ja, polja struktura ili varijanti enuma; generator ne može evaluirati ciljnu značajku iz naredbenog retka te će prijaviti pogrešku s lokacijom izvornog koda.
