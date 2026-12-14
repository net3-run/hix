[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglés](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![chinés simplificado](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Ferramenta de escaneo sen macros e xeración de código para a pila tecnolóxica da API hio.

Lé a fonte Rust dos directorios por convención, analisa todos os tipos en formato de liña alcanzables dende funcións asíncronas públicas, e xera despachadores Rust estables xunto con módulos de codificación/descodificación para navegador coherentes a nivel de bytes co icode de Rust.

## Instalación

```sh
cargo install --path gen
```

## Uso

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parámetros:

- `<api_dir>`: directorio que contén `mod.rs` ou `lib.rs`, onde cada submódulo público baixo el corresponde a un grupo de roteamento.
- `--rs`: directorios de saída para `func.rs`, `mod.rs` e os despachadores de cada rota.
- `--js`: directorios de saída para os módulos de codificación/descodificación, as constantes e as declaracións `.d.ts`.
- `--runtime`: camiño de importación do tempo de execución da fronte, por defecto `./_.js`.
- `--icode-pkg`: nome do paquete ou camiño de fonte do tempo de execución icode da fronte, por defecto `@i18n.site/icode`.
- `--bigint-type`: alias de tipos que deben mapearse á codificación/descodificación BigInt de `u64n` ou `i64n`; pódese repetir ou separar por comas.

## Convencións de escaneo

As rotas son submódulos públicos baixo `api_dir`; cada `async fn` público dentro dun módulo é unha interface, e a orde dos parámetros é a orde do formato de liña. Os módulos públicos aniñados baixo unha ruta seguen a pertencer ao grupo desa ruta.

Os parámetros do marco non entran na sinatura da fronte:

- `&Ctx`.
- `SetCookie` e `SetHeader`; a aparición de calquera dos dous marca a interface como escritura de cabeceiras de resposta.
- `Ext<T>`, extraído do contexto da solicitude e pasado como `Ext(Rc<T>)`.
- `StreamTx<T>`, marca a interface como chamada en fluxo do lado do servidor, co tipo de entrada `T`.

Os demais parámetros son parámetros de entrada de negocio. As funcións devolven `hio_api_core::Result<T>` ou `hio_api_core::Result<T, E>`; as funcións en fluxo devolven `hio_api_core::Result<()>` ou `hio_api_core::Result<(), E>`. Os parámetros de entrada ou elementos de fluxo `Result<T, E>` de nivel de liña deben especificar os dous parámetros de tipo e renderizarse como `core::result::Result`.

Os camiños dos artefactos xerados deben ser ASCII. Despois de plegar en maiúsculas e minúsculas ASCII, compáranse cos ficheiros integrados e entre si para detectar duplicados; camiños non ASCII ou conflitos interrompen o proceso antes de escribir calquera ficheiro.

## Numeración estable das funcións

Antes de xerar, lée a enumración `Func` da última xeración. Os variantes existentes conservan a súa numeración; os variantes eliminados conservanse como comentario `// Variant = Id,`; os novos variantes continúan dende a numeración máxima histórica. A numeración non se reasigna a outras funcións; durante unha migración gradual, os clientes antigos seguen sendo compatibles. A numeración provén só do `func.rs` no directorio de saída: se falta mentres outros ficheiros xerados seguen presentes, non é lexible ou non se pode analizar, a xeración falla directamente en vez de reiniciar a numeración; eliminar todo o directorio de saída é a forma explícita de renumerar.

## Envoltura dos parámetros de entrada

Os parámetros de entrada de negocio decódefanse de forma unificada nun só lugar:

- Sen parámetros de entrada de negocio: a carga da solicitude está baleira.
- O único parámetro de entrada de negocio é un struct: decódese directamente ese struct.
- O único parámetro de entrada de negocio é un escalar, contedor, tupla ou enum, ou hai varios parámetros de entrada: xérase un `#[derive(icode::Decode)] struct __<Route><Fn>Args` oculto.
- `&str` conserva o préstamo, polo que o struct envolvente leva un tempo de vida; `&[u8]` almacénase como `Vec<u8>` e préstase no momento da chamada.
- Os `Option<T>` consecutivos ao final adóitense automaticamente con `#[icode(default)]`; os clientes antigos poden omite-los.

Cada ruta tamén xera un `Service` que implementa `RpcHandler` e un constructor `service()` para usar con `Router::put`.

## Alcanzabilidade dos tipos

O escaneador segue `mod`, `use` e `pub use` a través dos parámetros de entrada, valores devoltos, elementos en fluxo e erros de negocio, cubrindo as dependencias de camiños da área de traballo onde se atopa, e xera só os tipos realmente alcanzables.

- Os structs e enums xenéricos instancíanse segundo os argumentos concretos.
- Os alias `type` expánsese automaticamente; os alias especificados en `--bigint-type` non xeran ficheiros, usan directamente a codificación/descodificación BigInt.
- Os `#[icode(skip)]`, `#[icode(default)]` e literais `#[icode(default = ...)]` nos campos síncronanse no esquema; un `#[icode(default)]` simple infírese só cando `Default::default()` sexa reproducible estaticamente.
- Os `#[icode(...)]` a nivel de contedor e a nivel de campo anúncianse estritamente; propiedades descoñecidas e `default = ...` provocan sempre erro.
- A xeración falla e indícase o ficheiro de orixe e o número de liña cando: hai un `Default` manual, un enum sen `#[default]` ou con máis dun, un campo `Result`, un valor por defecto que non é un literal, un campo sen marca de por defecto despois dun campo con marca de por defecto, ou un tipo alcanzable sen o derivado `Encode` ou `Decode`.

## Artefactos da fronte

Os artefactos da fronte seguen `icode.js`:

- As expresións compostas repetidas extráense a `_e.js` e `_d.js`, marcadas con `/*#__PURE__*/`; os tipos co mesmo formato de liña dentro do mesmo espazo de nomes reexportan directamente o primeiro codificador/descodificador.
- Cada tipo con nome xera `<Name>E.js` e `<Name>D.js`.
- Os índices de campos dos structs exportanse como `export const Name = { field: 0 }`; a numeración dos variantes dos enums exportase do mesmo xeito.
- Cada ruta xera `<route>.js`, que importa `req` e `stream` desde `--runtime` e vincula a numeración da función, o codificador dos parámetros de entrada, o descodificador do resultado e o descodificador de erros.
- `ty.d.ts` declara tuplas nomeadas de structs, constantes de índice só lectura, unións de enums e variantes con carga.
- Os comentarios `///` transpórtanse ao JS e `.d.ts`, converténdose en JSDoc.

## Limitacións

- `HashMap` e `HashSet` non teñen codificación/decodificación icode; empregade `BTreeMap` e `BTreeSet` no seu lugar.
- Os tipos recursivos rexeítanse, xa que a codificación/decodificación JS xerada non pode representar ciclos.
- Os parámetros de entrada `&[u8]` descodifícanse como `Vec<u8>` dentro da estrutura de envoltura e empréstanse ao chamar, xa que icode non ten un decodificador para empréstamos de fatias de bytes.
- `Cow` só admite `str`; os ciclos de vida explícitos só permiten `'_`, e `'static` e os ciclos de vida nomeados rexeitanse; non se admiten parámetros de entrada con préstamo mutable.
- `cfg` e `cfg_attr` non poden condicionar elementos da API, campos de estruturas nin variantes de enumeracións; o xerador non pode avalíar na liña de comandos a característica de destino e xerará un erro coa localización no código fonte.
