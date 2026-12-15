# hio_api

Um framework unificado de HTTP (HTTP/1.1, HTTP/2, HTTP/3), com cache dinâmico de certificados e processamento em lote com streaming, construído sobre o runtime assíncrono local a threads do hio e o codec binário colunar [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Todas as requisições RPC utilizam uniformemente o método PUT; entradas, saídas e erros de negócio são codificados com icode. Uma única requisição suporta invocações concorrentes multiplexadas e envio de streaming pelo servidor, além de gerar automaticamente um enum incremental e um módulo de chamada no navegador por meio de escaneamento baseado puramente em convenções e sem macros.

## Objetivos de Design

- Servidor unificado multiprotocolo: o HTTP/1.1 é fornecido por padrão, enquanto TLS, HTTP/2 (com QUIC totalmente desenvolvido internamente) e HTTP/3 são ativados sob demanda por meio de features, expondo uma abstração consistente de roteamento e respostas em streaming.
- Arquitetura sem bloqueios e local a threads: herda o modelo de event-loop exclusivo por núcleo do hio; os caminhos críticos não introduzem bloqueios entre núcleos, operações atômicas ou boxing com despacho dinâmico, e a cadeia de middleware é monomorfizada em tempo de compilação.
- Processamento em lote agrupado e streaming multiplexado: suporta a montagem de middleware independentes em rotas. Chamadas concorrentes para a mesma rota são agrupadas em um único PUT; o servidor as executa simultaneamente e devolve os resultados na ordem de conclusão por meio de streaming explícito delimitado por frames, além de suportar envios contínuos pelo servidor para uma única chamada.
- Mecanismo de barreira de cabeçalho de escrita: o gerador de código escaneia as assinaturas de interface em tempo de compilação em busca de SetCookie ou SetHeader e gera RpcHandler::writes_head. O servidor adia o envio dos cabeçalhos de resposta até que todas as chamadas de cabeçalho de escrita sejam concluídas, em seguida mescla os cabeçalhos e retoma a saída em streaming.
- Cache dinâmico de certificados sem bloqueios em núcleo único: carrega sob demanda por SNI e agrega requisições concorrentes; suporta compartilhamento de curingas e callbacks de expiração. A mesma instância do cache emite configurações de servidor TCP e QUIC separadamente, com base no ALPN.
- Geração de código baseada puramente em convenções e sem macros: utiliza a análise de sintaxe do Rust para escanear o diretório de convenções e as funções async públicas, mantendo incrementalmente uma enumeração de funções com IDs nunca reutilizados e um despachante; gera sob demanda módulos JS passíveis de tree-shaking e declarações completas de tipos alinhadas com o [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Processamento em lote automático e contínuo e nova tentativa de CAPTCHA: O tempo de execução do navegador agrupa automaticamente microtarefas por rota; as chamadas de streaming no lado do servidor são enviadas de forma independente e suportam cancelamento. Quando um código de status de CAPTCHA é acionado, os pop-ups não são mesclados — cada chamada é reexecutada individualmente, com as credenciais retornadas por meio dos cabeçalhos da requisição.
- Reinício sem interrupções e desligamento gracioso: integra um sinal ShutdownFlag para drenagem e fornece um fluxo de reinício a quente sem perda de pacotes no Linux, em coordenação com o systemd, abrangendo a migração TCP e o roteamento QUIC em nível de kernel com base na codificação DCID.

## Estrutura dos módulos

Este espaço de trabalho contém apenas a suíte RPC de nível superior:

- core (hio_api_core): O núcleo de processamento em lote e streaming baseado em icode, que define a estrutura explícita de respostas, códigos de status State, contexto de requisição Ctx e acesso a propriedades, cache de extratores por lote, a barreira de escrita RpcHandler::writes_head e StreamTx.
- cookie (hio_api_cookie): Middleware de Cookie de dispositivo e extrator de DeviceId; um único Cookie i carrega um identificador de comprimento fixo e a data de emissão.
- captcha (hio_api_captcha): Extrator de credenciais para nova tentativa de Captcha, decodificando o base64url sem preenchimento no cabeçalho c.
- gen (hio_api_gen / hio-api-gen): uma ferramenta de linha de comando para análise de sintaxe Rust e geração de código que interpreta argumentos por meio de clap_args e produz um enum Func incrementalmente estável, um despachante do lado do servidor, módulos de codec para o frontend e declarações de tipo.
- js: o tempo de execução do lado do navegador _.js, que fornece uma fila de lotes autoagregada baseada em microtarefas, análise de quadros de streaming, nova tentativa independente de CAPTCHA e ganchos de código de status.

## Ergonomia do backend

### Definição de interface baseada puramente em convenções e sem macros

Seguindo as convenções de diretório de [hpc](https://github.com/i18n-site/hpc), os submódulos públicos sob a raiz são varridos e correspondem a grupos de rotas; funções async públicas dentro de um submódulo são expostas diretamente como interfaces, sem exigir anotações de macros procedurais nas funções de negócio.

Por exemplo, o mapeamento de diretórios é o seguinte:

- O pub mod pub_api em api/mod.rs é exposto como o módulo de roteamento gen::pub_api
- pub async fn signin em api/auth.rs é exposto como uma interface dentro desse grupo.

Os parâmetros são classificados automaticamente por tipo durante a análise sintática:

- Primitivas e manipuladores do framework, incluindo &Ctx, SetCookie, SetHeader e StreamTx, não são incluídos na lista de parâmetros do frontend.
- Os extratores são declarados uniformemente via Ext, por exemplo, Ext(user): Ext<AuthUser>; os tipos de negócio usam caminhos completos, por exemplo, Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, sendo extraídos automaticamente pelo contexto do lado do servidor.
- Todos os parâmetros restantes são mapeados para os argumentos da chamada no front-end na ordem de declaração, com todo o payload transmitido como icode.

Exemplo de função de negócio:

```rust
use hio_api_core::{Ext, Result, SetCookie, State, StreamTx};
use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct User {
  pub id: u64,
  pub name: String,
}

#[derive(Encode, Decode)]
pub enum SigninErr {
  BadPassword,
  Locked,
}

// Chamada unária: omita o segundo parâmetro genérico quando nenhum tipo de erro personalizado for necessário.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Extratores personalizados e erros de negócio fortemente tipados.
pub async fn profile(
  user: Ext<AuthUser>,
  ip: Ext<hio_srv_mw::Ip>,
) -> Result<User, SigninErr> {
  let _ = ip;
  Ok(User {
    id: user.id,
    name: user.name,
  })
}

// Interface de write-head: marcada como true nos writes_head gerados quando a assinatura inclui SetCookie ou SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Retorna um código de status de CAPTCHA com um payload de desafio opcional.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Erros de negócio são convertidos automaticamente em frames de erro fortemente tipados via ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Push de streaming no lado do servidor: emite continuamente entradas via StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Quando o cliente se desconecta, send retorna um erro; saia imediatamente e libere a tarefa upstream.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extratores e Cache Interno de Lote

Chamadas concorrentes no mesmo lote compartilham o contexto da requisição Ctx. Uma vez que um extrator personalizado implementa Extract, ele é armazenado em cache por TypeId no contexto local da thread dentro desse lote, evitando que múltiplas subchamadas concorrentes consultem redundantemente o estado de login ou o banco de dados.

```rust
use hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // Aborta a subchamada atual diretamente com um código de status do framework.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Barreira de escrita de cabeçalho e execução concorrente

Os cabeçalhos de resposta HTTP devem ser enviados antes do primeiro bloco do corpo; caso contrário, o servidor não poderá mais emitir Set-Cookie.

O gerador de código produz RpcHandler::writes_head(&self, func_id: u32) -> bool com base nas assinaturas das funções de negócio; o servidor alterna o modo de saída conforme o lote contenha ou não chamadas de escrita de cabeçalho:

- Em um lote normal sem interfaces de escrita de cabeçalho, o middleware mais externo envia os cabeçalhos de resposta HTTP imediatamente após escrevê-los; as subinvocações são executadas simultaneamente e gravam os quadros de volta na ordem em que são concluídas.
- Quando o lote contém interfaces de escrita de cabeçalho, todas as subinvocações ainda são iniciadas simultaneamente, mas o envio dos cabeçalhos de resposta HTTP é adiado até que todas as chamadas de escrita de cabeçalho sejam concluídas; os quadros das chamadas normais concluídas antes são mantidos em um buffer de memória. Quando a última chamada de escrita de cabeçalho termina ou é encerrada antecipadamente, os cabeçalhos de resposta são combinados e enviados imediatamente, o buffer é esvaziado e a saída direta em streaming é retomada.

### Roteamento, middleware e inicialização

O roteamento usa composição genérica em cadeia, permitindo a coexistência de rotas HTTP simples e rotas agrupadas de processamento em lote; todas as rotas e middlewares são monomorfizados em tempo de compilação, sem sobrecarga de despacho dinâmico. As camadas são aplicadas de dentro para fora, na ordem de registro; as camadas registradas por último ficam mais externas e recebem as requisições primeiro.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Grupo público: monta o middleware de Cookie do identificador do dispositivo
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Grupo de autenticação: opcionalmente, anexa middlewares independentes antes de mesclar à rota principal
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Rota HTTP comum.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Middleware externo compartilhado.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Os cookies de dispositivo de origem cruzada exigem que as credenciais sejam explicitamente ativadas
        .with_credential(true)
        // O cabeçalho de reenvio do captcha requer permissão explícita
        .allow_header(CAPTCHA_HEADER),
    )
    .layer(BodyLimit::new(1024 * 1024))
    .layer(TraceLog::new());

  Server::bind("0.0.0.0:443")?
    .with_tls(tls_cfg)
    .with_ctrl_c()
    .serve(app)
    .await
}
```

O servidor subjacente hio_srv::Server fornece pontos de entrada explícitos ao driver, Server::on(core, addr) e Server::with_listener(listener); quando o recurso h3 está ativado, with_alt_svc e serve_h3(app, h3_cfg) permitem servir HTTP/1.1, HTTP/2 e HTTP/3 simultaneamente na mesma porta, compartilhando o mesmo roteamento, middleware e sinalizador de desligamento.

### Middleware e Utilitários de Requisição

Destilados de [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) e [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) em middleware e extratores locais de thread. Os Cookies de Dispositivo são fornecidos por `hio_api_cookie`, o middleware HTTP de propósito geral por `hio_srv_mw` e as credenciais de captcha por `hio_api_captcha`:

- CookieI: utiliza um único cookie i cujo valor é um identificador de dispositivo de dezesseis bytes mais uma data de emissão fixa de quatro caracteres; quando ausente ou malformado, bytes aleatórios são gerados e enviados codificados em base64url, com os atributos HttpOnly, Secure, Path=/, Partitioned e um prazo máximo de quatrocentos dias.
- Renovação automática: quando a data de emissão excede o intervalo de renovação padrão de ~12 dias ou está no futuro, o mesmo i é reemitido com uma data de emissão atualizada; nenhum cabeçalho de resposta é escrito para requisições dentro desse intervalo. Proxies de borda usam os primeiros 22 caracteres como uma chave de roteamento estável.
- Política de domínio: o padrão é CookieDomain::AUTO_TLD, que extrai o rótulo de sufixo público final do Host da requisição (ajustável via with_tld_level); CookieDomain::fixed para um domínio fixo especificado e CookieDomain::HOST_ONLY para limitar ao Host atual também são suportados.
- RealIp: os cabeçalhos de proxy não são confiáveis por padrão; após chamar .trusted(), o endereço real do cliente é resolvido na ordem de prioridade CF-Connecting-IP, X-Real-IP, X-Forwarded-For, caindo para o endereço de conexão do peer quando nenhum cabeçalho corresponde ou a confiança não está ativada.
- CaptchaToken: lê a credencial de captcha codificada em base64url do cabeçalho de reenvio c e a injeta no contexto para verificação da API.
- O CORS suporta CorsOrigin::Any, CorsOrigin::Echo e CorsOrigin::Fixed; intercepta automaticamente as requisições de pré-voo OPTIONS e retorna 204; por padrão, apenas content-type é permitido, e o cabeçalho de captcha é adicionado por meio de allow_header(hio_api_captcha::CAPTCHA_HEADER).
- O BodyLimit valida o limite de comprimento em bytes do corpo da requisição na etapa de middleware e retorna 413 Payload Too Large quando excedido.
- O TraceLog, quando o alvo de log Info correspondente está ativado, registra o método, o caminho, o código de status, o endereço do peer e a duração em microssegundos de cada requisição.

## Protocolo Wire e Códigos de Status

### Estrutura de Requisições e Respostas

O método da requisição é fixo como PUT; o corpo é um único CallLi codificado em icode:

- id_li: uma lista de números de sequência de chamadas; os números de sequência são únicos dentro do mesmo lote.
- func_li: Lista de ordinais de enumeração de funções
- arg_li: Lista de cargas úteis em bytes codificadas em icode para os argumentos correspondentes

A resposta retorna HTTP 200, utilizando estrutura explícita baseada em comprimento dentro de HTTP/1.1 Transfer-Encoding: chunked ou do fluxo DATA de HTTP/2 e HTTP/3; o parse é independente das fronteiras de segmentação da camada de transporte:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Dentro do mesmo lote, os diferentes call_ids são gravados de volta na ordem real de conclusão; um endpoint de streaming no lado do servidor emite múltiplos frames StreamItem consecutivos para o mesmo call_id, seguidos por um frame StreamEnd ou de erro. Quando call_id é 0, indica um erro de estrutura em nível de lote, como falha na decodificação, overflow de contagem ou excedente do limite de tamanho.

### Definições de Códigos de Status

A representação subjacente utiliza u8 para o status de cada chamada; o framework reserva as seguintes semânticas:

- Ok: Chamada unária bem-sucedida; a carga útil contém os bytes icode do valor de retorno
- StreamItem: Item único de dados em streaming; a carga útil contém os bytes icode do tipo do item
- StreamEnd: Streaming concluído normalmente; a carga útil está vazia
- Err: Erro de camada de negócio retornado; a carga útil contém os bytes icode do tipo de erro do endpoint
- Captcha: Necessária verificação humana; a carga útil contém dados opcionais do desafio de captcha
- NeedSignin: Não conectado ou sessão expirada
- NoPermission: Permissões insuficientes
- RateLimit: Limite de taxa acionado
- MissFunc: Ordinal da função não encontrado ou desativado
- ArgsInvalid: falha na decodificação do corpo da requisição, dos argumentos de entrada ou do cabeçalho de requisição de captcha.
- BatchLimit: Contagem de chamadas ou tamanho da carga útil por lote excedeu o limite
- Internal: Erro interno inesperado do servidor
- MiddlewareErr: Middleware rejeitou ou falhou na execução

### Mecanismo de Retentativa do Captcha

Quando várias subchamadas simultâneas acionam o Captcha ao mesmo tempo, o frontend não mescla os prompts de captcha; em vez disso, invoca independentemente a função assíncrona de captcha registrada pelo usuário para cada call_id e, em seguida, reenvia uma única requisição PUT transportando a credencial em base64url no cabeçalho HTTP `c` diretamente para o servidor.

## Geração de Código e Evolução Incremental

### Escaneamento e Argumentos de CLI

A ferramenta CLI analisa os argumentos por meio de clap_args e escaneia módulos e funções públicos em um diretório de origem especificado:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Argumento posicional: caminho para o diretório de origem da API Rust (contendo mod.rs ou lib.rs).
- --rs: Diretório de saída para os enums, bindings de rota e o dispatcher gerados em Rust
- --js: Diretório de saída para os codecs de frontend, funções de endpoint e declarações de tipo gerados
- --runtime: Caminho de importação para o runtime de frontend no código gerado; o padrão é ./_.js
- --icode-pkg: nome do pacote de importação para o runtime base do icode no código gerado; o padrão é @i18n.site/icode.
- --bigint-type: mapeia um alias de tipo especificado para o codec BigInt (u64n ou i64n); suporta valores separados por vírgula ou flags repetidas.

### Geração de Enums Incrementalmente Estáveis e Estruturas de Argumentos

Cada escaneamento primeiro lê os arquivos gerados existentes e alinha a numeração pelo nome completo da função; novas funções recebem o próximo número sequencial, funções excluídas mantêm seu número como um marcador de comentário que nunca é reutilizado, e uma função restaurada com o mesmo nome continua a usar seu número original, garantindo a compatibilidade do protocolo entre versões durante lançamentos graduais e reinicializações a quente:

```rust
// NÃO EDITE, GERADO POR hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Para argumentos de funções de negócio (excluindo parâmetros de framework), as seguintes regras são aplicadas automaticamente:

- Zero argumentos de negócio: envie diretamente um payload vazio; nenhuma estrutura é gerada.
- Um único argumento de negócio que já seja uma estrutura personalizada: reutilize essa estrutura diretamente.
- Parâmetros de entrada escalares, de contêiner ou de enum únicos, bem como funções com múltiplos parâmetros, sintetizam automaticamente uma estrutura de entrada oculta no arquivo gerado para transportar anotações de metadados do icode no final, facilitando a adição posterior de parâmetros opcionais na extremidade sem quebrar a compatibilidade com clientes antigos.
- Se uma função de negócio aceitar argumentos como &str ou &[u8], a struct de argumentos gerada carrega automaticamente parâmetros de lifetime e realiza empréstimos do buffer de requisição com decodificação sem cópia; parâmetros Option consecutivos no final são automaticamente anotados com marcadores de valor padrão icode.

### Rastreamento e Validação de Alcançabilidade de Tipos

O scanner parte dos tipos de interface raiz expostos por cada rota e rastreia para baixo através de argumentos, valores de retorno, itens StreamTx e erros de negócio para rastrear structs personalizadas, enums e aliases de tipo referenciados entre módulos e o workspace:

- Apenas os tipos efetivamente alcançáveis a partir da interface são gerados; estruturas de dados internas privadas não são expostas ao frontend.
- Structs genéricas são monomorfizadas por argumentos de tipo da interface; aliases de tipo são resolvidos transparentemente.
- Atributos de nível de campo para ignorar e para definir valores padrão constantes são sincronizados; se um valor padrão contiver uma expressão complexa que não possa ser avaliada no lado estático, um erro em tempo de varredura é reportado.
- Para tipos inteiros que exigem precisão total de sessenta e quatro bits, a opção --bigint-type mapeia um alias especificado para o codec BigInt, evitando perda de precisão causada por floats de dupla precisão do navegador.
- Se um tipo personalizado alcançável não possuir o derive icode Encode ou Decode, a fase de varredura reporta um erro com o caminho exato do arquivo.

### Estrutura de Artefatos JS e Repasse de Comentários

Seguindo o estilo de compilação estática do [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), a geração de código frontend é implementada em Rust puro, sem dependência de um runtime hospedeiro Node ou Bun:

- Structs e tuplas mantêm sua representação compacta de array posicional; em tempo de compilação, combinadores nativos reutilizados são extraídos para os arquivos compartilhados _e.js e _d.js; tipos com a mesma assinatura de wire são automaticamente reexportados para reutilização, permitindo que o empacotador realize tree-shaking sob demanda.
- Um objeto constante de índices de campo é gerado em sincronia com cada struct, suportando tanto a desestruturação de array quanto o acesso a campos por nome via constantes de índice, sem sobrecarga de envoltório de objeto.
- Enums sem payload geram objetos constantes de inteiros nomeados; enums com payload geram uniões de tuplas discriminadas; enums e structs de erro de negócio são automaticamente vinculados ao decodificador de erro da chamada correspondente.
- Cada arquivo de interface importa as primitivas básicas de invocação de ./_.js, vinculando automaticamente o ID da função, o codificador de entrada, o decodificador de saída e o decodificador de erro.
- Também gera síncronamente arquivos de declaração .d.ts completos, usando tuplas nomeadas do TypeScript para preservar todos os nomes de campos, tipos constantes de índice de campo e definições de variantes de enum.
- Extrai comentários de documentação do código-fonte Rust e os repassa automaticamente para funções, parâmetros, structs, campos e variantes de enum nos arquivos .js e .d.ts gerados.

## Ergonomia do frontend

### Configuração de tempo de execução

O runtime do frontend ./_.js exporta State, StatusError e os seguintes hooks de configuração de ambiente:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Define o endereço base da API ou o prefixo de rota
setBase('/api')

// Opcional: ajusta o limite de lote (padrão: até 64 itens e 256 KiB por lote).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Registra a lógica assíncrona do pop-up de CAPTCHA; cada acionamento a invoca separadamente, sem mesclagem
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Registra um hook global para códigos de status; o valor retornado pode ser usado para cancelar a inscrição.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Chamadas de negócio e agrupamento automático

As funções de frontend geradas comportam-se de forma idêntica a funções assíncronas comuns; o runtime mantém uma fila de pendências por rota e suporta a passagem de sinal e cabeçalhos por meio de um parâmetro opcional ao final:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Chamadas para a mesma rota dentro do mesmo loop de eventos são mescladas automaticamente em um único PUT por meio de microtarefas
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Os campos podem ser acessados por desestruturação ou por constantes de índice da struct, sem objetos wrapper adicionais
const [uid, name] = user
console.log(uid, name, user[User.name])

// Erros de negócio fortemente tipados são automaticamente decodificados e então lançados
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Senha incorreta')
  }
}

