# hio_api_core

Basato sul runtime single-core hio e sul kernel RPC per elaborazione batch in streaming di [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), è costruito su [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Una singola richiesta PUT trasporta un batch di chiamate codificate in icode. Il server esegue in parallelo tutte le sottochiamate sul core che ha accettato la connessione e scrive i risultati nel flusso di risposta, suddiviso esplicitamente in frame, secondo l'ordine di completamento; anche una singola chiamata può inviare dati in modo continuo. Se il batch contiene chiamate che scrivono l'intestazione di risposta, quest'ultima viene inviata in un'unica soluzione solo al termine dell'ultima chiamata che la scrive.

## Caratteristiche principali

- Il corpo della richiesta è un `CallLi`: le liste parallele indicano rispettivamente il numero di sequenza della chiamata, l'ID della funzione e i parametri d'ingresso codificati in icode. Durante la decodifica vengono verificati la coerenza delle lunghezze, il fatto che i numeri di sequenza siano diversi da 0 e non si ripetano, nonché il numero di batch e il limite massimo di byte; i corpi delle richieste che superano tali limiti vengono rifiutati prima dell'allocazione di memoria per la decodifica in formato tabellare.
- Il flusso di risposta utilizza, all'interno del chunking HTTP, frame espliciti `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`. I numeri di sequenza delle chiamate partono da 1, mentre lo 0 è riservato agli errori di protocollo a livello di batch; l'analisi non dipende dai confini di suddivisione del livello di trasporto. Gli interi a lunghezza variabile adottano la codifica compatta LEB128: le codifiche che superano la larghezza dell'intero o che utilizzano byte ridondanti non minimali vengono rifiutate come errori di protocollo.
- L'analisi dei frame riutilizza direttamente il buffer di risposta senza copiare il payload; il chiamante può leggere i frame uno alla volta nell'ordine in cui arrivano. In caso di errore di decodifica, il cursore del chiamante non viene spostato.
- I codici di stato coprono: successo, elemento in streaming, fine dello streaming, errore applicativo, codice di verifica, non autenticato, permessi insufficienti, limitazione della frequenza, funzione inesistente, parametri non validi, batch eccessivo, errore interno ed errore del middleware.
- Il modello di errore distingue tra lo stato del framework e gli errori applicativi fortemente tipizzati. Gli errori applicativi possono essere convertiti automaticamente con `?`; i codici di stato possono essere restituiti nudi o accompagnati da un payload codificato, e anche lo stato restituito dall'extractor può essere convertito in qualsiasi tipo di errore applicativo.
- Le sottochiamate concorrenti dello stesso batch condividono il contesto della richiesta. Gli extractor personalizzati vengono memorizzati nella cache in base al tipo: quando più sottochiamate estraggono contemporaneamente lo stesso tipo, `from_ctx` viene eseguito una sola volta, mentre le altre attendono e ne riutilizzano il risultato. Anche in caso di errore il risultato viene riutilizzato; se il task di estrazione viene annullato, chi è in attesa riceve l'errore anziché rimanere bloccato indefinitamente.
- `Ctx::attr` espone gli attributi della richiesta montati dal middleware, consentendo alle implementazioni esterne di `Extract` di leggerli senza che il kernel debba conoscere alcun campo applicativo. Cookie del dispositivo, codici di verifica e IP dei client attendibili sono gestiti rispettivamente da [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) e [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- La barriera per la scrittura dell'intestazione è contrassegnata dalla firma a tempo di compilazione: se il batch non contiene chiamate che scrivono l'intestazione, questa viene inviata immediatamente; in caso contrario, vengono prima eseguite in parallelo tutte le sottochiamate, i frame di risultato delle chiamate ordinarie vengono temporaneamente archiviati e, al termine dell'ultima chiamata che scrive l'intestazione, quest'ultima viene unita e inviata in un'unica soluzione. La barriera viene gestita dal `Drop` del mittente della chiamata, garantendo che l'intestazione di risposta venga comunque inviata anche se la chiamata che la scrive va in panic o viene annullata.
- La chiamata viene chiusa dopo il frame di terminazione; eventuali invii successivi duplicati vengono ignorati.
- L'interfaccia di streaming del server invia continuamente elementi tramite `StreamTx`; quando la chiusura del canale sottostante è causata dalla disconnessione del client, l'invio restituisce immediatamente un errore, consentendo al task applicativo di terminare.
- Tutti gli stati utilizzano `Rc`, `Cell` e `RefCell`, senza introdurre lock tra core, operazioni atomiche o future impacchettati.

## Utilizzo

L'esempio seguente corrisponde a `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demo del distributore
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, func_id: u32) -> bool {
    func_id == 2
  }

  async fn call(
    &self,
    ctx: Rc<Ctx>,
    func_id: u32,
    _call_id: u32,
    arg: Vec<u8>,
    tx: FrameTx,
  ) {
    match func_id {
      1 => {
        let _ = tx.reply(echo(&arg)).await;
      }
      2 => {
        SetCookie::new(Rc::clone(&ctx)).set_max("sid", "token");
        let _ = tx.ok(&"signed in").await;
      }
      3 => {
        let stream = tx.stream_tx::<u32>();
        for item in [1, 2, 3] {
          if stream.send(&item).await.is_err() {
            return;
          }
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      4 => {
        let _ = tx.reply(profile(&ctx).await).await;
      }
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

// Estrae una volta sola l'utente autenticato per ogni batch
struct AuthUser {
  name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Some(name) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

// Demo degli errori applicativi
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Funzione applicativa: `?` propaga lo stato dell'extractor a `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Restituisce in eco un parametro UTF-8
fn echo(arg: &[u8]) -> Result<String> {
  Ok(from_utf8(arg).unwrap_or_default().to_owned())
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new().put("/rpc", RpcService::new(Api));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

`Extract::from_ctx` restituisce il `Result` del crate, mentre `Ctx::extract` restituisce `StatusErr`; queste due conversioni consentono alle funzioni applicative, indipendentemente dal fatto che restituiscano `Result<T>` o `Result<T, BizErr>`, di propagare direttamente i risultati con `?`.

## Interfacce

- `RpcHandler`: `writes_head` e `call`; il codice generato implementa la distribuzione per ogni gruppo di funzioni.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementa `Handler` e può essere montato direttamente su `Router::put`, consentendo di aggiungere ulteriori livelli di middleware.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` ed `Ext`: contratto per extractor personalizzati e tipo di wrapper per le funzioni applicative.
- `SetHeader`: aggiunge intestazioni di risposta e sovrascrive il codice di stato. `SetCookie`: aggiunge cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, per inviare frame `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: alias per codici di stato, caricatori di errore, stato dell'extractor e risultati.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` e `decode_frame_li`: codifica e decodifica dei frame di risposta; `FrameRef` prende in prestito il buffer sorgente senza copie.
- `CallLi` e `RpcCfg`: batch di richieste e limiti per numero di elementi, lunghezza e corpo originale della richiesta.
