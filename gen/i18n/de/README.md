[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Englisch](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Vereinfachtes Chinesisch](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Ein makrofreies Scanning- und Codegenerierungstool für den hio-API-Stack.

Es liest Rust-Quellcode aus einem konventionellen Verzeichnis, löst alle von öffentlichen asynchronen Funktionen erreichbaren Drahtformat-Typen auf und erzeugt einen stabilen Rust-Dispatcher sowie Browser-Kodierungs-/Dekodierungsmodule, die bytekompatibel mit Rust-icode sind.

## Installation

```sh
cargo install --path gen
```

## Verwendung

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parameter:

- `<api_dir>`: Das Verzeichnis, das `mod.rs` oder `lib.rs` enthält; jedes öffentliche Untermodul darunter entspricht einer Routengruppe.
- `--rs`: Ausgabeverzeichnis für `func.rs`, `mod.rs` und Dispatcher-Dateien pro Route.
- `--js`: Ausgabeverzeichnis für Kodierungs-/Dekodierungsmodule, Konstanten und `.d.ts`-Deklarationen.
- `--runtime`: Importpfad für die Frontend-Laufzeitumgebung, Standard `./_.js`.
- `--icode-pkg`: Paketname oder Quellpfad für die Frontend-icode-Laufzeitumgebung, Standard `@i18n.site/icode`.
- `--bigint-type`: Typaliasen, die auf `u64n` oder `i64n` für BigInt-Kodierung/-Dekodierung abgebildet werden; kann mehrfach oder kommagetrennt übergeben werden.

## Scan-Konventionen

Routen sind öffentliche Untermodule unter `api_dir`; jede öffentliche `async fn` innerhalb eines Moduls ist eine Schnittstelle, und die Parameterreihenfolge definiert die Drahtformat-Reihenfolge. Verschachtelte öffentliche Module unter einer Route verbleiben in dieser Routengruppe.

Framework-Parameter werden aus den Frontend-Signaturen ausgeschlossen:

- `&Ctx`.
- `SetCookie` und `SetHeader` – falls einer davon vorkommt, wird die Schnittstelle als schreibend für Antwort-Header markiert.
- `Ext<T>` – wird aus dem Anfragekontext extrahiert und als `Ext(Rc<T>)` übergeben.
- `StreamTx<T>` – markiert die Schnittstelle als serverseitigen Streaming-Aufruf; der Einstiegstyp ist `T`.

Alle übrigen Parameter sind geschäftliche Eingabeparameter. Die Funktion gibt `hio_api_core::Result<T>` oder `hio_api_core::Result<T, E>` zurück; Streaming-Funktionen geben `hio_api_core::Result<()>` oder `hio_api_core::Result<(), E>` zurück. Drahtebene-`Result<T, E>`-Eingabeparameter oder Stream-Elemente müssen beide Typparameter explizit angeben und werden als `core::result::Result` dargestellt.

Pfade generierter Artefakte müssen ASCII sein. Nach ASCII-Groß-/Kleinschreibungsnormalisierung werden Pfade auf Duplikate sowohl gegenüber integrierten Dateien als auch untereinander geprüft; nicht-ASCII-Pfade oder Konflikte führen zu einem Abbruch, bevor Dateien geschrieben werden.

## Stabile Funktionsnummerierung

Vor der Generierung wird das vorherige `Func`-Enum gelesen. Bestehende Varianten behalten ihre Nummern; gelöschte Varianten werden als `// Variant = Id,`-Kommentare beibehalten; neue Varianten setzen nach der höchsten historischen Nummer fort. Nummern werden niemals anderen Funktionen zugewiesen, sodass alte Clients während Canary-Upgrades weiterhin kompatibel bleiben. Nummern stammen ausschließlich aus `func.rs` im Ausgabeverzeichnis: Fehlt diese Datei, während andere generierte Dateien noch vorhanden, unlesbar oder unparsebar sind, schlägt die Generierung direkt fehl, anstatt neu zu nummerieren; das Löschen des gesamten Ausgabeverzeichnisses ist der explizite Weg zur Neunummerierung.

## Umschließung von Eingabeparametern

Business-Eingabeparameter werden an einer einzigen Stelle einheitlich dekodiert:

- Keine Business-Eingabeparameter: Die Anfrage-Last ist leer.
- Die einzige Business-Eingabe ist eine Struktur: Die Struktur wird direkt dekodiert.
- Die einzige Business-Eingabe ist ein Skalar, Container, Tupel oder Enum, oder es gibt mehrere Eingaben: Eine versteckte `#[derive(icode::Decode)] struct __<Route><Fn>Args` wird generiert.
- `&str`-Borrowings werden beibehalten, sodass die Umschließungsstruktur eine Lebensdauer mitführt; `&[u8]` wird als `Vec<u8>` gespeichert und zum Aufrufzeitpunkt erneut geborrows.
- Aufeinanderfolgende `Option<T>`-Felder am Ende erhalten automatisch `#[icode(default)]`, sodass ältere Clients sie weglassen können.

Jede Route generiert außerdem einen `Service`, der `RpcHandler` implementiert, sowie einen `service()`-Konstruktor zur Verwendung mit `Router::put`.

## Erreichbarkeit von Typen

Der Scanner verfolgt `mod`, `use` und `pub use` entlang von Eingabeparametern, Rückgabewerten, Streaming-Einträgen und Business-Fehlern, berücksichtigt Pfadabhängigkeiten innerhalb des Arbeitsbereichs und generiert nur tatsächlich erreichbare Typen.

- Generische Strukturen und Enums werden basierend auf ihren konkreten Typarametern monomorphisiert.
- `type`-Aliase werden automatisch erweitert; über `--bigint-type` angegebene Aliase generieren keine Dateien und verwenden den BigInt-Codec direkt.
- `#[icode(skip)]`, `#[icode(default)]` und das Literal `#[icode(default = ...)]` auf Feldebene werden in das Schema übernommen; ein reines `#[icode(default)]` wird nur von einem `Default::default()` abgeleitet, das statisch reproduzierbar ist.
- Sowohl `#[icode(...)]` auf Container- als auch auf Feldebene werden streng geparst; unbekannte Attribute und `default = ...` erzeugen stets Fehler.
- Die Generierung schlägt mit der Quelldatei und der Zeilennummer fehl, wenn eine `Default`-Implementierung manuell geschrieben wurde, einem Enum `#[default]` fehlt oder es mehrere davon hat, ein `Result`-Feld vorhanden ist, der Standardwert kein Literal ist, ein Feld ohne expliziten Standardwert auf ein Standardfeld folgt oder ein erreichbarer Typ keine `Encode`-/`Decode`-Derives besitzt.

## Frontend-Artefakte

Frontend-Artefakte spiegeln `icode.js` wider:

- Wiederholte zusammengesetzte Ausdrücke werden in `_e.js` und `_d.js` extrahiert und mit `/*#__PURE__*/` markiert; Typen mit identischen Wire-Formaten innerhalb desselben Namensraums re-exportieren den ersten Codec direkt.
- Jeder benannte Typ generiert `<Name>E.js` und `<Name>D.js`.
- Strukturfeld-Indizes werden als `export const Name = { field: 0 }` exportiert; Enum-Varianten-Nummern werden ähnlich exportiert.
- Jede Route generiert `<route>.js`, importiert `req` und `stream` aus `--runtime` und bindet die Funktionsnummer, den Eingabe-Encoder, den Ergebnis-Decoder und den Fehler-Decoder.
- `ty.d.ts` deklariert benannte Tupel von Strukturen, schreibgeschützte Indexkonstanten, Enum-Unionen und Varianten mit Nutzdaten.
- `///`-Dokumentationskommentare werden nach JS und `.d.ts` übernommen und in JSDoc umgewandelt.

## Einschränkungen

- `HashMap` und `HashSet` haben keinen icode-Codec; verwenden Sie stattdessen `BTreeMap` und `BTreeSet`.
- Rekursive Typen werden abgelehnt, da der generierte JS-Codec keine Zyklen darstellen kann.
- `&[u8]`-Eingaben werden im Wrapper-Struktur als `Vec<u8>` dekodiert und zum Aufrufzeitpunkt erneut geborgt, da icode keinen Decoder für geborgte Byte-Slices besitzt.
- `Cow` unterstützt nur `str`; explizite Lebensdauern erlauben nur `'_`, während `'static` und benannte Lebensdauern abgelehnt werden; Eingaben mit veränderbarem Borrow werden nicht unterstützt.
- `cfg` und `cfg_attr` können nicht verwendet werden, um API-Elemente, Strukturfelder oder Enum-Varianten zu steuern; der Generator kann das Zielmerkmal nicht auf der Befehlszeile auswerten und meldet einen Fehler mit der Position im Quellcode.
