# hio_api_core

Ein Streaming-Batch-RPC-Kern auf Basis der hio-Einkern-Runtime und [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), aufgebaut auf [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Ein einzelner PUT-Request trägt einen Batch icode-kodierter Aufrufe. Der Server führt alle Teilaufrufe auf dem Kern aus, der die Verbindung angenommen hat, und schreibt die Ergebnisse in Fertigstellungsreihenfolge in einen explizit gerahmten Antwortstrom; ein einzelner Aufruf kann ebenfalls fortlaufend Daten senden. Enthält der Batch Aufrufe, die Antwort-Header schreiben, werden die Header erst nach Abschluss des letzten Header-Write-Aufrufs gesammelt gesendet.

## Kernmerkmale

- Der Request-Body ist ein `CallLi`; die Parallel-Listen liefern jeweils Aufrufnummer, Funktionsnummer und icode-kodierte Parameter. Beim Dekodieren wird überprüft, ob die Längen übereinstimmen, die Aufrufnummer ungleich 0 und nicht dupliziert ist sowie ob Batch-Größe und Byte-Limit eingehalten werden; überschrittene Request-Bodies werden bereits vor der Speicherzuweisung des spaltenbasierten Dekodierers abgelehnt.
- Der Antwortstrom verwendet im HTTP-Chunked-Body das explizite Framing `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; die Aufrufnummer beginnt bei 1, 0 ist für Batch-Ebene-Protokollfehler reserviert; das Parsen ist unabhängig von Paketgrenzen auf der Transporteene; variable Ganzzahlen nutzen kompaktes LEB128, Übersteuerung der Ganzzahlbreite oder nicht-minimale Kodierung mit Redundanzbytes werden als Protokollfehler abgelehnt.
- Das Frame-Parsing nutzt den Antwortpuffer direkt per Borrow, ohne die Payload zu kopieren; der Aufrufer kann Frame für Frame in Ankunftsreihenfolge lesen; bei Dekodierfehler wird der Cursor des Aufrufers nicht verschoben.
- Die Statuscodes decken ab: Erfolg, Streaming-Eintrag, Stream-Ende, Business-Fehler, Captcha, nicht angemeldet, keine Berechtigung, Rate-Limit, Funktion nicht gefunden, Parameterfehler, Batch-Limit überschritten, interner Fehler und Middleware-Fehler.
- Das Fehlermodell unterscheidet Framework-Status von stark typisierten Business-Fehlern; Business-Fehler lassen sich über `?` automatisch konvertieren, Statuscodes können roh zurückgegeben oder mit kodierter Payload getragen werden, und von Extraktoren zurückgegebener Status lässt sich in beliebige Business-Fehlertypen konvertieren.
- Konkurrente Teilaufrufe desselben Batches teilen sich den Request-Kontext. Custom-Extraktoren werden typbasiert gecacht; extrahieren mehrere Teilaufrufe gleichzeitig denselben Typ, wird `from_ctx` nur einmal ausgeführt, die übrigen warten und wiederverwenden das Ergebnis; auch Fehler werden wiederverwendet, bei Abbruch der Extraktionsaufgabe erhalten die Warteenden einen Fehler, statt unbegrenzt zu blockieren.
- `Ctx::attr` exponiert die von Middlewareen gesetzten Request-Attribute; externe `Extract`-Implementierungen lesen daraufhin diese Attribute, der Kern muss keine Business-Felder kennen. Geräte-Cookie, Captcha und vertrauenswürdige Client-IP finden sich in [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) bzw. [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Die Header-Write-Barriere wird per Compile-Time-Signatur markiert: Enthält der Batch keine Header-Write-Aufrufe, werden die Antwort-Header sofort gesendet; bei enthaltenen Header-Write-Aufrufen werden zunächst alle Teilaufrufe parallel ausgeführt, Frame-Ergebnisse normaler Aufrufe werden zwischengespeichert, und beim Abschluss des letzten Header-Write-Aufrufs werden die Header gesammelt und in einem einzigen Senden freigegeben. Die Barriere wird über das `Drop` des Aufruf-Senders abgerechnet; auch bei Panic oder Abbruch eines Header-Write-Aufrufs werden die Header dennoch gesendet.
- Aufrufe werden nach dem Terminator-Frame geschlossen; nachfolgende Duplikatsendungen werden ignoriert.
- Die serverseitige Streaming-Schnittstelle sendet über `StreamTx` fortlaufend Einträge; bricht der Client die Verbindung und wird dadurch der unterliegende Kanal geschlossen, gibt der Sendevorgang sofort einen Fehler zurück, sodass die Business-Task abbrechen kann.
- Sämtlicher Status nutzt `Rc`, `Cell` und `RefCell`; es werden keine inter-Kernel-Locks, atomaren Operationen oder boxierten Futures eingeführt.

## Verwendung

Das folgende Beispiel entspricht `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demo-Dispatcher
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

// Angemeldeten Benutzer pro Batch einmal extrahieren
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

// Demo-Business-Fehler
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Business-Funktion: `?` leitet den Extraktor-Status nach `Result<_, BizErr>` weiter
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// UTF-8-Parameter echo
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

`Extract::from_ctx` gibt das `Result` der Crate zurück, `Ctx::extract` gibt `StatusErr` zurück; beide Konvertierungen ermöglichen es Business-Funktionen, unabhängig davon, ob sie `Result<T>` oder `Result<T, BizErr>` zurückgeben, direkt `?` zum Weiterverschleifen zu verwenden.

## Schnittstellen

- `RpcHandler`: `writes_head` und `call`; die Dispatch-Logik für jede Funktionsgruppe wird von generiertem Code implementiert.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementiert `Handler`, wird direkt an `Router::put` gehängt, darüber können weitere Middleware-Schichten gestapelt werden.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` und `Ext`: Custom-Extraktor-Vertrag und Wrapper-Typ für Business-Funktionen.
- `SetHeader`: Antwort-Header anhängen und Statuscode überschreiben. `SetCookie`: Cookie anhängen.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, sendet `StreamItem`-Frames.
- `State`, `ApiErr`, `StatusErr`, `Result`: Statuscode, Fehlerträger, Extraktor-Status und Resultat-Alias.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` und `decode_frame_li`: Frame-Kodierung/-Dekodierung der Antwort, wobei `FrameRef` den Quellpuffer null-copy per Borrow nutzt.
- `CallLi` und `RpcCfg`: Request-Batch mit Anzahl, Länge und Obergrenze für den Ro-Request-Body.
