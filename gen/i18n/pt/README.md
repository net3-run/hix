[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Português](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Ferramenta de varredura sem macros e geração de código para a stack técnica da API hio.

Ela lê o código-fonte Rust em diretórios convencionados, analisa todos os tipos de formato de linha alcançáveis a partir de funções assíncronas públicas e gera um distribuidor Rust estável, além de módulos de codificação/decodificação para navegador compatíveis a nível de byte com o icode Rust.

## Instalação

```sh
cargo install --path gen
```

## Uso

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parâmetros:

- `<api_dir>`: diretório que contém `mod.rs` ou `lib.rs`; cada submódulo público sob ele corresponde a um grupo de rotas.
- `--rs`: diretórios de saída para `func.rs`, `mod.rs` e os distribuidores de cada rota.
- `--js`: diretórios de saída para os módulos de codificação/decodificação, constantes e declarações `.d.ts`.
- `--runtime`: caminho de importação do tempo de execução do front-end; padrão `./_.js`.
- `--icode-pkg`: nome do pacote ou caminho do código-fonte do tempo de execução icode do front-end; padrão `@i18n.site/icode`.
- `--bigint-type`: aliases de tipo que devem ser mapeados para a codificação/decodificação de BigInt `u64n` ou `i64n`; pode ser repetido ou separado por vírgulas.

## Convenções de varredura

As rotas são submódulos públicos sob `api_dir`; cada `async fn` pública dentro de um módulo é uma interface, e a ordem dos parâmetros corresponde à ordem do formato de linha. Módulos públicos aninhados sob uma rota pertencem ao mesmo grupo de rotas.

Parâmetros do framework não entram na assinatura do front-end:

- `&Ctx`.
- `SetCookie` e `SetHeader`; a presença de qualquer um marca a interface como responsável por escrever cabeçalhos de resposta.
- `Ext<T>`; após extração do contexto da requisição, é passado como `Ext(Rc<T>)`.
- `StreamTx<T>`; marca a interface como chamada de streaming do lado do servidor, com tipo de elemento `T`.

Os demais parâmetros são parâmetros de entrada da aplicação. A função retorna `hio_api_core::Result<T>` ou `hio_api_core::Result<T, E>`; funções de streaming retornam `hio_api_core::Result<()>` ou `hio_api_core::Result<(), E>`. Parâmetros de entrada ou elementos de streaming do tipo `Result<T, E>` devem especificar os dois parâmetros de tipo e ser renderizados como `core::result::Result`.

Os caminhos dos artefatos gerados devem ser em ASCII. Após a normalização de maiúsculas/minúsculas em ASCII, os caminhos são verificados quanto a duplicatas com arquivos integrados e entre si; caminhos não ASCII ou conflitos interrompem a geração antes de qualquer arquivo ser escrito.

## Numeração estável de funções

Antes da geração, o enum `Func` da execução anterior é lido. Variantes existentes mantêm suas numerações; variantes removidas são preservadas com o comentário `// Variant = Id,`, e novas variantes recebem numerações sequenciais a partir do maior valor histórico. As numerações não são realocadas para outras funções, garantindo compatibilidade com clientes antigos durante atualizações graduais. A numeração vem exclusivamente de `func.rs` no diretório de saída: se esse arquivo estiver ausente enquanto outros arquivos gerados ainda existirem, forem ilegíveis ou não puderem ser analisados, a geração falha diretamente em vez de renumerar; a exclusão completa do diretório de saída é a única forma de renumerar explicitamente.

## Empacotamento de parâmetros de entrada

Todos os parâmetros de entrada da aplicação são decodificados em um único ponto:

- Sem parâmetros de entrada: o corpo da requisição fica vazio.
- Único parâmetro de entrada do tipo struct: decodifica a struct diretamente.
- Único parâmetro de entrada sendo escalar, contêiner, tupla ou enum, ou múltiplos parâmetros de entrada: gera a struct oculta `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` mantém o empréstimo, e a struct de empacotamento inclui um lifetime; `&[u8]` é armazenado como `Vec<u8>` e emprestado no momento da chamada.
- `Option<T>` consecutivos no final recebem automaticamente `#[icode(default)]`, permitindo que clientes antigos os omitam.

Cada rota também gera um `Service` que implementa `RpcHandler` e um construtor `service()` para uso com `Router::put`.

## Alcançabilidade de tipos

O varredor rastreia `mod`, `use` e `pub use` a partir de parâmetros de entrada, valores de retorno, elementos de streaming e erros da aplicação, cobrindo as dependências de caminho do workspace em que estão localizadas, e gera apenas os tipos efetivamente alcançáveis.

- Structs e enums genéricos são monomorfizados com base nos argumentos concretos.
- Aliases de `type` são expandidos automaticamente; os aliases especificados com `--bigint-type` não geram arquivos e usam diretamente a codificação/decodificação de BigInt.
- `#[icode(skip)]`, `#[icode(default)]` e o literal `#[icode(default = ...)]` em campos são sincronizados com o schema; `#[icode(default)]` isolado é derivado apenas com base em `Default::default()` que possa ser reproduzido estaticamente.
- `#[icode(...)]` em nível de contêiner e de campo são analisados estritamente; atributos desconhecidos e `default = ...` geram erro.
- Implementação manual de `Default`, enum com ausência ou múltiplos `#[default]`, campo do tipo `Result`, valor padrão que não seja um literal, campo não marcado como padrão após um campo com padrão, ou tipo alcançável que não possua as derivações `Encode` ou `Decode` — a geração falha e informa o arquivo e a linha de origem.

## Artefatos de front-end

Os artefatos de front-end são compatíveis com o `icode.js`:

- Expressões compostas duplicadas são extraídas para `_e.js` e `_d.js`, marcadas com `/*#__PURE__*/`; no mesmo namespace, tipos com formato de linha idêntico reexportam diretamente o primeiro codificador/decodificador.
- Cada tipo nomeado gera `<Name>E.js` e `<Name>D.js`.
- Os índices dos campos de uma struct são exportados como `export const Name = { field: 0 }`; os números das variantes de um enum também são exportados.
- Cada rota gera `<route>.js`, que importa `req` e `stream` a partir de `--runtime` e vincula o número da função, o codificador de parâmetros de entrada, o decodificador de resultados e o decodificador de erros.
- O arquivo `ty.d.ts` declara structs, tuplas nomeadas, constantes de índice somente leitura, unions de enum e variantes com payload.
- Comentários `///` são transmitidos para JS e `.d.ts`, convertidos para JSDoc.

## Limitações

- `HashMap` e `HashSet` não possuem codificação/decodificação icode; use `BTreeMap` e `BTreeSet` em seu lugar.
- Tipos recursivos serão rejeitados, pois a codificação/decodificação JS gerada não consegue representar ciclos.
- Parâmetros de entrada do tipo `&[u8]` são decodificados como `Vec<u8>` na estrutura de empacotamento e, em seguida, emprestados na chamada, pois o icode não possui um decodificador para fatias de bytes emprestadas.
- `Cow` suporta apenas `str`; ciclos de vida explícitos permitem somente `'_`; `'static` e ciclos de vida nomeados serão rejeitados; parâmetros de entrada com empréstimo mutável não são suportados.
- `cfg` e `cfg_attr` não podem controlar o acesso a itens de API, campos de estruturas ou variantes de enumeração; o gerador não consegue avaliar a feature alvo na linha de comando e reportará um erro com a localização no código-fonte.
