# hio_api_core

Construido sobre el runtime de núcleo único de hio y el núcleo de RPC por lotes en streaming de [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), sobre [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Una única solicitud PUT transporta un lote de llamadas codificadas en icode. El servidor ejecuta de forma concurrente todas las subllamadas en el núcleo que aceptó la conexión y escribe los resultados en un flujo de respuesta con enmarcado explícito en orden de finalización; las llamadas individuales también pueden emitir datos de forma continua. Cuando el lote contiene llamadas que escriben cabeceras de respuesta, estas se retienen hasta que la última llamada que escribe cabeceras finaliza, y luego se envían juntas.

## Características clave

- El cuerpo de la solicitud es `CallLi`; las listas paralelas proporcionan respectivamente el número de secuencia de la llamada, el ID de función y los argumentos de entrada codificados en icode; durante la decodificación, se valida que sus longitudes coincidan, que los números de secuencia de llamada sean distintos de cero y únicos, y que se respeten el número de lotes y el límite de bytes; un cuerpo de solicitud que exceda el límite se rechaza antes de que la decodificación por columnas asigne memoria.
- El flujo de respuesta usa enmarcado explícito dentro del cuerpo segmentado de HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; los números de secuencia de llamada comienzan en 1, y el 0 está reservado para errores de protocolo a nivel de lote; el análisis no depende de los límites de paquetes de la capa de transporte; los enteros de longitud variable usan LEB128 compacto, y las codificaciones no mínimas que exceden el ancho del entero o que emplean bytes redundantes se rechazan como errores de protocolo.
- El análisis de marcos usa el búfer de respuesta directamente por referencia sin copiar los datos de carga, permitiendo a los llamadores leer los marcos en orden de llegada. Ante un fallo de decodificación, el cursor del llamador no se avanza.
- Los códigos de estado cubren éxito, entrada de streaming, fin de flujo, error de negocio, código de verificación, sin autenticar, no autorizado, limitado por tasa, función no encontrada, entrada no válida, límite de lote excedido, error interno y error de middleware.
- El modelo de errores distingue el estado del framework de los errores de negocio con tipado fuerte. Los errores de negocio pueden convertirse automáticamente mediante `?`; los códigos de estado pueden devolverse en bruto o携带 un payload codificado. Los estados devueltos por los extractores también pueden convertirse en cualquier tipo de error de negocio.
- Las subllamadas concurrentes dentro del mismo lote comparten el contexto de solicitud. Los extractores personalizados se almacenan en caché por tipo: cuando varias subllamadas extraen el mismo tipo simultáneamente, `from_ctx` se ejecuta solo una vez y las demás esperan para reutilizar el resultado. Los fallos también se comparten; si la tarea de extracción se cancela, los esperantes reciben el error en lugar de quedar bloqueados indefinidamente.
- `Ctx::attr` expone los atributos de solicitud montados por middleware, permitiendo que implementaciones externas de `Extract` los lean sin que el kernel necesite conocer ningún campo de negocio. Las cookies de dispositivo, los códigos de verificación y las IPs de clientes confiables son proporcionados por [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) y [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) respectivamente.
- La barrera de escritura de encabezados se marca en tiempo de compilación mediante su firma: si el lote no contiene llamadas que escriban encabezados, los encabezados de respuesta se envían inmediatamente. Si los contiene, todas las subllamadas se ejecutan primero concurrentemente, los marcos de resultado de las llamadas ordinarias se retienen, y cuando la última llamada que escribe encabezados finaliza, los encabezados se fusionan y se liberan de una sola vez. La barrera se resuelve mediante el `Drop` del emisor de la llamada, por lo que los encabezados se liberan incluso si una llamada que escribe encabezados entra en pánico o se cancela.
- Una llamada se cierra después de su marco de terminación; los envíos duplicados posteriores se ignoran.
- La interfaz de streaming del lado del servidor envía entradas continuamente a través de `StreamTx`; cuando una desconexión del cliente cierra el canal subyacente, el envío devuelve un error inmediatamente, permitiendo que la tarea de negocio finalice.
- Todo el estado utiliza `Rc`, `Cell` y `RefCell`; no se introducen bloqueos entre núcleos, operaciones atómicas ni futures envueltos.

## Uso

El siguiente ejemplo corresponde a `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Muestra el despachador
struct Api;

impl RpcHandler para Api {
  fn escribe_encabezado(&self, func_id: u32) -> bool {
    func_id == 2
  }

  async fn llamar(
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
        let _ = tx.ok(&"iniciado sesión").await;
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

// Extrae al usuario conectado una vez por lote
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

// Muestra errores de negocio
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Función de negocio: `?` propaga el estado del extractor a `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Devuelve un parámetro UTF-8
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

`Extract::from_ctx` devuelve el `Result` del crate; `Ctx::extract` devuelve `StatusErr`. Ambas conversiones permiten que una función de negocio use `?` para propagar errores directamente, ya sea que devuelva `Result<T>` o `Result<T, BizErr>`.

## Interfaces

- `RpcHandler`: `writes_head` y `call`; el código generado implementa el despacho para cada grupo de funciones.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementa `Handler` y puede montarse directamente en `Router::put` con capas adicionales de middleware apiladas encima.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` y `Ext`: el contrato para extractores personalizados y un tipo envoltorio para funciones de negocio.
- `SetHeader`: añade encabezados de respuesta y sobrescribe el código de estado. `SetCookie`: añade una cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, que envía un marco `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: códigos de estado, contenedores de error, estado del extractor y alias de resultado.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, y `decode_frame_li`: codificación/decodificación de marcos de respuesta, donde `FrameRef` toma prestado el búfer de origen sin copiar.
- `CallLi` y `RpcCfg`: lote de solicitudes con límites en el número de llamadas, longitud y tamaño del cuerpo de la solicitud en bruto.
