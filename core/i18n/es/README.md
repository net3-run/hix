# hio_api_core

Núcleo de RPC de procesamiento por lotes en flujo continuo basado en el runtime mononúcleo de hio y [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), construido sobre [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Una sola petición PUT transporta un lote de invocaciones codificadas en icode. El servidor ejecuta de forma concurrente todas las subinvocaciones en el núcleo que aceptó la conexión y escribe los resultados en el flujo de respuesta con enmarcado explícito, en orden de finalización; una sola invocación también puede enviar datos de forma continua. Cuando el lote incluye invocaciones que escriben encabezados de respuesta, los encabezados se emiten de forma agrupada solo cuando la última invocación de escritura de encabezados termina.

## Características principales

- El cuerpo de la petición es `CallLi`; las listas en paralelo proporcionan respectivamente el número de orden de la invocación, el identificador de función y los parámetros de entrada codificados en icode. Durante la decodificación se verifica la coherencia de longitudes, que el número de orden no sea 0 ni se repita, y los límites de cantidad de lotes y de bytes; los cuerpos que exceden dichos límites se rechazan antes de que la decodificación columnar asigne memoria.
- El flujo de respuesta utiliza enmarcado explícito `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` dentro del cuerpo por bloques HTTP; el número de orden de invocación comienza en 1 y el 0 queda reservado para errores de protocolo a nivel de lote; el análisis no depende de los límites de segmentación de la capa de transporte; los enteros de longitud variable emplean LEB128 compacto y las codificaciones no mínimas que excedan el ancho del entero o que usen bytes redundantes se rechazan como errores de protocolo.
- El análisis de cuadros toma prestado directamente el búfer de respuesta sin copiar la carga; el llamador puede leer cuadro a cuadro en orden de llegada; en caso de fallo de decodificación, el cursor del llamador no se desplaza.
- Los códigos de estado cubren: éxito, entrada en flujo, fin del flujo, error de negocio, código de verificación, no autenticado, sin permisos, limitación de tasa, función inexistente, error de parámetros, excedente del lote, error interno y error de middleware.
- El modelo de errores distingue entre estados del marco y errores de negocio de tipo fuerte; los errores de negocio pueden convertirse automáticamente con `?`, los códigos de estado pueden devolverse sin más o portar una carga codificada, y los estados devueltos por los extractores también pueden convertirse en cualquier tipo de error de negocio.
- Las subinvocaciones concurrentes del mismo lote comparten el contexto de la petición. Los extractores personalizados se almacenan en caché por tipo; cuando varias subinvocaciones extraen simultáneamente el mismo tipo, `from_ctx` se ejecuta una sola vez y las demás esperan y reutilizan el resultado; los fallos también se reutilizan, y si la tarea de extracción se cancela, los que esperan reciben un error en lugar de quedar colgados indefinidamente.
- `Ctx::attr` expone los atributos de la petición montados por el middleware; las implementaciones externas de `Extract` leen estos atributos en consecuencia y el núcleo no necesita conocer ningún campo de negocio. La Cookie de dispositivo, el código de verificación y la IP de cliente confiable se encuentran respectivamente en [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) y [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- La barrera de escritura de encabezados se marca mediante la firma en tiempo de compilación: si el lote no contiene invocaciones de escritura de encabezados, los encabezados de respuesta se emiten de inmediato; si los contiene, primero se ejecutan de forma concurrente todas las subinvocaciones, los cuadros de resultado de las invocaciones normales se guardan temporalmente y, al terminar la última invocación de escritura de encabezados, se fusionan los encabezados de respuesta y se liberan de una sola vez. La barrera se resuelve mediante el `Drop` del transmisor de la invocación; incluso si una invocación de escritura de encabezados produce un panic o es cancelada, los encabezados de respuesta se emiten igualmente.
- La invocación se cierra tras el cuadro terminal; los envíos duplicados posteriores se ignoran.
- La interfaz de flujo del lado del servidor envía entradas de forma continua mediante `StreamTx`; cuando la desconexión del cliente provoca el cierre del canal subyacente, el envío devuelve un error de inmediato y la tarea de negocio puede finalizar.
- Todo el estado utiliza `Rc`, `Cell` y `RefCell`; no se introducen candados entre núcleos, operaciones atómicas ni futuros encajonados.

## Uso

El siguiente ejemplo corresponde a `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Distribuidor de demostración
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

// Extrae al usuario autenticado una vez por lote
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

// Demostración de error de negocio
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Función de negocio: `?` transmite el estado del extractor a `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Repite en eco un parámetro UTF-8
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

`Extract::from_ctx` devuelve el `Result` del crate y `Ctx::extract` devuelve `StatusErr`; las conversiones en ambos puntos permiten que las funciones de negocio, ya devuelvan `Result<T>` o `Result<T, BizErr>`, transmitan directamente el estado con `?`.

## Interfaz

- `RpcHandler`: `writes_head` y `call`; el código generado implementa la distribución de cada grupo de funciones.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementa `Handler` y se conecta directamente a `Router::put`, permitiendo seguir apilando capas de middleware.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` y `Ext`: contrato del extractor personalizado y tipo envoltorio para las funciones de negocio.
- `SetHeader`: añade encabezados de respuesta y sobrescribe el código de estado. `SetCookie`: añade una Cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, envía cuadros de `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: códigos de estado, portadores de error, estado del extractor y alias de resultado.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` y `decode_frame_li`: codificación y decodificación de cuadros de respuesta, donde `FrameRef` toma prestado el búfer de origen sin copia.
- `CallLi` y `RpcCfg`: lote y cantidad de la petición, longitud y límite del cuerpo de petición original.
