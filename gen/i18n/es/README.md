[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Una herramienta de escaneo y generación de código sin macros para la pila de la API hio.

Lee el código fuente de Rust desde un directorio convencional, resuelve todos los tipos de formato de transmisión accesibles desde funciones async públicas y genera un despachador estable de Rust, junto con módulos de codificación/decodificación para navegadores compatibles a nivel de bytes con icode de Rust.

## Instalación

```sh
cargo install --path gen
```

## Uso

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parámetros:

- `<api_dir>`: El directorio que contiene `mod.rs` o `lib.rs`; cada submódulo público bajo él se mapea a un grupo de rutas.
- `--rs`: Directorio de salida para `func.rs`, `mod.rs` y archivos de despachador por ruta.
- `--js`: Directorio de salida para módulos de codificación/decodificación, constantes y declaraciones `.d.ts`.
- `--runtime`: Ruta de importación para el entorno de ejecución del frontend, valor predeterminado `./_.js`.
- `--icode-pkg`: Nombre del paquete o ruta de origen para el entorno de ejecución icode del frontend, valor predeterminado `@i18n.site/icode`.
- `--bigint-type`: Alias de tipo para mapear a la codificación/decodificación de BigInt `u64n` o `i64n`; puede especificarse repetidamente o separarse por comas.

## Convenciones de escaneo

Las rutas son submódulos públicos bajo `api_dir`; cada `async fn` pública dentro de un módulo es una interfaz, y el orden de los parámetros define el orden del formato de transmisión. Los módulos públicos anidados bajo una ruta permanecen dentro de ese grupo de rutas.

Los parámetros del framework se excluyen de las firmas del frontend:

- `&Ctx`.
- `SetCookie` y `SetHeader`: si aparece alguno de ellos, la interfaz se marca como capaz de escribir encabezados de respuesta.
- `Ext<T>`: se extrae del contexto de la solicitud y se pasa como `Ext(Rc<T>)`.
- `StreamTx<T>`: marca la interfaz como una llamada de transmisión del lado del servidor; el tipo de entrada es `T`.

Todos los demás parámetros son parámetros de entrada de negocio. La función devuelve `hio_api_core::Result<T>` o `hio_api_core::Result<T, E>`; las funciones de transmisión devuelven `hio_api_core::Result<()>` o `hio_api_core::Result<(), E>`. Los parámetros de entrada o elementos de transmisión de tipo `Result<T, E>` a nivel de transmisión deben especificar explícitamente ambos parámetros de tipo y se representan como `core::result::Result`.

Las rutas de los artefactos generados deben ser ASCII. Tras el doblado de mayúsculas y minúsculas ASCII, las rutas se comprueban en busca de duplicados frente a los archivos integrados y entre sí; las rutas no ASCII o los conflictos interrumpen el proceso antes de que se escriba ningún archivo.

## Numeración estable de funciones

Antes de la generación, se lee el enum `Func` anterior. Las variantes existentes conservan sus números; las eliminadas se mantienen como comentarios `// Variant = Id,`; las nuevas variantes continúan a partir del número histórico más alto. Los números nunca se reasignan a otras funciones, de modo que los clientes antiguos siguen siendo compatibles durante las actualizaciones canary. Los números se obtienen exclusivamente de `func.rs` en el directorio de salida: si este falta mientras otros archivos generados siguen presentes, no se pueden leer o no se pueden analizar, la generación falla de inmediato en lugar de renumerar; eliminar todo el directorio de salida es la forma explícita de renumerar.

## Envoltura de parámetros de entrada

Los parámetros de entrada de negocio se decodifican de forma uniforme en un único punto:

- Sin parámetros de entrada de negocio: el cuerpo de la solicitud está vacío.
- Si el único parámetro de entrada de negocio es una estructura, esta se decodifica directamente.
- Si el único parámetro de entrada de negocio es un escalar, un contenedor, una tupla o un enum, o si hay varios parámetros de entrada, se genera una estructura oculta `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- Los préstamos `&str` se conservan, de modo que la estructura envolvente incluye un plazo de vida; `&[u8]` se almacena como `Vec<u8>` y se vuelve a prestar en el momento de la llamada.
- Los campos finales consecutivos de tipo `Option<T>` reciben automáticamente `#[icode(default)]`, de modo que los clientes antiguos pueden omitirlos.

Cada ruta también genera un `Service` que implementa `RpcHandler` y un constructor `service()` para su uso con `Router::put`.

## Alcanzabilidad de tipos

El escáner rastrea `mod`, `use` y `pub use` a lo largo de los parámetros de entrada, los valores de retorno, las entradas de transmisión y los errores de negocio, cubriendo las dependencias de rutas dentro del espacio de trabajo, y genera únicamente los tipos verdaderamente alcanzables.

- Las estructuras y enums genéricos se monomorfizan en función de sus argumentos de tipo concretos.
- Los alias de tipo `type` se expanden automáticamente; los alias especificados mediante `--bigint-type` no generan archivos y utilizan el códec BigInt directamente.
- Los atributos a nivel de campo `#[icode(skip)]`, `#[icode(default)]` y el literal `#[icode(default = ...)]` se sincronizan en el esquema; un simple `#[icode(default)]` solo se deriva de un `Default::default()` que pueda reproducirse estáticamente.
- Tanto los atributos `#[icode(...)]` a nivel de contenedor como los de campo se analizan estrictamente; los atributos desconocidos y `default = ...` siempre generan errores.
- La generación produce un error con el archivo fuente y el número de línea cuando se escribe manualmente una implementación de `Default`, un enum carece de `#[default]` o tiene múltiples, existe un campo de tipo `Result`, el valor por defecto no es un literal, un campo sin un valor por defecto explícito sigue a un campo con valor por defecto, o un tipo alcanzable carece de los derives `Encode`/`Decode`.

## Artefactos del frontend

Los artefactos del frontend reflejan `icode.js`:

- Las expresiones compuestas repetidas se extraen en `_e.js` y `_d.js`, marcadas con `/*#__PURE__*/`; los tipos con formatos de serialización idénticos dentro del mismo espacio de nombres reexportan directamente el primer codec.
- Cada tipo con nombre genera `<Name>E.js` y `<Name>D.js`.
- Los índices de los campos de las estructuras se exportan como `export const Name = { field: 0 }`; los números de las variantes de los enums se exportan de forma similar.
- Cada ruta genera `<route>.js`, importando `req` y `stream` desde `--runtime`, y vinculando el número de función, el codificador de entrada, el decodificador de resultados y el decodificador de errores.
- `ty.d.ts` declara tuplas con nombre de estructuras, constantes de índice de solo lectura, uniones de enums y variantes que transportan carga útil.
- Los comentarios de documentación `///` se trasladan a JS y `.d.ts`, convirtiéndose a JSDoc.

## Limitaciones

- `HashMap` y `HashSet` no tienen codec para icode; utilice `BTreeMap` y `BTreeSet` en su lugar.
- Los tipos recursivos se rechazan porque el codec JS generado no puede expresar ciclos.
- Las entradas de tipo `&[u8]` se decodifican como `Vec<u8>` en la estructura envolvente y se vuelven a tomar como referencia en el momento de la llamada, ya que icode no dispone de un decodificador para rebanadas de bytes prestadas.
- `Cow` solo es compatible con `str`; los tiempos de vida explícitos solo permiten `'_`, mientras que `'static` y los tiempos de vida con nombre se rechazan; no se admiten entradas de préstamo mutable.
- `cfg` y `cfg_attr` no pueden utilizarse para condicionar elementos de la API, campos de estructuras o variantes de enums; el generador no puede evaluar la característica de destino desde la línea de comandos y reportará un error indicando la ubicación del código fuente.
