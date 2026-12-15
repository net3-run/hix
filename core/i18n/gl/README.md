# hio_api_core

Construído sobre o tempo de execución de núcleo único hio e o núcleo RPC por lotes en fluxo de [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), por riba de [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Unha única solicitude PUT transporta un lote de chamadas codificadas en icode. O servidor executa simultaneamente todas as subchamadas no núcleo que aceptou a conexión e escribe os resultados nun fluxo de resposta con estrutura explícita segundo a orde de finalización; as chamadas individuais tamén poden enviar datos de forma continua. Cando o lote inclúe chamadas que escriben cabeceiras de resposta, estas retéñense ata que remate a última chamada que as escribe e despois envíanse todas xuntas.

## Características principais

- O corpo da solicitude é `CallLi`; as listas paralelas proporcionan, respectivamente, o número de secuencia da chamada, o ID da función e os argumentos de entrada codificados en icode; durante a descodificación, cómprase que as súas lonxitudes coincidan, que os números de secuencia das chamadas sexan distintos de cero e únicos, e que se respecten o tamaño do lote e o límite de bytes; un corpo de solicitude que supere o límite rexeítase antes de que a descodificación columnar alocase memoria.
- O fluxo de resposta emprega unha estrutura explícita dentro do corpo fragmentado HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; os números de secuencia das chamadas comezan no 1, reservándose o 0 para erros de protocolo a nivel de lote; a análise non depende dos límites dos paquetes da capa de transporte; os enteiros de lonxitude variable empregan LEB128 compacto, e as codificacións non mínimas que excedan a anchura do enteiro ou empreguen bytes redundantes rexeítanse como erros de protocolo.
- A análise das estruturas emprésta directamente o búfer de resposta sen copiar as cargas útiles, o que permite aos chamantes ler as estruturas segundo a orde de chegada. En caso de fallo na descodificación, o cursor do chamante non avanza.
- Os códigos de estado abranguen éxito, entrada en fluxo, fin do fluxo, erro de negocio, código de verificación, non autenticado, non autorizado, límite de frecuencia alcanzado, función non atopada, entrada inválida, límite de lote excedido, erro interno e erro de middleware.
- O modelo de erros distingue entre o estado do marco e os erros de negocio fortemente tipados. Os erros de negocio poden converterse automaticamente con `?`; os códigos de estado poden devolverse tal cal ou incluír unha carga útil codificada. O estado devolto polos extractores tamén se pode converter en calquera tipo de erro de negocio.
- As subchamadas concurrentes dentro do mesmo lote comparten o contexto da solicitude. Os extractores personalizados almacéanse en caché por tipo: cando varias subchamadas extraen simultaneamente o mesmo tipo, `from_ctx` execútase só unha vez e as demais agardan para reutilizar o resultado. Os fallos tamén se comparten; se se cancela a tarefa de extracción, as que agardan reciben o erro en lugar de quedar pendentes indefinidamente.
- `Ctx::attr` expón os atributos da solicitude montados polo middleware, de modo que as implementacións externas de `Extract` poden lelos sen que o núcleo teña que coñecer ningún campo de negocio. As cookies de dispositivo, os códigos de verificación e as IPs de clientes de confianza son proporcionadas por [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) e [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw), respectivamente.
- A barreira de escritura de cabeceiras márcase en tempo de compilación mediante a sinatura: se o lote non contén chamadas que escriban cabeceiras, as cabeceiras de resposta envíanse inmediatamente. Se as contén, primeiro execútanse concurrentemente todas as subchamadas, retéñense os fotogramas de resultado das chamadas ordinarias e, cando remata a última chamada que escribe cabeceiras, estas fusionanse e libéranse dunha soa vez. A barreira resólvese co `Drop` do emisor da chamada, polo que as cabeceiras libéranse mesmo se unha chamada que as escribe entra en pánico ou se cancela.
- Unha chamada pecha tras o seu fotograma de terminación; os envíos duplicados posteriores ignoranse.
- A interface de transmisión do lado do servidor envía entradas continuamente mediante `StreamTx`; cando a desconexión dun cliente pecha o canle subxacente, a operación de envío retorna inmediatamente un erro, permitindo que a tarefa de negocio finalice.
- Todo o estado emprega `Rc`, `Cell` e `RefCell`; non se introducen bloqueos entre núcleos, operacións atómicas nin futures envoltos en caixa.

## Uso

O exemplo seguinte corresponde a `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Mostra o despachador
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

// Extrae o usuario conectado unha vez por lote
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

// Demostra erros de negocio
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

// Devolve un parámetro UTF-8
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

`Extract::from_ctx` devolve o `Result` da caixa; `Ctx::extract` devolve `StatusErr`. Ambas as conversións permiten que unha función de negocio use `?` para propagar erros directamente, tanto se devolve `Result<T>` como `Result<T, BizErr>`.

## Interfaces

- `RpcHandler`: `writes_head` e `call`; o código xerado implementa o despacho para cada grupo de funcións.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementa `Handler` e pode montarse directamente en `Router::put` con capas adicionais de middleware apiladas enriba.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` e `Ext`: o contrato para extractores personalizados e un tipo envolvente para funcións de negocio.
- `SetHeader`: engade cabeceiras de resposta e substitúe o código de estado. `SetCookie`: engade unha cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, que envía un fotograma `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: códigos de estado, contedores de erros, estado do extractor e alias de resultado.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, e `decode_frame_li`: codificación/decodificación de fotogramas de resposta, onde `FrameRef` toma prestado o búfer orixinal sen copiar.
- `CallLi` e `RpcCfg`: lote de solicitudes con límites no número de chamadas, lonxitude e tamaño do corpo bruto da solicitude.
