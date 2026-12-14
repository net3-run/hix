# hio_api_core

Basado no tempo de execución mononúcleo hio e no núcleo RPC de procesamento por lotes en fluxo de [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), construído sobre [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Cada solicitude PUT transporta un lote de chamadas codificadas con icode. O servidor executa concorrentemente todas as subchamadas no núcleo que aceptou a conexión e escribe os resultados no fluxo de resposta, dividido explicitamente en tramas, segundo a orde de finalización; unha única chamada tamén pode enviar datos de forma continua. Se o lote inclúe chamadas que escriben cabeceiras de resposta, estas non se envían ata que remate a última chamada que as escribe.

## Características principais

- O corpo da solicitude é `CallLi`; a lista paralela indica, por separado, o número de secuencia da chamada, o identificador da función e os parámetros de entrada codificados con icode. Durante a descodificación compróbase que as lonxitudes coincidan, que os números de secuencia sexan distintos de 0 e non se repitan, e que se respecten o número de lotes e o límite de bytes. Os corpos de solicitude que superen estes límites rexeítanse antes de asignar memoria mediante a descodificación columnar.
- O fluxo de resposta emprega dentro do corpo fragmentado de HTTP tramas explícitas `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`. Os números de secuencia comezan en 1, e o 0 está reservado para erros de protocolo a nivel de lote. A análise non depende dos límites de fragmentación da capa de transporte; os enteiros de lonxitude variable usan LEB128 compacto, e rexeítanse como erros de protocolo as codificacións que excedan o ancho do enteiro ou empreguen bytes redundantes que non sexan as máis compactas.
- A análise das tramas reutiliza directamente o búfer de resposta sen copiar a carga útil, e o chamador pode ler as tramas unha a unha segundo a orde de chegada. Se a descodificación falla, non se despraza o cursor do chamador.
- Os códigos de estado abranguen éxito, elemento en fluxo, fin do fluxo, erro de negocio, código de verificación, sesión non iniciada, falta de permisos, limitación de caudal, función inexistente, parámetros de entrada incorrectos, lote excedido, erro interno e erro de middleware.
- O modelo de erros distingue entre o estado do marco e os erros de negocio fortemente tipados. Os erros de negocio poden converterse automaticamente con `?`, e os códigos de estado poden devolverse tal cal ou acompañarse dunha carga útil codificada; o estado devolto polos extractores tamén se pode converter en calquera tipo de erro de negocio.
- As subchamadas concorrentes dun mesmo lote comparten o contexto da solicitude. Os extractores personalizados almacenan en caché por tipo; se varias subchamadas extraen simultaneamente o mesmo tipo, só se executa unha vez `from_ctx`, mentres as demais agardan e reutilizan o resultado. En caso de fallo tamén se reutiliza o resultado; se se cancela a tarefa de extracción, as que agardaban reciben o erro en lugar de quedar suspendidas indefinidamente.
- `Ctx::attr` expón os atributos da solicitude montados polos middleware, permitindo que as implementacións externas de `Extract` os lean sen que o núcleo coñeza ningún campo de negocio. As cookies do dispositivo, os códigos de verificación e as IP de clientes de confianza están respectivamente en [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) e [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- A barreira de escritura de cabeceiras márcase mediante sinaturas en tempo de compilación: se o lote non inclúe chamadas que escriban cabeceiras, estas envíanse de inmediato; se as inclúe, execútanse primeiro todas as subchamadas de forma concorrente e almacénanse temporalmente as tramas de resultado das chamadas normais. Cando remata a última chamada que escribe cabeceiras, combínanse e envíanse todas dunha vez. A barreira resólvese mediante o `Drop` do emisor da chamada, polo que as cabeceiras de resposta poden enviarse aínda se a chamada que as escribe entra en pánico ou se cancela.
- A chamada pecha despois da trama de terminación; as retransmisións posteriores ignóranse.
- A interface de fluxo do servidor envía elementos continuamente mediante `StreamTx`; cando a desconexión do cliente pecha o canle subxacente, a operación de envío devolve inmediatamente un erro, permitindo que as tarefas de negocio finalicen.
- Todos os estados empregan `Rc`, `Cell` e `RefCell`, sen introducir bloqueos entre núcleos, operacións atómicas nin futures empaquetados.

## Uso

O seguinte exemplo corresponde a `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demostración do distribuidor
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

// Extraer unha vez o usuario conectado por lote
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

// Demostración de erros de negocio
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Función de negocio: `?` propaga o estado do extractor a `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Ecoar un parámetro UTF-8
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

`Extract::from_ctx` devolve o `Result` do crate, mentres que `Ctx::extract` devolve `StatusErr`; estas dúas conversións permiten que as funcións de negocio, tanto se devolven `Result<T>` como `Result<T, BizErr>`, propaguen directamente os erros con `?`.

## Interfaces

- `RpcHandler`: `writes_head` e `call`; o código xerado implementa a distribución para cada conxunto de funcións.
- `RpcService`: `new`, `with_cfg` e `with_batch_limit`; implementa `Handler` e pode conectarse directamente a `Router::put`, permitindo engadir posteriormente máis capas de middleware.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` e `Ext`: contrato para extractores personalizados e tipo envolvente para funcións de negocio.
- `SetHeader`: engade cabeceiras de resposta e sobrescribe o código de estado. `SetCookie`: engade cookies.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, para enviar tramas `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: alias para códigos de estado, contenedores de erro, estado do extractor e resultados.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` e `decode_frame_li`: codificación e descodificación das tramas de resposta; `FrameRef` emprésta a carga útil sen copiala desde o búfer orixinal.
- `CallLi` e `RpcCfg`: lote de solicitudes e límites de cantidade, lonxitude e tamaño do corpo da solicitude orixinal.