// O streaming do lado do servidor retorna um AsyncIterable e suporta cancelamento ativo por meio de AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Regras de agrupamento e envio direto:

- Chamadas unárias na mesma rota são enfileiradas, e uma microtarefa é agendada no primeiro item para esvaziar a fila em lote; quando a quantidade de itens na fila ou a contagem de bytes codificados atinge o limite, o lote é enviado imediatamente.
- Chamadas de reativação que carregam o cabeçalho de captcha c, payloads que excedem o limite de bytes por lote único e chamadas de streaming do lado do servidor contornam automaticamente a fila de lotes e emitem solicitações PUT independentes, evitando que o cancelamento na interface de uma solicitação de streaming interrompa inadvertidamente chamadas curtas no mesmo lote.

## Cache Dinâmico de Certificados

Para cenários TLS e QUIC com múltiplos domínios, fornece um contrato de carregamento de certificados e um cache sem bloqueio em núcleo único:

- Adaptação de armazenamento desacoplada: hio_cert_trait::CertLoader não exige o limite Send, permitindo que a camada subjacente mantenha diretamente um pool de conexões thread-local; load aceita um SNI opcional (retorna CertScope::Default quando o SNI está ausente) e suporta escopos Exact e Wildcard.
- Coalescência e remoção concorrentes: hio_cert::CertStore é compartilhado por meio de um Rc por núcleo; carregamentos concorrentes em frio para o mesmo domínio são coalescidos em uma única busca upstream com controle de tempo limite; suporta políticas de remoção S3-FIFO e LRU, cache negativo para resultados vazios e erros, além de limpeza periódica em segundo plano.
- Remoção segura contra expiração: quando um certificado expirado é detectado, um ExpiredCert contendo a impressão digital SHA-256 do certificado folha é passado para CertLoader::remove, evitando a exclusão acidental de um certificado recém-emitido durante uma renovação concorrente.
- Reutilização entre protocolos: o mesmo CertStore gera e armazena em cache configurações de servidor TCP e QUIC por meio de resolve_tcp e resolve_quic, de acordo com as listas ALPN configuradas, e implementa a interface SniResolve para integração direta com o handshake TLS.

