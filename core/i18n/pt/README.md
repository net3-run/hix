# hio_api_core

Construído sobre o runtime de núcleo único hio e o kernel RPC de lote em streaming do [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), sobre o [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Um único pedido PUT transporta um lote de chamadas codificadas em icode. O servidor executa simultaneamente todas as subchamadas no núcleo que aceitou a conexão e grava os resultados em um stream de resposta com emolduramento explícito, na ordem de conclusão; chamadas individuais também podem fazer push contínuo de dados. Quando o lote contém chamadas que escrevem cabeçalhos de resposta, os cabeçalhos são retidos até que a última chamada que escreve cabeçalhos termine e, em seguida, são enviados juntos.

## Funcionalidades Principais

- O corpo da solicitação é `CallLi`; as listas paralelas fornecem respectivamente o número de sequência da chamada, o ID da função e os argumentos de entrada codificados em icode; durante a decodificação, valide que seus comprimentos correspondam, que os números de sequência das chamadas sejam diferentes de zero e únicos, e que o limite de contagem de lote e o limite de bytes sejam respeitados; um corpo de solicitação que exceda o limite é rejeitado antes que a decodificação em colunas aloque memória.
- O stream de resposta usa emolduramento explícito dentro do corpo chunked do HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; os números de sequência de chamada começam em 1, sendo 0 reservado para erros de protocolo em nível de lote; a análise não depende das fronteiras de pacotes da camada de transporte; inteiros de comprimento variável usam LEB128 compacto, e codificações não mínimas que excedam a largura do inteiro ou utilizem bytes redundantes são rejeitadas como erros de protocolo.
- A análise de frames empresta o buffer de resposta diretamente, sem copiar os payloads, permitindo que os chamadores leiam os frames na ordem de chegada. Em caso de falha na decodificação, o cursor do chamador não é avançado.
- Os códigos de status abrangem sucesso, entrada em streaming, fim de stream, erro de negócio, código de verificação, não autenticado, não autorizado, limitado por taxa, função não encontrada, entrada inválida, limite de lote excedido, erro interno e erro de middleware.
- O modelo de erro distingue o status do framework de erros de negócio fortemente tipados. Erros de negócio podem ser convertidos automaticamente com `?`; códigos de status podem ser retornados nus ou portar um payload codificado. O status retornado por extratores também pode ser convertido em qualquer tipo de erro de negócio.
- Subchamadas concorrentes dentro do mesmo lote compartilham o contexto da requisição. Extratores personalizados são armazenados em cache por tipo: quando múltiplas subchamadas extraem o mesmo tipo simultaneamente, `from_ctx` é executado apenas uma vez e as demais aguardam para reutilizar o resultado. Falhas também são compartilhadas; se a tarefa de extração for cancelada, as chamadas em espera recebem o erro em vez de ficarem pendentes indefinidamente.
- `Ctx::attr` expõe atributos da requisição montados por middlewares, permitindo que implementações externas de `Extract` os leiam sem que o kernel precise conhecer quaisquer campos de negócio. Cookies de dispositivo, códigos de verificação e IPs de clientes confiáveis são fornecidos por [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) e [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw), respectivamente.
- A barreira de escrita de cabeçalhos é marcada em tempo de compilação pela assinatura: se o lote não contiver chamadas que escrevam cabeçalhos, os cabeçalhos da resposta são enviados imediatamente. Caso contrário, todas as subchamadas são primeiro executadas concorrentemente, os frames de resultado de chamadas comuns são retidos e, quando a última chamada que escreve cabeçalhos termina, os cabeçalhos são mesclados e liberados de uma só vez. A barreira é resolvida pelo `Drop` do remetente da chamada, de modo que os cabeçalhos ainda são liberados mesmo que uma chamada que escreve cabeçalhos entre em pânico ou seja cancelada.
- Uma chamada é encerrada após seu frame de término; envios duplicados subsequentes são ignorados.
- A interface de streaming do lado do servidor envia entradas continuamente por meio de `StreamTx`; quando a desconexão de um cliente fecha o canal subjacente, o envio retorna um erro imediatamente, permitindo que a tarefa de negócio seja encerrada.
- Todo o estado utiliza `Rc`, `Cell` e `RefCell`; não são introduzidos bloqueios entre núcleos, operações atômicas ou futures encapsulados.

## Uso

O exemplo abaixo corresponde a `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstra o despachante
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

// Demonstra erros de negócio
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Função de negócio: `?` propaga o status do extrator para `Result<_, BizErr>`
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

`Extract::from_ctx` retorna o `Result` do crate; `Ctx::extract` retorna `StatusErr`. Ambas as conversões permitem que uma função de negócio use `?` para propagar erros diretamente, quer retorne `Result<T>` ou `Result<T, BizErr>`.

## Interfaces

- `RpcHandler`: `writes_head` e `call`; o código gerado implementa o despacho para cada grupo de funções.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementa `Handler` e pode ser montado diretamente em `Router::put` com camadas adicionais de middleware empilhadas.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` e `Ext`: o contrato para extratores personalizados e um tipo wrapper para funções de negócio.
- `SetHeader`: anexa cabeçalhos de resposta e substitui o código de status. `SetCookie`: anexa um cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, que envia um quadro `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: códigos de status, contêineres de erro, status do extrator e aliases de resultado.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` e `decode_frame_li`: codificação/decodificação de quadros de resposta, onde `FrameRef` empresta o buffer de origem sem cópia.
- `CallLi` e `RpcCfg`: lote de requisições com limites no número de chamadas, comprimento e tamanho do corpo bruto da requisição.
