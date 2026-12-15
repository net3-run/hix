# hio_api_core

Sviluppato sul runtime a singolo nucleo hio e sul kernel RPC a batch in streaming di [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), basato su [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Una singola richiesta PUT trasporta una batch di chiamate codificate in icode. Il server esegue in modo concorrente tutte le sottochiamate sul nucleo che ha accettato la connessione e scrive i risultati in uno stream di risposta con framing esplicito in ordine di completamento; le singole chiamate possono anche spingere dati in modo continuo. Quando la batch contiene chiamate che scrivono gli header di risposta, gli header sono trattenuti fino al completamento dell'ultima chiamata che scrive gli header, poi vengono inviati tutti insieme.

## Funzionalità principali

- Il corpo della richiesta è `CallLi`; liste parallele forniscono rispettivamente il numero di sequenza della chiamata, l'ID della funzione e gli argomenti di input codificati in icode; durante la decodifica, verificare che le loro lunghezze corrispondano, che i numeri di sequenza delle chiamate siano diversi da zero e unici, e che il limite di conteggio batch e di byte sia rispettato; un corpo di richiesta che supera il limite viene rifiutato prima che la decodifica columnar allochi memoria.
- Lo stream di risposta utilizza un framing esplicito all'interno del corpo HTTP a chunk: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; i numeri di sequenza delle chiamate partono da 1, con 0 riservato agli errori di protocollo a livello di batch; l'analisi non dipende dai limiti dei pacchetti a livello di trasporto; gli interi a lunghezza variabile utilizzano il formato LEB128 compatto, e le codifiche non minimali che superano la larghezza dell'intero o utilizzano byte ridondanti vengono rifiutate come errori di protocollo.
- L'analisi dei frame utilizza direttamente il buffer di risposta senza copiare i payload, consentendo ai chiamanti di leggere i frame nell'ordine di arrivo. In caso di errore di decodifica, il cursore del chiamante non viene avanzato.
- I codici di stato coprono: successo, ingresso in streaming, fine dello stream, errore di business, codice di verifica, non autenticato, non autorizzato, limite di frequenza raggiunto, funzione non trovata, input non valido, limite batch superato, errore interno e errore di middleware.
- Il modello di errore distingue lo stato del framework dagli errori di business fortemente tipizzati. Gli errori di business possono essere convertiti automaticamente con `?`; i codici di stato possono essere restituiti nudi o con un payload codificato. Gli stati restituiti dagli estrattori possono essere convertiti anche in qualsiasi tipo di errore di business.
- Le sottochiamate concorrenti all'interno dello stesso batch condividono il contesto della richiesta. I custom extractor vengono memorizzati in cache per tipo: quando più sottochiamate estraggono contemporaneamente lo stesso tipo, `from_ctx` viene eseguito una sola volta e le altre attendono per riutilizzarne il risultato. Anche i fallimenti vengono condivisi; se il task di estrazione viene annullato, chi attende riceve l'errore anziché bloccarsi indefinitamente.
- `Ctx::attr` espone gli attributi della richiesta montati dai middleware, consentendo alle implementazioni esterne di `Extract` di leggerli senza che il kernel debba conoscere eventuali campi di business. Cookie del dispositivo, codici di verifica e IP di client attendibili sono forniti rispettivamente da [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) e [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- La barriera di scrittura degli header è determinata in fase di compilazione dalla firma: se il batch non contiene chiamate di scrittura degli header, gli header della risposta vengono inviati immediatamente. In caso contrario, tutte le sottochiamate vengono prima eseguite in modo concorrente, i frame di risultato delle chiamate ordinarie vengono trattenuti e, quando l'ultima chiamata di scrittura degli header termina, gli header vengono fusi e rilasciati in un'unica operazione. La barriera viene risolta dal `Drop` del sender della chiamata, pertanto gli header vengono rilasciati anche se una chiamata di scrittura degli header va in panic o viene annullata.
- Una chiamata viene chiusa dopo il frame di terminazione; i successivi invii duplicati vengono ignorati.
- L'interfaccia di streaming lato server invia continuamente le entry tramite `StreamTx`; quando la disconnessione di un client chiude il canale sottostante, l'invio restituisce immediatamente un errore, consentendo al task di business di terminare.
- Tutto lo stato utilizza `Rc`, `Cell` e `RefCell`; non vengono introdotte lock inter-core, operazioni atomiche né futuri boxed.

## Uso

L'esempio sottostante corrisponde a `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Dimostra il dispatcher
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

// Estrae l'utente autenticato una volta per ogni batch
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

// Illustra gli errori di business
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Funzione di business: `?` propaga lo stato dell'estrattore a `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Ripete in eco un parametro UTF-8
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

`Extract::from_ctx` restituisce il `Result` della crate; `Ctx::extract` restituisce `StatusErr`. Entrambe le conversioni consentono a una funzione di business di usare `?` per propagare direttamente gli errori, indipendentemente dal fatto che restituisca `Result<T>` o `Result<T, BizErr>`.

## Interfacce

- `RpcHandler`: `writes_head` e `call`; il codice generato implementa la dispatch per ogni gruppo di funzioni.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementa `Handler` e può essere montato direttamente su `Router::put` con ulteriori layer di middleware sovrapposti.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` ed `Ext`: il contratto per estrattori personalizzati e un tipo wrapper per le funzioni di business.
- `SetHeader`: aggiunge le intestazioni di risposta e sovrascrive il codice di stato. `SetCookie`: aggiunge un cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, che invia un frame `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: codici di stato, vettori di errore, stato dell'estrattore e alias di risultato.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` e `decode_frame_li`: codifica/decodifica dei frame di risposta, in cui `FrameRef` prende in prestito il buffer di origine con zero-copy.
- `CallLi` ed `RpcCfg`: batch di richieste con limiti sul numero di chiamate, sulla lunghezza e sulla dimensione del corpo della richiesta grezzo.