## Desligamento gracioso e reinicializações sem interrupção

### Sinais de desligamento e drenagem de conexões

O servidor monitora sinais de interrupção e término por meio de hio_signal::ShutdownFlag (Server::with_shutdown_flag ou a fachada Server::with_ctrl_c):

- Ao receber o sinal, interrompe imediatamente o aceite de novas conexões, desperta e fecha conexões ociosas de longa duração; simultaneamente, envia quadros GOAWAY para conexões HTTP/2 e HTTP/3 ativas, notificando os clientes a migrarem.
- Aguarde que as solicitações em andamento e os streams ativos sejam concluídos naturalmente dentro da janela de drain_timeout; em seguida, recupere graciosamente as conexões restantes e encerre o processo ao atingir o tempo limite.

### Reinicialização a Quente no Linux e Integração com systemd

Visando uma arquitetura de loop de eventos independente por núcleo no Linux, hio_restart e hio_quic_dcid trabalham juntos para alcançar uma reinicialização a quente sem perda de pacotes:

- Divisão de tráfego em nível de kernel e migração TCP: cada núcleo de trabalho escuta na porta via SO_REUSEPORT; no Linux, o KernelRouter cria um mapa compartilhado e anexa um BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Uma vez que a nova instância esteja pronta, a geração active_gen é alternada para rotear novas conexões ao novo processo, enquanto net.ipv4.tcp_migrate_req migra as conexões de handshake ainda não recuperadas por accept.
- Roteamento QUIC baseado em DCID: o servidor QUIC codifica a versão mágica, o número da geração e o ID do núcleo de trabalho no identificador de conexão de destino DcidRoute. Durante a janela de atualização, o programa eBPF roteia pacotes de handshake de cabeçalho longo para a nova geração e pacotes de dados de cabeçalho curto que carregam a geração antiga de volta ao núcleo correspondente do processo antigo, que coopera emitindo HTTP/3 GOAWAY para orientar a migração dos clientes.
- Fluxo de coordenação do systemd: a unidade de serviço utiliza o modo Type=notify; o SdNotify reporta os estados Ready, Reloading e Stopping ao systemd e transfere o descritor de arquivo do mapa BPF via um socket de domínio Unix antes de notificar a instância antiga a esvaziar as conexões.
- Retorno para máquina de desenvolvimento e ambiente restrito: no macOS ou em ambientes sem privilégios CAP_BPF / CAP_NET_ADMIN, o sistema degrada automaticamente para transferir o descritor de arquivo de escuta via um socket de domínio Unix SCM_RIGHTS (handoff_listener) e conclui o esvaziamento das conexões em conjunto com GOAWAY.

## Construindo Este Espaço de Trabalho

Os crates dependem do runtime por meio de uma exigência `path` ao lado de uma `version` de registro, de modo que um checkout de [hio](https://atomgit.com/net3/hio) deve estar ao lado deste repositório. O `cargo publish` remove o caminho e mantém a exigência de versão, portanto a estrutura local não altera a publicação.
