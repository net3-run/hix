[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglés](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Chino simplificado](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Herramienta de escaneo sin macros y generación de código para el stack técnico de la API de hio.

Lee el código fuente de Rust en el directorio convenido, analiza todos los tipos de formato lineal alcanzables desde las funciones asíncronas públicas y genera un distribuidor estable de Rust y módulos de codificación y decodificación para el navegador, compatibles a nivel de bytes con icode de Rust.

## Instalación

```sh
cargo install --path gen
```

## Uso

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parámetros:

- `<api_dir>`: directorio que contiene `mod.rs` o `lib.rs`; cada submódulo público que albergue corresponde a un grupo de rutas.
- `--rs`: directorio de salida para `func.rs`, `mod.rs` y los distribuidores de cada ruta.
- `--js`: directorio de salida para los módulos de codificación y decodificación, las constantes y las declaraciones `.d.ts`.
- `--runtime`: ruta de importación del entorno de ejecución del frontend; por defecto, `./_.js`.
- `--icode-pkg`: nombre del paquete o ruta del código fuente del entorno de ejecución de icode del frontend; por defecto, `@i18n.site/icode`.
- `--bigint-type`: alias de tipo que deben mapearse a la codificación y decodificación de BigInt `u64n` o `i64n`; puede especificarse varias veces o separarse por comas.

## Convenciones de escaneo

Las rutas son los submódulos públicos dentro de `api_dir`. Cada `async fn` pública del módulo constituye una interfaz, y el orden de los parámetros define el orden del formato lineal. Los módulos públicos anidados dentro de una ruta siguen perteneciendo a ese mismo grupo de rutas.

Los parámetros del framework no se incluyen en la firma del frontend:

- `&Ctx`.
- `SetCookie` y `SetHeader`; la presencia de cualquiera de ellos marca la interfaz como encargada de escribir encabezados de respuesta.
- `Ext<T>`: se extrae del contexto de la solicitud y se pasa como `Ext(Rc<T>)`.
- `StreamTx<T>`: marca la interfaz como una llamada con streaming del lado del servidor, cuyo tipo de elemento es `T`.

Todos los demás parámetros son parámetros de entrada de negocio. La función devuelve `hio_api_core::Result<T>` o `hio_api_core::Result<T, E>`; las funciones con streaming devuelven `hio_api_core::Result<()>` o `hio_api_core::Result<(), E>`. Los parámetros de entrada o los elementos de streaming de tipo `Result<T, E>` deben especificar ambos parámetros de tipo y representarse como `core::result::Result`.

Las rutas de los artefactos generados deben estar en ASCII. Tras normalizar mayúsculas y minúsculas en las rutas, se comprueban las duplicaciones con los archivos integrados y entre sí; las rutas que no sean ASCII o que generen conflictos interrumpen el proceso antes de escribir cualquier archivo.

## Numeración estable de funciones

Antes de la generación, se lee el enumerado `Func` de la ejecución anterior. Las variantes existentes conservan su número, las eliminadas se conservan mediante el comentario `// Variant = Id,` y las nuevas toman el siguiente número después del máximo registrado. Los números no se reasignan a otras funciones, de modo que los clientes antiguos siguen siendo compatibles durante las actualizaciones graduales. La numeración solo se extrae de `func.rs` en el directorio de salida: si este archivo falta pero existen otros archivos generados, o si no se puede leer o analizar, la generación falla directamente en lugar de renumerar; para renumerar explícitamente hay que eliminar todo el directorio de salida.

## Envoltura de parámetros de entrada

Todos los parámetros de entrada de negocio se decodifican en un único punto:

- Si no hay parámetros de entrada de negocio, el cuerpo de la solicitud está vacío.
- Si el único parámetro de entrada de negocio es una estructura, se decodifica directamente dicha estructura.
- Si el único parámetro de entrada de negocio es un escalar, un contenedor, una tupla o un enumerado, o si hay varios parámetros de entrada, se genera la estructura oculta `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` conserva el préstamo, por lo que la estructura envolvente incluye un plazo de vida; `&[u8]` se almacena como `Vec<u8>` y se vuelve a tomar como préstamo durante la llamada.
- A los `Option<T>` consecutivos al final se les añade automáticamente `#[icode(default)]`, de modo que los clientes antiguos pueden omitirlos.

Para cada ruta también se generan un `Service` que implementa `RpcHandler` y un constructor `service()` destinado a `Router::put`.

## Alcanzabilidad de tipos

El escáner sigue `mod`, `use` y `pub use` a través de los parámetros de entrada, los valores de retorno, los elementos de streaming y los errores de negocio, cubriendo las dependencias de rutas del espacio de trabajo correspondiente, y genera únicamente los tipos que son realmente alcanzables.

- Las estructuras y enumerados genéricos se monomorfizan según los argumentos concretos.
- Los alias `type` se expanden automáticamente; los alias especificados con `--bigint-type` no generan archivos y utilizan directamente la codificación y decodificación de BigInt.
- `#[icode(skip)]`, `#[icode(default)]` y el literal `#[icode(default = ...)]` aplicados a campos se sincronizan con el esquema; `#[icode(default)]` sin argumentos solo se deriva a partir de `Default::default()` cuando puede reproducirse de forma estática.
- Tanto los atributos `#[icode(...)]` a nivel de contenedor como los aplicados a campos se analizan estrictamente; los atributos desconocidos y `default = ...` generan error.
- La generación falla y muestra el archivo y la línea de origen cuando se implementa manualmente `Default`, cuando un enumerado carece de variantes o tiene varias con `#[default]`, cuando hay campos de tipo `Result`, cuando el valor predeterminado no es un literal, cuando hay campos sin el atributo predeterminado después de un campo predeterminado, o cuando a un tipo alcanzable le falta la derivación de `Encode` o `Decode`.

## Artefactos del frontend

Los artefactos del frontend se alinean con `icode.js`:

- Las expresiones compuestas duplicadas se extraen en `_e.js` y `_d.js` y se marcan con `/*#__PURE__*/`; dentro del mismo espacio de nombres, los tipos con el mismo formato lineal reexportan directamente el primer codificador y decodificador.
- Para cada tipo con nombre se generan `<Name>E.js` y `<Name>D.js`.
- Los índices de los campos de las estructuras se exportan como `export const Name = { field: 0 }`; los números de las variantes de los enumerados también se exportan.
- Para cada ruta se genera `<route>.js`, que importa `req` y `stream` desde `--runtime` y vincula el número de la función, el codificador de parámetros de entrada, el decodificador de resultados y el decodificador de errores.
- El archivo `ty.d.ts` declara las tuplas con nombre de las estructuras, las constantes de índice de solo lectura, las uniones de enumerados y las variantes con carga útil.
- Los comentarios `///` se transmiten a JS y a `.d.ts`, donde se convierten en JSDoc.

## Limitaciones

- `HashMap` y `HashSet` no tienen codificación/decodificación de icode; utilice `BTreeMap` y `BTreeSet` en su lugar.
- Los tipos recursivos serán rechazados, ya que la codificación/decodificación de JS generada no puede expresar ciclos.
- Los parámetros de entrada de tipo `&[u8]` se decodifican como `Vec<u8>` dentro de la estructura de empaquetado y se toman prestados en el momento de la llamada, porque icode no dispone de un decodificador para fragmentos de bytes tomados prestados.
- `Cow` solo es compatible con `str`; los ciclos de vida explícitos solo permiten `'_`; `'static` y los ciclos de vida con nombre serán rechazados; no se admiten parámetros de entrada con préstamo mutable.
- `cfg` y `cfg_attr` no pueden condicionar elementos de la API, campos de estructuras ni variantes de enumeraciones; el generador no puede evaluar las características objetivo desde la línea de comandos y emitirá un error con la ubicación en el código fuente.
