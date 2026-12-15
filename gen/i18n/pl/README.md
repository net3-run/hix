[![licencja](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![angielski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![chiński uproszczony](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Narzędzie do skanowania i generowania kodu bez makr dla stosu API hio.

Odczytuje kod źródłowy Rust z konwencjonalnego katalogu, identyfikuje wszystkie typy formatu sieciowego osiągalne z publicznych funkcji asynchronicznych oraz generuje stabilny dyspozytor Rust wraz z modułami kodowania/decodowania dla przeglądarki, które są kompatybilne bajtowo z Rust icode.

## Instalacja

```sh
cargo install --path gen
```

## Użycie

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametry:

- `<api_dir>`: katalog zawierający `mod.rs` lub `lib.rs`; każdy publiczny podmoduł w tym katalogu odpowiada grupie tras.
- `--rs`: katalog wyjściowy dla `func.rs`, `mod.rs` oraz plików dyspozytorów dla każdej trasy.
- `--js`: katalog wyjściowy dla modułów kodowania/decodowania, stałych oraz deklaracji `.d.ts`.
- `--runtime`: ścieżka importu dla środowiska uruchomieniowego frontendu, domyślnie `./_.js`.
- `--icode-pkg`: nazwa pakietu lub ścieżka źródłowa dla środowiska uruchomieniowego icode frontendu, domyślnie `@i18n.site/icode`.
- `--bigint-type`: aliasy typów do mapowania na kodowanie/decodowanie BigInt `u64n` lub `i64n`; można przekazywać wielokrotnie lub oddzielając przecinkami.

## Konwencje skanowania

Trasy to publiczne podmoduły w `api_dir`; każda publiczna funkcja `async fn` w module stanowi interfejs, a kolejność parametrów określa kolejność w formacie sieciowym. Zagnieżdżone publiczne moduły w ramach trasy pozostają w tej samej grupie tras.

Parametry frameworka są wykluczane z sygnatur frontendu:

- `&Ctx`.
- `SetCookie` i `SetHeader` — jeśli którykolwiek z nich wystąpi, interfejs jest oznaczany jako zapisujący nagłówki odpowiedzi.
- `Ext<T>` — wyodrębniany z kontekstu żądania i przekazywany jako `Ext(Rc<T>)`.
- `StreamTx<T>` — oznacza interfejs jako wywołanie strumieniowe po stronie serwera; typ wejściowy to `T`.

Wszystkie pozostałe parametry są parametrami wejściowymi biznesowymi. Funkcja zwraca `hio_api_core::Result<T>` lub `hio_api_core::Result<T, E>`; funkcje strumieniowe zwracają `hio_api_core::Result<()>` lub `hio_api_core::Result<(), E>`. Parametry wejściowe lub elementy strumienia typu `Result<T, E>` na poziomie sieciowym muszą jawnie określać oba parametry typów i są renderowane jako `core::result::Result`.

Ścieżki generowanych artefaktów muszą być w kodowaniu ASCII. Po konwersji ścieżek do małych liter (ASCII case folding) sprawdzane są pod kątem duplikatów względem plików wbudowanych oraz względem siebie; ścieżki spoza ASCII lub konflikty powodują przerwanie przed zapisaniem jakichkolwiek plików.

## Stabilne numerowanie funkcji

Przed generowaniem wczytywany jest poprzedni typ wyliczeniowy `Func`. Istniejące warianty zachowują swoje numery; usunięte warianty są pozostawiane jako komentarze w formie `// Variant = Id,`; nowe warianty kontynuują numerację po najwyższym historycznym numerze. Numery nigdy nie są przypisywane ponownie innym funkcjom, dzięki czemu stare klienty pozostają kompatybilne podczas aktualizacji canary. Numery pochodzą wyłącznie z pliku `func.rs` w katalogu wyjściowym: jeśli jest on nieobecny, podczas gdy inne wygenerowane pliki nadal są obecne, nieczytelne lub nie do sparsowania, generowanie kończy się niepowodzeniem zamiast ponownego numerowania; usunięcie całego katalogu wyjściowego jest jawnym sposobem na ponowne numerowanie.

## Opakowywanie parametrów wejściowych

Parametry wejściowe biznesowe są dekodowane jednolicie w jednym punkcie:

- Brak parametrów wejściowych biznesowych: ładunek żądania jest pusty.
- Jedynym parametrem wejściowym biznesowym jest struktura: struktura jest dekodowana bezpośrednio.
- Jedynym parametrem wejściowym biznesowym jest typ skalarny, kontener, krotka lub wyliczenie, lub występuje wiele parametrów wejściowych: generowana jest ukryta struktura `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- Użyczenia typu `&str` są zachowywane, dlatego struktura opakowująca nosi informację o okresie życia; `&[u8]` jest przechowywane jako `Vec<u8>` i ponownie użyczane w momencie wywołania.
- Końcowe, kolejne pola typu `Option<T>` automatycznie otrzymują atrybut `#[icode(default)]`, dzięki czemu starsze klienty mogą je pominąć.

Każda trasa generuje również `Service` implementujący `RpcHandler` oraz konstruktor `service()` do użycia z `Router::put`.

## Osiągalność typów

Skaner śledzi instrukcje `mod`, `use` i `pub use` wzdłuż parametrów wejściowych, wartości zwracanych, wpisów strumieniowych oraz błędów biznesowych, obejmując zależności ścieżkowe w obrębie przestrzeni roboczej, i generuje wyłącznie typy rzeczywiście osiągalne.

- Struktury i wyliczenia generyczne są monomorfizowane na podstawie ich konkretnych argumentów typów.
- Aliasów typu `type` są automatycznie rozwijane; aliasy określone za pomocą `--bigint-type` nie generują plików i bezpośrednio używają kodera BigInt.
- Atrybuty na poziomie pól `#[icode(skip)]`, `#[icode(default)]` oraz dosłowne `#[icode(default = ...)]` są synchronizowane ze schematem; sam atrybut `#[icode(default)]` jest wyprowadzany wyłącznie z `Default::default()`, które można statycznie odtworzyć.
- Zarówno atrybuty na poziomie kontenera, jak i na poziomie pól `#[icode(...)]` są ściśle parsowane; nieznane atrybuty oraz `default = ...` zawsze powodują błędy.
- Generowanie kończy się błędem wraz z podaniem pliku źródłowego i numeru linii w przypadku ręcznie napisanej implementacji `Default`, braku atrybutu `#[default]` w wyliczeniu lub jego wielokrotnego wystąpienia, obecności pola typu `Result`, gdy wartość domyślna nie jest literałem, gdy pole bez jawnej wartości domyślnej następuje po polu z wartością domyślną albo gdy osiągalny typ nie posiada derivacji `Encode`/`Decode`.

## Artefakty frontendowe

Artefakty frontendowe odzwierciedlają `icode.js`:

- Powtarzające się wyrażenia złożone są wyodrębniane do plików `_e.js` i `_d.js` i oznaczane jako `/*#__PURE__*/`; typy o identycznych formatach sieciowych w tej samej przestrzeni nazw bezpośrednio reeksportują pierwszy kodek.
- Każdy typ o nazwie generuje pliki `<Name>E.js` i `<Name>D.js`.
- Indeksy pól struktur są eksportowane jako `export const Name = { field: 0 }`; numery wariantów wyliczeń są eksportowane w analogiczny sposób.
- Każda trasa generuje plik `<route>.js`, importując `req` i `stream` z `--runtime` oraz wiążąc numer funkcji, enkoder danych wejściowych, dekoder wyników i dekoder błędów.
- `ty.d.ts` deklaruje nazwane krotki struktur, stałe indeksów typu read-only, unie wyliczeń oraz warianty przenoszące dane.
- Komentarze dokumentacyjne `///` są przekazywane do plików JS i `.d.ts` i konwertowane na format JSDoc.

## Ograniczenia

- `HashMap` i `HashSet` nie posiadają kodeku icode; należy zamiast nich użyć `BTreeMap` i `BTreeSet`.
- Typy rekurencyjne są odrzucane, ponieważ wygenerowany kodek JS nie jest w stanie wyrazić cykli.
- Dane wejściowe typu `&[u8]` są dekodowane jako `Vec<u8>` w strukturze opakowującej i ponownie pożyczane w momencie wywołania, ponieważ icode nie posiada dekodera dla pożyczonych fragmentów bajtów.
- `Cow` obsługuje wyłącznie `str`; jawne czasy życia dopuszczają jedynie `'_`, podczas gdy `'static` oraz nazwane czasy życia są odrzucane; dane wejściowe w postaci pożyczek modyfikowalnych nie są obsługiwane.
- `cfg` i `cfg_attr` nie mogą być używane do warunkowego włączania elementów API, pól struktur ani wariantów wyliczeń; generator nie jest w stanie ocenić docelowej cechy w wierszu poleceń i zgłosi błąd wraz z lokalizacją w kodzie źródłowym.
