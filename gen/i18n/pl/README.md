[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angielski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Chiński uproszczony](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Narzędzie do skanowania i generowania kodu z zerową liczbą makro dla stacku technologicznego hio API.

Czyta kod źródłowy Rusta z konwencjonalnego katalogu, analizuje wszystkie typy formatu line osiągalne z publicznych asynchronicznych funkcji, generuje stabilny dystrybutor Rusta oraz moduły kodowania/dekodowania przeglądarki zgodne bajt-po-bajcie z Rust icode.

## Instalacja

```sh
cargo install --path gen
```

## Użycie

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametry:

- `<api_dir>`: katalog zawierający `mod.rs` lub `lib.rs`, w którym każdy publiczny podmoduł odpowiada grupie tras.
- `--rs`: katalog wyjściowy dla `func.rs`, `mod.rs` oraz dystrybutorów tras.
- `--js`: katalog wyjściowy dla modułów kodowania/dekodowania, stałych i deklaracji `.d.ts`.
- `--runtime`: ścieżka importu runtime'u front-endu, domyślnie `./_.js`.
- `--icode-pkg`: nazwa pakietu lub ścieżka źródłowa runtime'u icode front-endu, domyślnie `@i18n.site/icode`.
- `--bigint-type`: aliasy typów do zmapowania na kodowanie/dekodowanie BigInt `u64n` lub `i64n`; można podać wielokrotnie lub rozdzielić przecinkiem.

## Konwencje skanowania

Trasy to publiczne podmoduły pod `api_dir`; każdy publiczny `async fn` w module jest interfejsem, a kolejność parametrów odpowiada kolejności formatu line. Zagnieżdżone publiczne moduły pod trasą nadal należą do tej grupy tras.

Parametry framework nie trafiają do sygnatury front-endu:

- `&Ctx`.
- `SetCookie` i `SetHeader` — wystąpienie którejkolwiek oznacza, że interfejs jest oznaczany jako zapisujący nagłówki odpowiedzi.
- `Ext<T>` — wyekstrahowane z kontekstu żądania, przekazywane jako `Ext(Rc<T>)`.
- `StreamTx<T>` — oznacza interfejs jako strumieniowe wywołanie po stronie serwera, z typem elementu `T`.

Pozostałe parametry to parametry biznesowe. Funkcje zwracają `hio_api_core::Result<T>` lub `hio_api_core::Result<T, E>`; funkcje strumieniowe zwracają `hio_api_core::Result<()>` lub `hio_api_core::Result<(), E>`. Parametry wejściowe lub elementy strumienia na poziomie line dla `Result<T, E>` muszą mieć jawne dwa parametry typów i są renderowane jako `core::result::Result`.

Ścieżki artefaktów generowanych muszą być ASCII. Ścieżki po złożeniu wielkości liter ASCII są sprawdzane pod kątem duplikatów z plikami wbudowanymi i wzajemnych kolizji; ścieżki nie-ASCII lub kolizje powodują przerwanie przed zapisaniem jakiegokolwiek pliku.

## Stabilne numerowanie funkcji

Przed generowaniem odczytywany jest poprzedni enum `Func`. Istniejące warianty zachowują swoje numery, usunięte warianty są zachowywane jako komentarz `// Variant = Id,`, a nowe warianty otrzymują numery kolejno po ostatnim numerze w historii. Numery nie są ponownie przydzielane innym funkcjom; podczas stopniowego wdrażania starsze klienty pozostają kompatybilne. Numery pochodzą wyłącznie z `func.rs` w katalogu wyjściowym: jeśli jest on nieobecny, a inne pliki generowane nadal istnieją, nie są czytelne lub nie można ich sparsować, generowanie kończy się błędem zamiast ponownego numerowania; jawnym ponownym numerowaniem jest usunięcie całego katalogu wyjściowego.

## Pakowanie parametrów wejściowych

Parametry biznesowe są dekodowane w jednym miejscu:

- Brak parametrów biznesowych: obciążenie żądania jest puste.
- Jedyny parametr biznesowy to struktura: dekodowanie tej struktury bezpośrednio.
- Jedyny parametr biznesowy to skalar, kontener, krotka lub enum, lub istnieje wiele parametrów: generowana jest ukryta `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` zachowuje pożyczkę, więc struktura opakowująca ma żywotność; `&[u8]` jest przechowywana jako `Vec<u8>`, pożyczana dopiero przy wywołaniu.
- Zakończenie z kolejnymi `Option<T>` automatycznie dostaje `#[icode(default)]`, co pozwala starszym klientom je pominąć.

Dla każdej trasy generowany jest również `Service` implementujący `RpcHandler` oraz konstruktor `service()` do użycia w `Router::put`.

## Osągalność typów

Skaner śledzi `mod`, `use` i `pub use` wzdłuż parametrów wejściowych, wartości zwracanych, elementów strumieniowych i błędów biznesowych, obejmując zależności ścieżkowe w przestrzeni roboczej, generując jedynie rzeczywiście osiągalne typy.

- Generyczne struktury i enumy są monomorfizowane według konkretnych argumentów.
- Aliasy `type` są automatycznie rozwijane; aliasy wskazane w `--bigint-type` nie generują plików i korzystają bezpośrednio z kodowania/dekodowania BigInt.
- `#[icode(skip)]`, `#[icode(default)]` oraz dosłowne `#[icode(default = ...)]` na polach są synchronizowane do schematu; gołe `#[icode(default)]` jest wyznaczane wyłącznie na podstawie statycznie odtwarzalnego `Default::default()`.
- `#[icode(...)]` na poziomie kontenera i pola są analizowane ścieśle; nieznane atrybuty i `default = ...` zawsze powodują błąd.
- Generowanie kończy się błędem z podaniem pliku źródłowego i numeru wiersza, gdy: ręcznie zdefiniowany `Default`, enum bez `#[default]` lub z wieloma `#[default]`, pole typu `Result`, wartość domyślna nie jest dosłowna, po polu z wartością domyślną istnieje pole bez oznaczenia domyślnej, lub osiągalny typ nie ma wywiedzionego `Encode` ani `Decode`.

## Artefakty front-endu

Artefakty front-endu są zgodne z `icode.js`:

- Powtarzające się złożone wyrażenia są wyodrębniane do `_e.js` i `_d.js`, oznaczane `/*#__PURE__*/`; typy o identycznym formacie line w tej samej przestrzeni nazw są bezpośrednio reeksportowane jako pierwszy enkoder/dekoder.
- Dla każdego nazwanego typu generowane są `<Name>E.js` i `<Name>D.js`.
- Indeksy pól struktury są eksportowane jako `export const Name = { field: 0 }`; numery wariantów enumów są również eksportowane.
- Dla każdej trasy generowany jest `<route>.js`, importujący `req` i `stream` z `--runtime`, wiążący numer funkcji, enkoder parametrów wejściowych, dekoder wyników i dekoder błędów.
- `ty.d.ts` deklaruje nazwane krotki struktur, stałe indeksów tylko do odczytu, unie enumów i warianty z obciążeniem.
- Komentarze `///` są przenoszone do JS i `.d.ts`, konwertowane na JSDoc.

## Ograniczenia

- `HashMap` i `HashSet` nie posiadają kodowania/dekodowania icode, należy użyć `BTreeMap` i `BTreeSet`.
- Typy rekurencyjne są odrzucane, ponieważ wygenerowany kod JS do kodowania/dekodowania nie potrafi wyrazić cykli.
- Parametry wejściowe `&[u8]` w strukturach opakowujących są dekodowane jako `Vec<u8>`, a następnie pożyczane w momencie wywołania, ponieważ icode nie posiada dekodera dla pożyczanych wycinków bajtów.
- `Cow` obsługuje wyłącznie `str`; jawne żywotności dopuszczają tylko `'_`, `'static` oraz nazwane żywotności są odrzucane; zmienne parametry wejściowe oparte na pożyczaniu nie są obsługiwane.
- `cfg` i `cfg_attr` nie mogą warunkować elementów API, pól struktur ani wariantów wyliczeń; generator nie jest w stanie obliczyć docelowej funkcji feature w wierszu poleceń i zgłosi błąd wraz z lokalizacją w kodzie źródłowym.
