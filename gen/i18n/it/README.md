[![licenza](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Cinese semplificato](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Uno strumento di scansione e generazione di codice a macro zero per lo stack hio API.

Legge il codice sorgente Rust da una directory convenzionale, risolve tutti i tipi di formato di rete raggiungibili dalle funzioni async pubbliche e genera un dispatcher Rust stabile insieme a moduli di codifica/decodifica per browser compatibili a livello di byte con icode di Rust.

## Installazione

```sh
cargo install --path gen
```

## Utilizzo

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametri:

- `<api_dir>`: La directory contenente `mod.rs` o `lib.rs`; ogni sottomodulo pubblico al suo interno corrisponde a un gruppo di route.
- `--rs`: Directory di output per `func.rs`, `mod.rs` e i file di dispatcher per ogni route.
- `--js`: Directory di output per i moduli di codifica/decodifica, le costanti e le dichiarazioni `.d.ts`.
- `--runtime`: Percorso di importazione per il runtime frontend, predefinito `./_.js`.
- `--icode-pkg`: Nome del pacchetto o percorso sorgente per il runtime icode frontend, predefinito `@i18n.site/icode`.
- `--bigint-type`: Alias di tipo da mappare a `u64n` o `i64n` per la codifica/decodifica di BigInt; possono essere specificati più volte o separati da virgole.

## Convenzioni di scansione

Le route sono sottomoduli pubblici all'interno di `api_dir`; ogni `async fn` pubblica in un modulo rappresenta un'interfaccia, e l'ordine dei parametri definisce l'ordine nel formato di rete. I moduli pubblici annidati all'interno di una route rimangono nel relativo gruppo di route.

I parametri del framework sono esclusi dalle firme frontend:

- `&Ctx`.
- `SetCookie` e `SetHeader`—se uno dei due è presente, l'interfaccia viene contrassegnata come destinata a scrivere gli header di risposta.
- `Ext<T>`—estratto dal contesto della richiesta e passato come `Ext(Rc<T>)`.
- `StreamTx<T>`—contrassegna l'interfaccia come una chiamata a streaming lato server; il tipo di ingresso è `T`.

Tutti gli altri parametri sono input di business. La funzione restituisce `hio_api_core::Result<T>` o `hio_api_core::Result<T, E>`; le funzioni a streaming restituiscono `hio_api_core::Result<()>` o `hio_api_core::Result<(), E>`. I parametri di input o gli elementi di stream di tipo `Result<T, E>` a livello di rete devono specificare esplicitamente entrambi i parametri di tipo e vengono renderizzati come `core::result::Result`.

I percorsi degli artefatti generati devono essere in ASCII. Dopo la conversione a maiuscolo/minuscolo ASCII, i percorsi vengono controllati per eventuali duplicati rispetto ai file integrati e tra di loro; i percorsi non ASCII o i conflitti interrompono l'esecuzione prima che venga scritto qualsiasi file.

## Numerazione stabile delle funzioni

Prima della generazione viene letto l'enum `Func` precedente. Le varianti esistenti mantengono i propri numeri; le varianti eliminate vengono conservate come commenti `// Variant = Id,`; le nuove varianti proseguono dopo il numero storico più alto. I numeri non vengono mai riassegnati ad altre funzioni, in modo che i client precedenti rimangano compatibili durante gli aggiornamenti canary. I numeri provengono esclusivamente da `func.rs` nella directory di output: se questo file manca mentre altri file generati sono ancora presenti, illeggibili o non analizzabili, la generazione fallisce completamente anziché riassegnare i numeri; eliminare l'intera directory di output è il modo esplicito per riassegnare i numeri.

## Incapsulamento dei parametri di input

I parametri di input di business vengono decodificati in modo uniforme in un unico punto:

- Nessun parametro di input di business: il payload della richiesta è vuoto.
- L'unico input di business è una struct: la struct viene decodificata direttamente.
- L'unico input di business è uno scalare, un contenitore, una tupla o un enum, oppure sono presenti più input: viene generata una struct nascosta `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- Gli prestiti `&str` vengono preservati, quindi la struct di incapsulamento include un lifetime; `&[u8]` viene memorizzato come `Vec<u8>` e riprestato al momento della chiamata.
- I campi consecutivi finali di tipo `Option<T>` ricevono automaticamente `#[icode(default)]`, in modo che i client più vecchi possano ometterli.

Ogni route genera anche un `Service` che implementa `RpcHandler` e un costruttore `service()` da utilizzare con `Router::put`.

## Raggiungibilità dei tipi

Lo scanner traccia `mod`, `use` e `pub use` lungo i parametri di input, i valori di ritorno, le voci di streaming e gli errori di business, coprendo le dipendenze di percorso all'interno del workspace, e genera solo i tipi effettivamente raggiungibili.

- Le struct e gli enum generici vengono monomorfizzati in base ai propri argomenti di tipo concreti.
- Gli alias `type` vengono espansi automaticamente; gli alias specificati tramite `--bigint-type` non generano file e utilizzano direttamente il codec BigInt.
- Gli attributi a livello di campo `#[icode(skip)]`, `#[icode(default)]` e il valore letterale `#[icode(default = ...)]` vengono sincronizzati nello schema; un semplice `#[icode(default)]` viene derivato solo da un `Default::default()` che può essere riprodotto staticamente.
- Sia gli attributi a livello di contenitore che quelli a livello di campo `#[icode(...)]` vengono analizzati rigorosamente; attributi sconosciuti e `default = ...` producono sempre errori.
- La generazione fallisce indicando il file sorgente e il numero di riga quando un'implementazione `Default` è scritta manualmente, un enum manca di `#[default]` o ne possiede più di una, è presente un campo `Result`, il valore predefinito non è un letterale, un campo senza predefinito esplicito segue un campo con predefinito, oppure un tipo raggiungibile non dispone dei derive `Encode`/`Decode`.

## Artefatti frontend

Gli artefatti frontend rispecchiano `icode.js`:

- Le espressioni composte ripetute vengono estratte in `_e.js` e `_d.js`, contrassegnate con `/*#__PURE__*/`; i tipi con formati di serializzazione identici all'interno dello stesso namespace riesportano direttamente il primo codec.
- Ogni tipo nominato genera `<Name>E.js` e `<Name>D.js`.
- Gli indici dei campi delle struct vengono esportati come `export const Name = { field: 0 }`; i numeri delle varianti degli enum vengono esportati in modo analogo.
- Ogni route genera `<route>.js`, importando `req` e `stream` da `--runtime`, e collegando il numero della funzione, il codificatore degli input, il decodificatore dei risultati e il decodificatore degli errori.
- `ty.d.ts` dichiara tuple nominate per le struct, costanti di indice di sola lettura, unioni per gli enum e varianti che trasportano payload.
- I commenti di documentazione `///` vengono mantenuti in JS e `.d.ts`, convertiti in JSDoc.

## Limitazioni

- `HashMap` e `HashSet` non dispongono di un codec icode; utilizzare invece `BTreeMap` e `BTreeSet`.
- I tipi ricorsivi vengono rifiutati perché il codec JS generato non può esprimere cicli.
- Gli input di tipo `&[u8]` vengono decodificati come `Vec<u8>` nella struct wrapper e ripresi in prestito al momento della chiamata, poiché icode non dispone di un decodificatore per slice di byte in prestito.
- `Cow` supporta solo `str`; i lifetime espliciti consentono solo `'_`, mentre `'static` e i lifetime nominati vengono rifiutati; gli input di prestito mutabile non sono supportati.
- `cfg` e `cfg_attr` non possono essere utilizzati per condizionare elementi dell'API, campi delle struct o varianti degli enum; il generatore non può valutare la feature target sulla riga di comando e segnalerà un errore indicando la posizione nel codice sorgente.
