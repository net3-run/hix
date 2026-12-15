[![licença](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglês](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Chinês simplificado](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Uma ferramenta de análise e geração de código sem macros para a pilha da API hio.

Ela lê o código-fonte Rust de um diretório com estrutura convencional, resolve todos os tipos no formato de transmissão alcançáveis a partir de funções assíncronas públicas e gera um dispatcher Rust estável, juntamente com módulos de codificação/decodificação para navegadores compatíveis byte a byte com o icode do Rust.

## Instalação

```sh
cargo install --path gen
```

## Uso

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parâmetros:

- `<api_dir>`: O diretório que contém `mod.rs` ou `lib.rs`; cada submódulo público nele contido é mapeado para um grupo de rotas.
- `--rs`: Diretório de saída para `func.rs`, `mod.rs` e arquivos de dispatcher por rota.
- `--js`: Diretório de saída para módulos de codificação/decodificação, constantes e declarações `.d.ts`.
- `--runtime`: Caminho de importação do runtime do frontend, por padrão `./_.js`.
- `--icode-pkg`: Nome do pacote ou caminho de origem do runtime icode do frontend, por padrão `@i18n.site/icode`.
- `--bigint-type`: Aliases de tipos a serem mapeados para a codificação/decodificação de BigInt `u64n` ou `i64n`; podem ser fornecidos várias vezes ou separados por vírgulas.

## Convenções de análise

As rotas são submódulos públicos sob `api_dir`; cada `async fn` pública dentro de um módulo é uma interface, e a ordem dos parâmetros define a ordem no formato de transmissão. Os módulos públicos aninhados sob uma rota permanecem no grupo dessa rota.

Os parâmetros do framework são excluídos das assinaturas do frontend:

- `&Ctx`.
- `SetCookie` e `SetHeader`—se algum deles estiver presente, a interface será marcada como uma interface que grava cabeçalhos de resposta.
- `Ext<T>`—extraído do contexto da requisição e passado como `Ext(Rc<T>)`.
- `StreamTx<T>`—marca a interface como uma chamada de streaming no lado do servidor; o tipo de entrada é `T`.

Todos os demais parâmetros são parâmetros de entrada da lógica de negócio. A função retorna `hio_api_core::Result<T>` ou `hio_api_core::Result<T, E>`; as funções de streaming retornam `hio_api_core::Result<()>` ou `hio_api_core::Result<(), E>`. Os parâmetros de entrada ou elementos de stream `Result<T, E>` no nível de transmissão devem especificar explicitamente os dois parâmetros de tipo e são renderizados como `core::result::Result`.

Os caminhos dos artefatos gerados devem ser em ASCII. Após a normalização de caixa ASCII, os caminhos são verificados quanto a duplicatas em relação aos arquivos integrados e entre si; caminhos não-ASCII ou conflitos interrompem o processo antes de qualquer arquivo ser gravado.

## Numeração estável de funções

Antes da geração, o enum `Func` anterior é lido. As variantes existentes mantêm seus números; variantes excluídas são preservadas como comentários `// Variant = Id,`; novas variantes continuam após o maior número histórico. Os números nunca são reatribuídos a outras funções, de modo que clientes antigos permanecem compatíveis durante atualizações canary. Os números são extraídos exclusivamente de `func.rs` no diretório de saída: se este arquivo estiver ausente enquanto outros arquivos gerados ainda existirem, forem ilegíveis ou não puderem ser analisados, a geração falha imediatamente em vez de renumerar; excluir todo o diretório de saída é a forma explícita de renumerar.

## Envolvimento de parâmetros de entrada

Os parâmetros de entrada de negócio são decodificados de forma uniforme em um único ponto:

- Não há parâmetros de entrada de negócio: o payload da requisição está vazio.
- A única entrada de negócio é uma struct: a struct é decodificada diretamente.
- A única entrada de negócio é um escalar, contêiner, tupla ou enum, ou há múltiplas entradas: uma struct oculta `#[derive(icode::Decode)] struct __<Route><Fn>Args` é gerada.
- Os empréstimos `&str` são preservados, de modo que a struct de envolvimento carrega um lifetime; `&[u8]` é armazenado como `Vec<u8>` e reembolsado no momento da chamada.
- Campos consecutivos finais do tipo `Option<T>` recebem automaticamente `#[icode(default)]`, permitindo que clientes mais antigos os omitam.

Cada rota também gera um `Service` que implementa `RpcHandler` e um construtor `service()` para uso com `Router::put`.

## Alcançabilidade de tipos

O scanner rastreia `mod`, `use` e `pub use` ao longo dos parâmetros de entrada, valores de retorno, entradas de streaming e erros de negócio, cobrindo as dependências de caminho dentro do workspace, e gera apenas tipos verdadeiramente alcançáveis.

- Structs e enums genéricos são monomorfizados com base em seus argumentos de tipo concretos.
- Aliases de tipo `type` são expandidos automaticamente; aliases especificados via `--bigint-type` não geram arquivos e usam diretamente o codec BigInt.
- `#[icode(skip)]`, `#[icode(default)]` e o literal `#[icode(default = ...)]` em nível de campo são sincronizados no esquema; um simples `#[icode(default)]` é derivado apenas a partir de um `Default::default()` que pode ser reproduzido estaticamente.
- Tanto `#[icode(...)]` em nível de contêiner quanto em nível de campo são estritamente analisados; atributos desconhecidos e `default = ...` sempre geram erros.
- A geração falha com o arquivo de origem e o número da linha quando uma implementação `Default` é escrita manualmente, um enum não possui `#[default]` ou possui múltiplos, um campo do tipo `Result` está presente, o valor padrão não é um literal, um campo sem padrão explícito segue um campo com padrão, ou um tipo alcançável não possui os derives `Encode`/`Decode`.

## Artefatos de frontend

Os artefatos de frontend espelham o `icode.js`:

- Expressões compostas repetidas são extraídas para `_e.js` e `_d.js`, marcadas com `/*#__PURE__*/`; tipos com formatos de wire idênticos dentro do mesmo namespace reexportam diretamente o primeiro codec.
- Cada tipo nomeado gera `<Name>E.js` e `<Name>D.js`.
- Os índices dos campos de structs são exportados como `export const Name = { field: 0 }`; os números das variantes de enum são exportados de forma semelhante.
- Cada rota gera `<route>.js`, importando `req` e `stream` de `--runtime`, e vinculando o número da função, o codificador de entrada, o decodificador de resultado e o decodificador de erro.
- `ty.d.ts` declara tuplas nomeadas de structs, constantes de índice somente leitura, uniões de enum e variantes que carregam payload.
- Comentários de documentação `///` são mantidos no JS e em `.d.ts`, convertidos para JSDoc.

## Limitações

- `HashMap` e `HashSet` não possuem codec icode; use `BTreeMap` e `BTreeSet` em vez deles.
- Tipos recursivos são rejeitados porque o codec JS gerado não consegue expressar ciclos.
- Entradas do tipo `&[u8]` são decodificadas como `Vec<u8>` na struct wrapper e reempréstimas no momento da chamada, pois o icode não possui decodificador para fatias de bytes emprestadas.
- `Cow` suporta apenas `str`; lifetimes explícitos permitem apenas `'_`, enquanto `'static` e lifetimes nomeados são rejeitados; entradas de empréstimo mutável não são suportadas.
- `cfg` e `cfg_attr` não podem ser usados para condicionar itens da API, campos de structs ou variantes de enum; o gerador não consegue avaliar a feature alvo na linha de comando e reportará um erro com a localização do código-fonte.
