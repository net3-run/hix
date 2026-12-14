# hio_api_core

Núcleo de RPC em lote com processamento por streaming, baseado no runtime mononúcleo do hio e em [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), construído sobre o [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Uma única requisição PUT transporta um lote de chamadas codificadas em icode. O servidor executa todas as subchamadas em paralelo no núcleo que aceitou a conexão e escreve os resultados em uma stream de resposta com emolduramento explícito, na ordem de conclusão; uma única chamada também pode enviar dados continuamente. Quando o lote contém chamadas que escrevem cabeçalhos de resposta, os cabeçalhos são retidos até que a última chamada de escrita de cabeçalho termine e então são emitidos de uma só vez.

## Principais características

- O corpo da requisição é um `CallLi`; listas paralelas fornecem, respectivamente, o índice da chamada, o número da função e os parâmetros de entrada codificados em icode. Na decodificação, valida-se a consistência de comprimentos, que o índice da chamada seja diferente de 0 e não se repita, e os limites de quantidade do lote e de bytes; corpos de requisição excedentes são rejeitados antes da alocação de memória na decodificação em coluna.
- A stream de resposta, dentro do corpo chunked HTTP, usa emolduramento explícito `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; o índice da chamada começa em 1, e 0 é reservado para erros de protocolo a nível de lote; a análise não depende de fronteiras de segmentação da camada de transporte; inteiros de tamanho variável usam LEB128 compacto, e codificações não minimais com bytes redundantes ou excedendo a largura do inteiro são rejeitadas como erro de protocolo.
- A análise por molduras empresta diretamente o buffer de resposta, sem copiar a carga; o chamador pode ler moldura a moldura na ordem de chegada; em caso de falha na decodificação, o cursor do chamador não é movido.
- Códigos de status cobrem sucesso, item de streaming, fim do stream, erro de negócio, captcha, não autenticado, sem permissão, limitação de taxa, função inexistente, parâmetro de entrada inválido, lote excedido, erro interno e erro de middleware.
- O modelo de erro distingue estados do framework de erros de negócio fortemente tipados; erros de negócio podem ser convertidos automaticamente com `?`, códigos de status podem ser retornados nus ou com carga codificada, e os estados retornados por extratores também podem ser convertidos para qualquer tipo de erro de negócio.
- As subchamadas concorrentes do mesmo lote compartilham o contexto da requisição. Extratores personalizados são cacheados por tipo; quando múltiplas subchamadas extraem o mesmo tipo simultaneamente, `from_ctx` é executado apenas uma vez e as demais aguardam e reutilizam o resultado; falhas são igualmente reutilizadas, e quando a tarefa de extração é cancelada, os aguardantes recebem o erro em vez de permanecerem pendurados indefinidamente.
- `Ctx::attr` expõe os atributos de requisição montados pelo middleware; implementações externas de `Extract` leem os atributos com base nisso, e o núcleo não precisa conhecer nenhum campo de negócio. Cookie de dispositivo, captcha e IP de cliente confiável estão, respectivamente, em [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) e [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- A barreira de escrita de cabeçalho é marcada por assinatura em tempo de compilação: quando o lote não contém chamadas de escrita de cabeçalho, os cabeçalhos de resposta são emitidos imediatamente; quando contém, todas as subchamadas são executadas em paralelo primeiro, as molduras de resultado das chamadas comuns são temporizadas, e ao término da última chamada de escrita de cabeçalho, os cabeçalhos de resposta são mesclados e liberados de uma só vez. A barreira é liquidada pelo `Drop` do transmissor da chamada; mesmo que a chamada de escrita de cabeçalho entre em panic ou seja cancelada, os cabeçalhos de resposta ainda são liberados.
- A chamada é encerrada após a moldura de término; envios duplicados subsequentes são ignorados.
- A interface de streaming do servidor envia continuamente itens por meio de `StreamTx`; quando a desconexão do cliente faz o canal subjacente ser fechado, o envio retorna erro imediatamente e a tarefa de negócio pode ser encerrada.
- Todo o estado usa `Rc`, `Cell` e `RefCell`, sem introduzir locks entre núcleos, operações atômicas ou futures caixeados.

## Uso

O exemplo a seguir corresponde a `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstrador de despachador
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

// Extrai o usuário autenticado uma vez por lote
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

// Demonstração de erro de negócio
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Função de negócio: `?` propaga o estado do extrator para `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Ecoa um parâmetro UTF-8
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

`Extract::from_ctx` retorna o `Result` da crate; `Ctx::extract` retorna `StatusErr`; as duas conversões permitem que funções de negócio, independentemente de retornarem `Result<T>` ou `Result<T, BizErr>`, usem `?` diretamente para propagação.

## Interface

- `RpcHandler`: `writes_head` e `call`, implementados por código gerado para a distribuição de cada grupo de funções.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementa `Handler`, acopla diretamente em `Router::put`, e camadas de middleware podem ser adicionadas em seguida.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` e `Ext`: contrato de extrator personalizado e tipo de encapsulamento para funções de negócio.
- `SetHeader`: acrescenta cabeçalhos de resposta e sobrepõe o código de status. `SetCookie`: acrescenta cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, envia molduras de `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: código de status, portador de erro, estado do extrator e alias de resultado.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` e `decode_frame_li`: codificação e decodificação por molduras de resposta, em que `FrameRef` empresta o buffer de origem sem cópia.
- `CallLi` e `RpcCfg`: lote de requisição e limites de quantidade, comprimento e corpo bruto da requisição.
