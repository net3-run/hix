[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engleski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Pojednostavljeni kineski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Alat za skeniranje bez makronaredbi i generiranje koda za tehnološki stek hio API-ja.

Čita izvorni kod Rusta iz dogovorenog direktorija, analizira sve tipove linijskog formata dosegljive iz javnih asinhronih funkcija te izrađuje stabilni Rust distributer i modul za kodiranje/dekodiranje u pregledniku, usklađen s bajtnom razinom Rust icodea.

## Instalacija

```sh
cargo install --path gen
```

## Upotreba

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametri:

- `<api_dir>`: direktorij koji sadržava `mod.rs` ili `lib.rs`; svaki javni podmodul u njemu odgovara jednoj grupi rutova.
- `--rs`: izlazni direktoriji za `func.rs`, `mod.rs` i distributere pojedinačnih rutova.
- `--js`: izlazni direktorij za module kodiranja/dekodiranja, konstante i deklaracije `.d.ts`.
- `--runtime`: putanja za uvoz frontend runtimea, zadan je `./_.js`.
- `--icode-pkg`: naziv paketa ili putanja do izvornog koda frontend icode runtimea, zadan je `@i18n.site/icode`.
- `--bigint-type`: tipovni aliasi koji se trebaju preslikati na BigInt kodiranje/dekodiranje `u64n` ili `i64n`; mogu se navesti više puta ili odvojiti zarezima.

## Konvencije skeniranja

Rutovi su javni podmoduli unutar `api_dir`; svaka javna `async fn` unutar modula predstavlja sučelje, a redoslijed parametara odgovara redoslijedu linijskog formata. Ugniježđeni javni moduli unutar ruta i dalje pripadaju istoj grupi rutova.

Parametri okvira ne ulaze u frontend potpis:

- `&Ctx`.
- `SetCookie` i `SetHeader`; pojava bilo kojeg od njih označava sučelje kao ono koje piše zaglavlja odgovora.
- `Ext<T>`; nakon izdvajanja iz konteksta zahtjeva proslijeđuje se kao `Ext(Rc<T>)`.
- `StreamTx<T>`; označava sučelje kao poziv s protokom na strani poslužitelja, pri čemu je tip stavki `T`.

Svi ostali parametri poslovni su ulazni parametri. Funkcija vraća `hio_api_core::Result<T>` ili `hio_api_core::Result<T, E>`, dok funkcija s protokom vraća `hio_api_core::Result<()>` ili `hio_api_core::Result<(), E>`. Ulazni parametri `Result<T, E>` na razini linijskog formata i stavke protoka moraju navesti oba tipovna parametra te se prikazuju kao `core::result::Result`.

Putanje generiranih rezultata moraju biti ASCII. Nakon pretvaranja putanja u isti režim velikih i malih slova, provjerava se njihova prisutnost među ugrađenim datotekama i međusobno; putanje koje nisu ASCII ili koje se podudaraju zaustavit će postupak prije izrade bilo koje datoteke.

## Stabilno numeriranje funkcija

Prije generiranja čita se prethodna enumeracija `Func`. Postojeće varijante zadržavaju svoje brojeve, a izbrisane varijante ostaju zabilježene komentarom `// Variant = Id,`; nove varijante nastavljaju redom nakon najvećeg broja iz povijesti. Brojevi se ne dodjeljuju drugim funkcijama, pa su stari klijenti i dalje kompatibilni tijekom postupnog nadogradnjeg. Brojevi se čitaju samo iz `func.rs` u izlaznom direktoriju: ako ta datoteka nedostaje, a ostale generirane datoteke još postoje, ali su nečitljive ili se ne mogu analizirati, generiranje odmah neuspjehuje umjesto da se brojevi ponovno dodijele; za eksplicitno ponovno numeriranje potrebno je izbrisati cijeli izlazni direktorij.

## Obuhvaćanje ulaznih parametara

Svi poslovni ulazni parametri dekodiraju se na jednom mjestu:

- Ako nema poslovnih ulaznih parametara, tijelo zahtjeva je prazno.
- Ako je jedini poslovni ulazni parametar struktura, ta se struktura dekodira izravno.
- Ako je jedini poslovni ulazni parametar skalar, kontejner, tupla ili enumeracija ili ako postoji više ulaznih parametara, generira se skrivena struktura `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` zadržava posudbu, pa obuhvaćena struktura stoga nosi životni vijek; `&[u8]` pohranjuje se kao `Vec<u8>`, a posuđuje se prilikom poziva.
- Za uzastopne `Option<T>` na kraju automatski se dodaje `#[icode(default)]`, tako da ih stari klijenti mogu izostaviti.

Za svaki rut također se generira `Service` koji implementira `RpcHandler` i konstruktor `service()` namijenjen za `Router::put`.

## Dostupnost tipova

Skeniranjem se prati `mod`, `use` i `pub use` putem ulaznih parametara, povratnih vrijednosti, stavki protoka i poslovnih pogrešaka, obuhvaćajući putovne ovisnosti unutar radnog prostora, pa se generiraju samo tipovi koji su doista dostupni.

- Generičke strukture i enumeracije statičiziraju se prema konkretnim argumentima.
- Tipovni aliasi `type` automatski se proširuju; za aliase navedene s `--bigint-type` ne generiraju se datoteke, nego se izravno upotrebljava kodiranje/dekodiranje BigInt.
- Attributi `#[icode(skip)]`, `#[icode(default)]` i literalni `#[icode(default = ...)]` na poljima prenose se u shemu; samostalni `#[icode(default)]` izravna se samo na temelju `Default::default()` koji se može statički reproducirati.
- Attributi `#[icode(...)]` na razini kontejnera i polja strogo se analiziraju; nepoznati atributi i `default = ...` dovode do pogreške.
- Generiranje neuspjehuje i navode se izvorna datoteka te broj retka ako su ručno napisani `Default`, enumeraciji nedostaje ili ima više `#[default]`, polje je tipa `Result`, zadana vrijednost nije literal, nakon polja sa zadanom vrijednošću slijedi neoznačeno polje ili nedostaje derivacija `Encode` ili `Decode` za neki dostupan tip.

## Frontend rezultati

Frontend rezultati usklađeni su s `icode.js`:

- Ponovljeni složeni izrazi izdvajaju se u `_e.js` i `_d.js` te označavaju s `/*#__PURE__*/`; tipovi s istim linijskim formatom u istom prostoru imena izravno ponovno izvoze prvog koder/dekoder.
- Za svaki imenovani tip generiraju se `<Name>E.js` i `<Name>D.js`.
- Indeksi polja struktura izvoze se kao `export const Name = { field: 0 }`; brojevi varijanti enumeracija također se izvoze.
- Za svaki rut generira se `<route>.js`, koji iz `--runtime` uvozi `req` i `stream` te povezuje broj funkcije, koder ulaznih parametara, dekoder rezultata i dekoder pogrešaka.
- U `ty.d.ts` deklariraju se imenovane tuple struktura, konstante indeksa samo za čitanje, unije enumeracija i varijante s podacima.
- Komentari `///` prenose se u JS i `.d.ts` te pretvaraju u JSDoc.

## Ograničenja

- `HashMap` i `HashSet` nemaju icode kodiranje/dekodiranje; upotrijebite `BTreeMap` i `BTreeSet`.
- Rekurzivne vrste bit će odbijene jer generirano JS kodiranje/dekodiranje ne može izraziti cikluse.
- Ulazni parametar `&[u8]` u obloženoj strukturi dekodira se kao `Vec<u8>`, a posuđuje se tek pri pozivu jer icode nema dekodera za posuđene bajtovne isječke.
- `Cow` podržava samo `str`; eksplicitni životni vijek dopušta samo `'_`, dok će se `'static` i imenovani životni vijek odbiti; promjenjivi posuđeni ulazni parametri nisu podržani.
- `cfg` i `cfg_attr` ne mogu ograničiti API stavke, polja struktura i varijante enumeracija; generator ne može na naredbenom retku procijeniti ciljnu značajku, pa će prijaviti pogrešku s mjestom izvornog koda.
