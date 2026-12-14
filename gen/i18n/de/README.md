[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Englisch](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Einfaches Chinesisch](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Zero-Macro-Scan- und Codegenerierungswerkzeug für den hio-API-Technologie-Stack.

Es liest Rust-Quellcode aus dem konventionellen Verzeichnis, analysiert alle per Wire-Format aus öffentlichen asynchronen Funktionen erreichbaren Typen und erzeugt einen stabilen Rust-Dispecher sowie Browser-Codec-Module, die bytegenau mit Rust-icode übereinstimmen.

## Installation

```sh
cargo install --path gen
```

## Verwendung

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parameter:

- `<api_dir>`: Verzeichnis, das `mod.rs` oder `lib.rs` enthält; jeder öffentliche Untermodul entspricht einer Routengruppe.
- `--rs`: Ausgabeverzeichnis für `func.rs`, `mod.rs` und die Dispecher-Verzeichnisse der einzelnen Routen.
- `--js`: Ausgabeverzeichnis für Codec-Module, Konstanten und `.d.ts`-Deklarationen.
- `--runtime`: Importpfad für die Frontend-Runtime, Standard: `./_.js`.
- `--icode-pkg`: Paketname oder Quellpfad der Frontend-icode-Runtime, Standard: `@i18n.site/icode`.
- `--bigint-type`: Typalias, die auf die BigInt-Codierung von `u64n` bzw. `i64n` gemappt werden sollen; kann mehrfach übergeben oder durch Kommas getrennt werden.

## Scan-Konventionen

Routen sind öffentliche Untermodule unter `api_dir`; jeder öffentliche `async fn` innerhalb eines Moduls ist ein Endpoint, und die Parameterreihenfolge entspricht der Wire-Format-Reihenfolge. Unter Routen genestete öffentliche Module bleiben in der jeweiligen Routengruppe.

Framework-Parameter erscheinen nicht in der Frontend-Signatur:

- `&Ctx`.
- `SetCookie` und `SetHeader`; das Vorhandensein eines dieser Typen markiert den Endpoint als schreibend für Response-Header.
- `Ext<T>` wird aus dem Request-Kontext extrahiert und als `Ext(Rc<T>)` übergeben.
- `StreamTx<T>` markiert den Endpoint als serverseitiger Streaming-Call, dessen Elementtyp `T` ist.

Die übrigen Parameter sind geschäftliche Eingabeparameter. Funktionen geben `hio_api_core::Result<T>` oder `hio_api_core::Result<T, E>` zurück; Streaming-Funktionen geben `hio_api_core::Result<()>` oder `hio_api_core::Result<(), E>` zurück. Wire-Ebene `Result<T, E>` als Eingabeparameter oder Strom-Element muss beide Typargumente angeben und wird als `core::result::Result` gerendert.

Pfade generierter Artefakte müssen ASCII sein. Nach ASCII-Groß-/Kleinschreibungs-Faltung werden sie mit eingebauten Dateien und untereinander auf Doppelungen geprüft; Nicht-ASCII-Pfade oder Konflikte führen dazu, dass vor dem Schreiben einer einzigen Datei abgebrochen wird.

## Stabile Funktionsnummern

Vor der Generierung wird der `Func`-Enumerationstyp aus der letzten Ausführung gelesen. Vorhandene Varianten behalten ihre Nummer; gelöschte Varianten bleiben als Kommentar `// Variant = Id,` erhalten. Neue Varianten werden fortlaufend nach der historisch höchsten Nummer vergeben. Nummerierungen werden nicht anderen Funktionen zugeteilt; während eines Gray-Release-Upgrades bleiben ältere Clients kompatibel. Nummerierungen stammen ausschließlich aus `func.rs` im Ausgabeverzeichnis: Fehlt die Datei, während andere generierte Dateien vorhanden, nicht lesbar oder nicht parsbar sind, schlägt die Generierung fehl, statt neu zu nummerieren; nur das Löschen des gesamten Ausgabeverzeichnisses stellt eine explizite Re-Nummerierung dar.

## Verhüllung von Eingabeparametern

Geschäftliche Eingabeparameter werden an einer zentralen Stelle dekodiert:

- Keine geschäftlichen Eingabeparameter: Die Request-Payload ist leer.
- Einziges geschäftliches Eingabeparameter ist eine Struktur: Die Struktur wird direkt dekodiert.
- Einziges geschäftliches Eingabeparameter ist ein Skalar, Container, Tupel oder eine Enumerierung, oder es existieren mehrere Eingabeparameter: Es wird eine verborgene Struktur `#[derive(icode::Decode)] struct __<Route><Fn>Args` generiert.
- `&str` behält den Borrow, daher erhält die Wrapper-Struktur einen Lifetime-Parameter; `&[u8]` wird als `Vec<u8>` gespeichert und zum Aufruf erneut geliehen.
- Aufeinanderfolgende `Option<T>` am Ende erhalten automatisch `#[icode(default)]`; ältere Clients können diese weglassen.

Für jede Route wird zusätzlich ein `Service` generiert, der `RpcHandler` implementiert, sowie ein `service()`-Konstruktor für die Verwendung mit `Router::put`.

## Typ-Erreichbarkeit

Der Scanner verfolgt über Eingabeparameter, Rückgabewerte, Streaming-Elemente und geschäftliche Fehler entlang von `mod`, `use` und `pub use` Pfadabhängigkeiten im zugehörigen Workspace und generiert ausschließlich tatsächlich erreichbare Typen.

- Generische Strukturen und Enumerierungen werden anhand konkreter Argumente monomorphisiert.
- `type`-Aliase werden automatisch aufgelöst; per `--bigint-type` angegebene Aliase generieren keine Dateien, sondern verwenden direkt die BigInt-Codierung.
- `#[icode(skip)]`, `#[icode(default)]` und der Literal-Ausdruck `#[icode(default = ...)]` auf Feldern werden in das Schema übernommen; ein nacktes `#[icode(default)]` wird nur abgeleitet, wenn `Default::default()` statisch reproduzierbar ist.
- Sowohl auf Container- als auch auf Feldebene wird `#[icode(...)]` streng geparst; unbekanste Attribute und `default = ...` führen in jedem Fall zu einem Fehler.
- Die Generierung schlägt fehl und liefert Quelldatei und Zeilennummer, wenn: ein `Default` manuell implementiert ist, eine Enumerierung kein oder mehrere `#[default]`-Attribute aufweist, ein `Result`-Feld vorhanden ist, der Default-Wert kein Literal ist, hinter einem Default-Feld noch ein nicht mit Default markiertes Feld folgt, oder ein erreichbarer Typ über keine `Encode`- oder `Decode`-Ableitung verfügt.

## Frontend-Artefakte

Die Frontend-Artefakte richten sich nach `icode.js`:

- Wiederkehrende zusammengesetzte Ausdrücke werden in `_e.js` und `_d.js` extrahiert und mit `/*#__PURE__*/` markiert; Typen mit identischem Wire-Format im selben Namespace leiten den ersten Codec direkt weiter.
- Für jeden benannten Typ werden `<Name>E.js` und `<Name>D.js` generiert.
- Strukturfeldindizes werden als `export const Name = { field: 0 }` exportiert; Enumerierungsvarianten-Nummern werden ebenfalls exportiert.
- Für jede Route wird `<route>.js` generiert, das `req` und `stream` aus `--runtime` importiert und die Funktionsnummer, den Eingabecoder, den Ergebnisdekoder und den Fehlerdekoder bindet.
- `ty.d.ts` deklariert benannte Tupel für Strukturen, schreibgeschützte Index-Konstanten, Enumerierungs-Unionen und beladene Varianten.
- `///`-Kommentare werden in JS- und `.d.ts`-Dateien durchgereicht und in JSDoc umgewandelt.

## Einschränkungen

- `HashMap` und `HashSet` verfügen über keinen icode-Codec. Verwenden Sie stattdessen `BTreeMap` und `BTreeSet`.
- Rekursive Typen werden abgelehnt, da der generierte JS-Codec Zyklen nicht darstellen kann.
- Eingabeparameter vom Typ `&[u8]` werden in verpackten Strukturen als `Vec<u8>` dekodiert und erst beim Aufruf per Borrow geborgt, da icode keinen Decoder für geborgte Byte-Slices bietet.
- `Cow` unterstützt ausschließlich `str`; für explizite Lifetimes ist nur `'_` zulässig, `'static` und benannte Lifetimes werden abgelehnt; veränderbare Borrow-Eingabeparameter sind nicht unterstützt.
- `cfg` und `cfg_attr` können keine API-Elemente, Strukturfelder oder Enum-Varianten steuern; der Generator kann die Ziel-Feature auf der Kommandozeile nicht auswerten und meldet einen Fehler mit Quellcode-Position.
