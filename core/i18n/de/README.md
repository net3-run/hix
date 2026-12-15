# hio_api_core

Basierend auf der hio-Einkern-Laufzeitumgebung und dem Streaming-Batch-RPC-Kernel aus [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), aufbauend auf [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Eine einzelne PUT-Anfrage transportiert einen Batch icode-kodierter Aufrufe. Der Server führt alle Subaufrufe parallel auf dem Kern aus, der die Verbindung angenommen hat, und schreibt die Ergebnisse in einen explizit gerahmten Antwortstrom in Reihenfolge der Fertigstellung; einzelne Aufrufe können zudem Daten kontinuierlich senden. Enthält der Batch Aufrufe, die Antwort-Header schreiben, werden die Header zurückgehalten, bis der letzte header-schreibende Aufruf abgeschlossen ist, und dann gemeinsam gesendet.

## Wichtige Funktionen

- Der Anfrageninhalt ist `CallLi`; parallele Listen liefern jeweils die Sequenznummer des Aufrufs, die Funktions-ID und die icode-kodierten Eingabeargumente; während der Dekodierung wird validiert, dass ihre Längen übereinstimmen, die Sequenznummern der Aufrufe nicht null und eindeutig sind und die Batch-Anzahl sowie das Byte-Limit eingehalten werden; ein limitüberschreitender Anfrageninhalt wird abgelehnt, bevor das spaltenorientierte Dekodieren Speicher zuweist.
- Der Antwortstrom verwendet explizites Framing innerhalb des HTTP-Chunked-Body: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; die Sequenznummern der Aufrufe beginnen bei 1, wobei 0 für Protokollfehler auf Batch-Ebene reserviert ist; das Parsen ist unabhängig von Paketgrenzen der Transportschicht; variable Längen-Ganzzahlen verwenden kompaktes LEB128, und nicht-minimale Kodierungen, die die Ganzzahlbreite überschreiten oder redundante Bytes verwenden, werden als Protokollfehler abgelehnt.
- Das Frame-Parsing leiht den Antwortpuffer direkt aus, ohne Nutzlasten zu kopieren, sodass Aufrufer Frames in Ankunftsreihenfolge lesen können. Bei einem Dekodierfehler wird der Cursor des Aufrufers nicht weiterbewegt.
- Statuscodes umfassen Erfolg, Streaming-Eintrag, Stream-Ende, Geschäftsfehler, Prüfcode, nicht authentifiziert, nicht autorisiert, ratenbegrenzt, Funktion nicht gefunden, ungültige Eingabe, Batch-Limit überschritten, interner Fehler und Middleware-Fehler.
- Das Fehlermodell unterscheidet Framework-Status von stark typisierten Geschäftsfehlern. Geschäftsfehler können mit `?` automatisch konvertiert werden; Statuscodes können unverändert oder mit einer kodierten Nutzlast zurückgegeben werden. Von Extraktoren zurückgegebene Status können ebenfalls in einen beliebigen Geschäftsfehlertyp konvertiert werden.
- Gleichzeitige Unteranrufe innerhalb desselben Batches teilen sich den Anfragekontext. Benutzerdefinierte Extraktoren werden nach Typ zwischengespeichert: Wenn mehrere Unteranrufe gleichzeitig denselben Typ extrahieren, wird `from_ctx` nur einmal ausgeführt, während die übrigen darauf warten, das Ergebnis wiederzuverwenden. Fehler werden ebenfalls geteilt; wird die Extrahieraufgabe abgebrochen, erhalten wartende Aufrufe den Fehler, anstatt unendlich zu blockieren.
- `Ctx::attr` stellt vom Middleware montierte Anfrageattribute bereit, sodass externe `Extract`-Implementierungen diese lesen können, ohne dass der Kernel Kenntnis von geschäftsspezifischen Feldern haben muss. Geräte-Cookies, Verifizierungscodes und vertrauenswürdige Client-IP-Adressen werden jeweils von [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) und [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) bereitgestellt.
- Die Header-Schreib-Barriere wird zur Kompilierzeit anhand der Signatur markiert: Enthält der Batch keine Aufrufe, die Header schreiben, werden die Antwort-Header sofort gesendet. Andernfalls werden zunächst alle Unteranrufe parallel ausgeführt, die Ergebnis-Frames gewöhnlicher Aufrufe werden zurückgehalten, und sobald der letzte header-schreibende Aufruf abgeschlossen ist, werden die Header zusammengeführt und in einem Durchgang freigegeben. Die Barriere wird durch das `Drop` des aufrufsenden Senders aufgelöst, sodass die Header auch dann freigegeben werden, wenn ein header-schreibender Aufruf einen Panic auslöst oder abgebrochen wird.
- Ein Aufruf wird nach seinem Terminierungsframe geschlossen; nachfolgende doppelte Sendevorgänge werden ignoriert.
- Die serverseitige Streaming-Schnittstelle sendet kontinuierlich Einträge über `StreamTx`; wenn eine Client-Trennung den zugrunde liegenden Kanal schließt, gibt der Sendevorgang sofort einen Fehler zurück, sodass die geschäftsspezifische Aufgabe beendet werden kann.
- Der gesamte Zustand verwendet `Rc`, `Cell` und `RefCell`; es werden keine core-übergreifenden Sperren, atomaren Operationen oder eingepackten Futures eingeführt.

## Verwendung

Das folgende Beispiel entspricht `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Zeigt den Dispatcher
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

// Extrahiert den angemeldeten Benutzer einmal pro Batch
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

// Zeigt Geschäftsfehler
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Geschäftsfunktion: `?` leitet den Extraktor-Status an `Result<_, BizErr>` weiter
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Gibt einen UTF-8-Parameter zurück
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

`Extract::from_ctx` gibt den `Result`-Typ des Crates zurück; `Ctx::extract` gibt `StatusErr` zurück. Beide Konvertierungen ermöglichen es einer Geschäftsfunktion, `?` zu verwenden, um Fehler direkt weiterzuleiten, unabhängig davon, ob sie `Result<T>` oder `Result<T, BizErr>` zurückgibt.

## Schnittstellen

- `RpcHandler`: `writes_head` und `call`; generierter Code implementiert die Weiterleitung für jede Funktionsgruppe.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementiert `Handler` und kann direkt auf `Router::put` montiert werden, mit zusätzlichen Middleware-Schichten darüber.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` und `Ext`: der Vertrag für benutzerdefinierte Extraktoren und ein Wrapper-Typ für Geschäftsfunktionen.
- `SetHeader`: fügt Antwort-Header hinzu und überschreibt den Statuscode. `SetCookie`: fügt ein Cookie hinzu.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, das ein `StreamItem`-Frame sendet.
- `State`, `ApiErr`, `StatusErr`, `Result`: Statuscodes, Fehlerträger, Extraktor-Status und Ergebnis-Aliase.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` und `decode_frame_li`: Kodierung/Dekodierung von Antwort-Frames, wobei `FrameRef` den Quellpuffer ohne Kopie ausleiht.
- `CallLi` und `RpcCfg`: Anfrages-Batch mit Grenzen für Aufrufanzahl, Länge und rohe Anfrageskörpergröße.
