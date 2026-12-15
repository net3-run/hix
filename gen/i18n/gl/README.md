[![licenza](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglés](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Chinés simplificado](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Unha ferramenta de escaneo sen macros e xeración de código para a pila da API hio.

Lee o código fonte de Rust dun directorio convencional, resolve todos os tipos de formato de rede accesibles desde funcións async públicas e xera un despachador estable de Rust, xunto con módulos de codificación/descodificación para navegadores compatibles a nivel de bytes co icode de Rust.

## Instalación

```sh
cargo install --path gen
```

## Uso

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parámetros:

- `<api_dir>`: O directorio que contén `mod.rs` ou `lib.rs`; cada submódulo público baixo el mapea cun grupo de rutas.
- `--rs`: Directorio de saída para `func.rs`, `mod.rs` e os ficheiros despachadores por ruta.
- `--js`: Directorio de saída para os módulos de codificación/descodificación, as constantes e as declaracións `.d.ts`.
- `--runtime`: Ruta de importación do tempo de execución do frontend; por defecto, `./_.js`.
- `--icode-pkg`: Nome do paquete ou ruta de orixe do tempo de execución icode do frontend; por defecto, `@i18n.site/icode`.
- `--bigint-type`: Alias de tipo que se mapean con `u64n` ou `i64n` para a codificación/descodificación de BigInt; pódense indicar varias veces ou separalos por comas.

## Convencións de escaneo

As rutas son submódulos públicos baixo `api_dir`; cada `async fn` pública dentro dun módulo é unha interface, e a orde dos parámetros define a orde do formato de rede. Os módulos públicos anidados baixo unha ruta permanecen nese grupo de rutas.

Os parámetros do marco exclúense das sinaturas do frontend:

- `&Ctx`.
- `SetCookie` e `SetHeader`: se aparece algún deles, a interface márcase como capaz de escribir cabeceiras de resposta.
- `Ext<T>`: extráese do contexto da solicitude e pásase como `Ext(Rc<T>)`.
- `StreamTx<T>`: marca a interface como unha chamada de transmisión no lado do servidor; o tipo de entrada é `T`.

Todos os demais parámetros son parámetros de entrada de negocio. A función retorna `hio_api_core::Result<T>` ou `hio_api_core::Result<T, E>`; as funcións de transmisión retornan `hio_api_core::Result<()>` ou `hio_api_core::Result<(), E>`. Os parámetros de entrada ou os elementos de transmisión de tipo `Result<T, E>` a nivel de rede deben especificar explicitamente ambos os parámetros de tipo e represéntanse como `core::result::Result`.

Os camiños dos artefactos xerados deben ser en ASCII. Tras a conversión a minúsculas de ASCII, compróbanse os camiños en busca de duplicados fronte aos ficheiros integrados e entre si; os camiños non ASCII ou os conflitos interrompen o proceso antes de que se escriba ningún ficheiro.

## Numeración estable das funcións

Antes da xeración, léese o enumerado `Func` anterior. As variantes existentes conservan os seus números; as variantes eliminadas consérvanse como comentarios `// Variant = Id,`; as novas variantes continúan despois do número histórico máis alto. Os números nunca se reasignan a outras funcións, polo que os clientes antigos seguen sendo compatibles durante as actualizacións canarias. Os números só proceden de `func.rs` no directorio de saída: se este falta mentres outros ficheiros xerados aínda están presentes, son illibles ou non se poden analizar, a xeración fracasa de inmediato en lugar de renumerar; eliminar por completo o directorio de saída é a forma explícita de renumerar.

## Envoltura dos parámetros de entrada

Os parámetros de entrada de negocio descódificanse uniformemente nun único punto:

- Non hai parámetros de entrada de negocio: a carga útil da solicitude está baleira.
- A única entrada de negocio é unha estrutura: a estrutura descódificase directamente.
- A única entrada de negocio é un escalar, un contedor, unha tupla ou un enumerado, ou hai varias entradas: xérase unha estrutura oculta `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- Consérvanse os empréstimos de tipo `&str`, polo que a estrutura envoltora inclúe un prazo de vida; `&[u8]` almacénase como `Vec<u8>` e empréstase de novo no momento da chamada.
- Os campos consecutivos finais de tipo `Option<T>` reciben automaticamente `#[icode(default)]`, de modo que os clientes antigos poden omitilos.

Cada ruta tamén xera un `Service` que implementa `RpcHandler` e un construtor `service()` para usar con `Router::put`.

## Alcanzabilidade dos tipos

O escáner segue `mod`, `use` e `pub use` ao longo dos parámetros de entrada, os valores de retorno, as entradas de transmisión e os erros de negocio, abranguendo as dependencias de camiño dentro do espazo de traballo, e xera unicamente os tipos realmente alcanzables.

- As estruturas e enumerados xenéricos monomorfízanse segundo os seus argumentos de tipo concretos.
- Os alias de tipo `type` amplíanse automaticamente; os alias especificados mediante `--bigint-type` non xeran ficheiros e usan directamente o codificador BigInt.
- Os atributos a nivel de campo `#[icode(skip)]`, `#[icode(default)]` e o literal `#[icode(default = ...)]` sincronízanse no esquema; un simple `#[icode(default)]` só se deriva dunha `Default::default()` que se poida reproducir estaticamente.
- Tanto os atributos a nivel de contedor como a nivel de campo `#[icode(...)]` analízanse estritamente; os atributos descoñecidos e `default = ...` sempre producen erros.
- A xeración falla co ficheiro fonte e o número de liña cando se escribe manualmente unha implementación de `Default`, cando un enum carece de `#[default]` ou ten varios, cando está presente un campo `Result`, cando o valor por defecto non é un literal, cando un campo sen valor por defecto explícito segue a un campo con valor por defecto, ou cando un tipo accesible carece das derivacións `Encode`/`Decode`.

## Artefactos do frontend

Os artefactos do frontend corresponden a `icode.js`:

- As expresións compostas repetidas extráense en `_e.js` e `_d.js`, marcadas con `/*#__PURE__*/`; os tipos con formatos de rede idénticos dentro do mesmo espazo de nomes reexportan directamente o primeiro codec.
- Cada tipo nomeado xera `<Name>E.js` e `<Name>D.js`.
- Os índices dos campos das estruturas exportanse como `export const Name = { field: 0 }`; os números das variantes dos enums exportanse de maneira similar.
- Cada ruta xera `<route>.js`, importando `req` e `stream` de `--runtime`, e vinculando o número da función, o codificador de entrada, o descodificador de resultados e o descodificador de erros.
- `ty.d.ts` declara tuplas nomeadas de estruturas, constantes de índice de só lectura, unións de enums e variantes que transportan carga útil.
- Os comentarios de documentación `///` transpórtanse a JS e `.d.ts` e convértense en JSDoc.

## Limitacións

- `HashMap` e `HashSet` non teñen codec icode; utilicen `BTreeMap` e `BTreeSet` no seu lugar.
- Os tipos recursivos rexeítanse porque o codec JS xerado non pode expresar ciclos.
- As entradas `&[u8]` descódificanse como `Vec<u8>` na estrutura envolvente e reempréstanse no momento da chamada, porque icode non dispón de descodificador para fatias de bytes en préstamo.
- `Cow` só admite `str`; os prazos de vida explícitos só permiten `'_`, mentres que `'static` e os prazos de vida nomeados rexeítanse; as entradas de préstamo mutables non son compatibles.
- `cfg` e `cfg_attr` non se poden utilizar para condicionar elementos da API, campos de estruturas ou variantes de enums; o xerador non pode avaliar a característica de destino desde a liña de comandos e informará dun erro coa localización do código fonte.
