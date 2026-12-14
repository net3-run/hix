[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Cinese semplificato](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Strumento di scansione zero-macro e generazione di codice per lo stack tecnologico dell'API hio.

Legge il codice sorgente Rust nella directory convenzionata, analizza tutti i tipi di formato lineare raggiungibili dalle funzioni async pubbliche e genera un distributore Rust stabile insieme a un modulo di codifica/decodifica per browser coerente a livello di byte con l'icode di Rust.

## Installazione

```sh
cargo install --path gen
```

## Utilizzo

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametri:

- `<api_dir>`: directory contenente `mod.rs` o `lib.rs`; ogni sottomodulo pubblico al suo interno corrisponde a un gruppo di routing.
- `--rs`: directory di output per `func.rs`, `mod.rs` e i distributori di routing.
- `--js`: directory di output per i moduli di codifica/decodifica, le costanti e le dichiarazioni `.d.ts`.
- `--runtime`: percorso di importazione del runtime front-end; di default `./_.js`.
- `--icode-pkg`: nome del pacchetto o percorso del codice sorgente per il runtime icode front-end; di default `@i18n.site/icode`.
- `--bigint-type`: alias di tipo da mappare alla codifica/decodifica BigInt `u64n` o `i64n`; può essere specificato più volte o separato da virgole.

## Convenzioni di scansione

I routing sono i sottomoduli pubblici in `api_dir`; ogni `async fn` pubblica nel modulo costituisce un'interfaccia, e l'ordine dei parametri corrisponde all'ordine del formato lineare. I moduli pubblici annidati sotto un routing appartengono ancora a quel gruppo.

I parametri del framework non compaiono nella firma front-end:

- `&Ctx`.
- `SetCookie` e `SetHeader`: la presenza di uno qualsiasi contrassegna l'interfaccia come scrittura degli header di risposta.
- `Ext<T>`: estratto dal contesto della richiesta e passato come `Ext(Rc<T>)`.
- `StreamTx<T>`: contrassegna l'interfaccia come chiamata in streaming lato server, con tipo di elemento `T`.

Gli altri parametri sono tutti input di business. La funzione restituisce `hio_api_core::Result<T>` o `hio_api_core::Result<T, E>`; le funzioni in streaming restituiscono `hio_api_core::Result<()>` o `hio_api_core::Result<(), E>`. I parametri o gli elementi di streaming di tipo `Result<T, E>` a livello lineare devono specificare entrambi i parametri di tipo e vengono renderizzati come `core::result::Result`.

I percorsi dei prodotti generati devono essere in ASCII. Dopo la normalizzazione case-insensitive in ASCII, vengono verificati contro i file integrati e tra loro; percorsi non ASCII o collisioni interrompono l'esecuzione prima della scrittura di qualsiasi file.

## Numerazione stabile delle funzioni

Prima della generazione viene letta l'enumerazione `Func` della sessione precedente. Le varianti esistenti mantengono il proprio numero; quelle eliminate vengono conservate con un commento `// Variant = Id,`. Le nuove varianti ricevono numeri consecutivi a partire dal valore massimo storico. I numeri non vengono riassegnati ad altre funzioni, garantendo la compatibilità con i client precedenti durante gli aggiornamenti graduali. La numerazione deriva esclusivamente da `func.rs` nella directory di output: se tale file manca mentre altri file generati esistono ma non sono leggibili o analizzabili, la generazione fallisce senza riassegnare i numeri; per ricalcolare esplicitamente la numerazione è necessario eliminare l'intera directory di output.

## Incapsulamento degli input

Tutti gli input di business vengono decodificati in un unico punto:

- Nessun input di business: il payload della richiesta è vuoto.
- L'unico input di business è una struct: viene decodificata direttamente.
- L'unico input di business è uno scalare, un contenitore, una tupla o un'enumerazione, oppure sono presenti più input: viene generata una struct nascosta `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` mantiene il prestito, pertanto la struct di incapsulamento include un lifetime; `&[u8]` viene memorizzato come `Vec<u8>` e prestato al momento della chiamata.
- A `Option<T>` consecutivi in coda viene applicato automaticamente `#[icode(default)]`, consentendo ai client precedenti di ometterli.

Per ogni routing viene inoltre generato un `Service` che implementa `RpcHandler` e un costruttore `service()` utilizzabile con `Router::put`.

## Raggiungibilità dei tipi

Lo scanner traccia `mod`, `use` e `pub use` attraverso input, valori di ritorno, elementi di streaming ed errori di business, coprendo le dipendenze di percorso dell'intero workspace e generando solo i tipi effettivamente raggiungibili.

- Le struct e le enumerazioni generiche vengono istanziate in base agli argomenti concreti.
- Gli alias `type` vengono espansi automaticamente; per gli alias specificati con `--bigint-type` non viene generato alcun file, ma si utilizza direttamente la codifica/decodifica BigInt.
- Le annotazioni `#[icode(skip)]`, `#[icode(default)]` e i valori letterali `#[icode(default = ...)]` applicati ai campi vengono sincronizzati nello schema; `#[icode(default)]` senza valore viene dedotto solo tramite `Default::default()` se questa può essere riprodotta staticamente.
- Sia le annotazioni a livello di contenitore che a livello di campo `#[icode(...)]` vengono analizzate in modo rigoroso; attributi sconosciuti o `default = ...` non validi generano un errore.
- La generazione fallisce indicando file e riga di origine nei seguenti casi: implementazione manuale di `Default`, enumerazione senza `#[default]` o con più `#[default]`, campo di tipo `Result`, valore di default non letterale, campo non contrassegnato come default dopo un campo con default, oppure tipo raggiungibile privo delle derive `Encode` o `Decode`.

## Prodotti front-end

I prodotti front-end sono allineati a `icode.js`:

- Le espressioni composte duplicate vengono estratte in `_e.js` e `_d.js` e contrassegnate con `/*#__PURE__*/`; nello stesso namespace, i tipi con lo stesso formato lineare riesportano direttamente il primo codificatore/decodificatore.
- Per ogni tipo nominato vengono generati `<Name>E.js` e `<Name>D.js`.
- Gli indici dei campi delle struct vengono esportati come `export const Name = { field: 0 }`; anche i numeri delle varianti delle enumerazioni vengono esportati.
- Per ogni routing viene generato `<route>.js`, che importa `req` e `stream` da `--runtime` e associa il numero della funzione, il codificatore degli input, il decodificatore dei risultati e il decodificatore degli errori.
- `ty.d.ts` dichiara struct, tuple nominate, costanti di indice di sola lettura, unioni di enumerazioni e varianti con payload.
- I commenti `///` vengono propagati a JS e `.d.ts` e convertiti in JSDoc.

## Limitazioni

- `HashMap` e `HashSet` non dispongono di codifica/decodifica icode; si prega di utilizzare invece `BTreeMap` e `BTreeSet`.
- I tipi ricorsivi verranno rifiutati, poiché la codifica/decodifica JS generata non è in grado di esprimere cicli.
- I parametri di input `&[u8]` all'interno di strutture di incapsulamento vengono decodificati come `Vec<u8>` e successivamente presi in prestito al momento della chiamata, poiché icode non dispone di un decodificatore per i prestiti di slice di byte.
- `Cow` supporta solo `str`; per i cicli di vita espliciti è consentito solo `'_`; `'static` e i cicli di vita nominati verranno rifiutati; i parametri di input con prestito modificabile non sono supportati.
- `cfg` e `cfg_attr` non possono condizionare elementi API, campi di strutture o varianti di enum; il generatore non è in grado di valutare le feature target da riga di comando e restituirà un errore indicando la posizione nel codice sorgente.
