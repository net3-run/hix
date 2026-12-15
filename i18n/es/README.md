# hio_api

Un marco unificado de HTTP (HTTP/1.1, HTTP/2, HTTP/3), caché dinámica de certificados y procesamiento por lotes en streaming, construido sobre el runtime asíncrono thread-local de hio y el códec binario columnar [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Todas las solicitudes RPC usan PUT de forma uniforme; las entradas, salidas y errores de negocio se codifican con icode. Una sola solicitud admite invocaciones concurrentes multiplexadas y envío en streaming desde el servidor, y se generan automáticamente una enumeración incremental y un módulo de llamadas del lado del navegador mediante un escaneo puramente basado en convenciones y sin macros.

## Objetivos de diseño

- Servidor multiprotocolo unificado: HTTP/1.1 se ofrece por defecto, mientras que TLS, HTTP/2 (QUIC completamente propio) y HTTP/3 se habilitan bajo demanda mediante features, exponiendo una abstracción coherente de enrutamiento y respuestas en streaming.
- Arquitectura thread-local sin bloqueos: hereda el modelo de bucle de eventos exclusivo por núcleo de hio; las rutas críticas no introducen bloqueos entre núcleos, operaciones atómicas ni boxing de despacho dinámico, y la cadena de middleware se monomorfiza en tiempo de compilación.
- Procesamiento por lotes agrupado y streaming multiplexado: permite montar middleware independiente en las rutas. Las llamadas concurrentes a la misma ruta se empaquetan en un único PUT; el servidor las ejecuta de forma concurrente y responde en orden de finalización mediante streaming explícito delimitado por frames, a la vez que admite envíos continuos desde el servidor para una sola llamada.
- Mecanismo de barrera de escritura de cabeceras: el generador de código escanea en tiempo de compilación las firmas de interfaz en busca de SetCookie o SetHeader y genera RpcHandler::writes_head. El servidor aplaza el volcado de las cabeceras de respuesta hasta que finalizan todas las llamadas de escritura de cabeceras, luego fusiona las cabeceras y reanuda la salida en streaming.
- Caché dinámica de certificados sin bloqueos y de núcleo único: carga bajo demanda según SNI y agrupa solicitudes concurrentes, admite compartición de comodines y callbacks de expiración. La misma instancia de caché emite configuraciones de servidor TCP y QUIC respectivamente según ALPN.
- Generación de código por convención pura y sin macros: utiliza análisis sintáctico de Rust para escanear el directorio de convenciones y las funciones async públicas, manteniendo de forma incremental una enumeración de funciones con IDs que nunca se reutilizan y un despachador, y genera módulos JS tree-shakable bajo demanda y declaraciones de tipos completas alineadas con [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Procesamiento por lotes automático y reintento de CAPTCHA sin interrupciones: el entorno de ejecución del navegador agrupa automáticamente microtareas por ruta; las llamadas de streaming del lado del servidor se envían de forma independiente y admiten cancelación. Cuando se activa un código de estado de CAPTCHA, las ventanas emergentes no se fusionan: cada llamada se reintenta individualmente, con las credenciales devueltas mediante encabezados de solicitud.
- Reinicio sin interrupciones y apagado controlado: integra una señal ShutdownFlag para el vaciado de colas y proporciona un flujo de reinicio en caliente sin pérdida de paquetes en Linux, en coordinación con systemd, abarcando la migración TCP y el enrutamiento QUIC a nivel de kernel basado en la codificación DCID.

## Estructura de módulos

Este espacio de trabajo solo contiene la suite RPC de nivel superior:

- core (hio_api_core): el núcleo de procesamiento por lotes en streaming basado en icode, que define el enmarcado explícito de respuestas, los códigos de estado State, el contexto de solicitud Ctx y el acceso a propiedades, el almacenamiento en caché de extractores por lote, la barrera de escritura RpcHandler::writes_head y StreamTx.
- cookie (hio_api_cookie): middleware de cookies de dispositivo y extractor de DeviceId; una única i Cookie lleva un identificador de longitud fija y la fecha de emisión.
- captcha (hio_api_captcha): extractor de credenciales para el reintento de CAPTCHA, que decodifica el base64url sin relleno del encabezado c.
- gen (hio_api_gen / hio-api-gen): herramienta de línea de comandos para el análisis sintáctico y la generación de código en Rust que analiza los argumentos mediante clap_args y produce un enum Func incrementalmente estable, un despachador del lado del servidor, módulos de códec para el frontend y declaraciones de tipos.
- js: el entorno de ejecución del lado del navegador _.js, que proporciona una cola de lotes autoagrupada basada en microtareas, análisis de marcos de streaming, reintento independiente de CAPTCHA y ganchos para códigos de estado.

## Ergonomía del backend

### Definición de interfaces basada puramente en convenciones y sin macros

Siguiendo las convenciones de directorio de [hpc](https://github.com/i18n-site/hpc), los submódulos públicos situados en la raíz se analizan y corresponden a grupos de rutas; las funciones async públicas dentro de un submódulo se exponen directamente como interfaces, sin necesidad de anotaciones de macros de procedimiento en las funciones de negocio.

Por ejemplo, el mapeo de directorios es el siguiente:

- El pub mod pub_api de api/mod.rs se expone como el módulo de enrutamiento gen::pub_api
- pub async fn signin de api/auth.rs se expone como una interfaz dentro de ese grupo.

Los parámetros se clasifican automáticamente por tipo durante el análisis sintáctico:

- Los primitivos y manejadores del framework, incluidos &Ctx, SetCookie, SetHeader y StreamTx, no se incluyen en la lista de parámetros del frontend.
- Los extractores se declaran uniformemente mediante Ext, p. ej. Ext(user): Ext<AuthUser>; los tipos de negocio utilizan rutas completas, p. ej. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, y son extraídos automáticamente por el contexto del lado del servidor.
- Todos los parámetros restantes se mapean a los argumentos de la llamada del front-end en el orden de declaración, y todo el payload se transmite como icode.

Ejemplo de función de negocio:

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

// Llamada unaria: omita el segundo parámetro genérico cuando no se necesite un tipo de error personalizado.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Extractores personalizados y errores de negocio fuertemente tipados.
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

// Interfaz de write-head: se marca como true en el writes_head generado cuando la firma incluye SetCookie o SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Devuelve un código de estado de CAPTCHA con un payload de desafío opcional.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Los errores de negocio se convierten automáticamente en tramas de error fuertemente tipadas mediante ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Envío de streaming del lado del servidor: emitir entradas continuamente a través de StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Cuando el cliente se desconecta, send devuelve un error; salir inmediatamente y liberar la tarea ascendente.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extractores y Almacenamiento en caché intra-lote

Las llamadas concurrentes en el mismo lote comparten el contexto de solicitud Ctx. Una vez que un extractor personalizado implementa Extract, se almacena en caché por TypeId en el contexto local del hilo dentro de ese lote, evitando que múltiples subllamadas concurrentes consulten de forma redundante el estado de inicio de sesión o la base de datos.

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
      // Abortar directamente la subllamada actual con un código de estado del framework.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Barrera de Write-Header y ejecución concurrente

Los encabezados de la respuesta HTTP deben enviarse antes del primer fragmento del cuerpo; de lo contrario, el servidor ya no podrá emitir Set-Cookie.

El generador de código produce RpcHandler::writes_head(&self, func_id: u32) -> bool según las firmas de las funciones de negocio; el servidor cambia el modo de salida dependiendo de si el lote contiene llamadas write-head:

- Para un lote normal sin interfaces write-head, el middleware más externo vacía los encabezados de la respuesta HTTP inmediatamente después de escribirlos; las subinvocaciones se ejecutan concurrentemente y devuelven los marcos en el orden de finalización.
- Cuando el lote contiene interfaces write-head, todas las subinvocaciones siguen iniciándose concurrentemente, pero el vaciado de los encabezados de la respuesta HTTP se pospone hasta que finalice cada llamada write-head; los marcos de las llamadas normales finalizadas antes se almacenan en un búfer de memoria. Cuando la última llamada write-head finaliza o sale anticipadamente, los encabezados de la respuesta se fusionan y envían inmediatamente, se vacía el búfer y se reanuda la salida en streaming directo.

### Enrutamiento, middleware y arranque

El enrutamiento utiliza un ensamblaje genérico basado en cadenas, compatible con la coexistencia de rutas HTTP simples y rutas de procesamiento por lotes agrupadas; todas las rutas y el middleware se monomorfizan en tiempo de compilación, sin sobrecarga de despacho dinámico. Las capas se envuelven de adentro hacia afuera según el orden de registro; las capas registradas posteriormente quedan en el lado externo y reciben las solicitudes primero.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Grupo público: montar el middleware de Cookie del identificador de dispositivo
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Grupo de autenticación: adjuntar opcionalmente middleware independiente antes de fusionarlo con la ruta principal
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Ruta HTTP regular.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Middleware externo compartido.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Las cookies de dispositivo de origen cruzado requieren que las credenciales se habiliten explícitamente
        .with_credential(true)
        // El encabezado de reintento de captcha requiere autorización explícita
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

El servidor subyacente hio_srv::Server proporciona puntos de entrada explícitos para el controlador: Server::on(core, addr) y Server::with_listener(listener); cuando la característica h3 está habilitada, with_alt_svc y serve_h3(app, h3_cfg) permiten servir HTTP/1.1, HTTP/2 y HTTP/3 simultáneamente en el mismo puerto, compartiendo la misma enrutación, middleware y bandera de cierre.

### Middleware y utilidades de solicitud

Extraídos de [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) y [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) para convertirse en middleware y extractores locales al hilo. Las cookies de dispositivo son proporcionadas por `hio_api_cookie`, el middleware HTTP de propósito general por `hio_srv_mw` y las credenciales de captcha por `hio_api_captcha`:

- CookieI: utiliza una única cookie i cuyo valor es un identificador de dispositivo de dieciséis bytes más una fecha de emisión fija de cuatro caracteres; cuando falta o está mal formada, se generan bytes aleatorios y se entregan codificados en base64url, con los atributos HttpOnly, Secure, Path=/, Partitioned y un vencimiento máximo de cuatrocientos días.
- Renovación automática: cuando la fecha de emisión supera el intervalo de renovación predeterminado de aproximadamente 12 días o se encuentra en el futuro, se vuelve a emitir la misma i con una fecha de emisión actualizada; no se escribe ningún encabezado de respuesta para las solicitudes dentro de dicho intervalo. Los proxies de borde utilizan los primeros 22 caracteres como clave de enrutamiento estable.
- Política de dominio: por defecto utiliza CookieDomain::AUTO_TLD, que extrae el sufijo público final del Host de la solicitud (ajustable mediante with_tld_level); también se admiten CookieDomain::fixed para un dominio fijo especificado y CookieDomain::HOST_ONLY para limitar el alcance al Host actual.
- RealIp: los encabezados de proxy no son de confianza por defecto; tras llamar a .trusted(), la dirección real del cliente se resuelve en el orden de prioridad CF-Connecting-IP, X-Real-IP, X-Forwarded-For, recurriendo a la dirección de conexión del par cuando ningún encabezado coincide o la confianza no está habilitada.
- CaptchaToken: lee la credencial de captcha codificada en base64url del encabezado de reintento c y la inyecta en el contexto para la verificación de la API.
- Cors: admite CorsOrigin::Any, CorsOrigin::Echo y CorsOrigin::Fixed; intercepta automáticamente las peticiones preflight OPTIONS y devuelve 204; por defecto solo se permite content-type y se añade la cabecera captcha mediante allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: valida el límite de longitud en bytes del cuerpo de la solicitud en la etapa de middleware y devuelve 413 Payload Too Large al superarse.
- TraceLog: cuando el destino de registro Info correspondiente está habilitado, registra el método, la ruta, el código de estado, la dirección del extremo y la duración en microsegundos de cada solicitud.

## Protocolo de nivel de red y códigos de estado

### Encuadre de solicitud y respuesta

El método de solicitud está fijado en PUT; el cuerpo es una única CallLi codificada en icode:

- id_li: una lista de números de secuencia de llamada; los números de secuencia son únicos dentro del mismo lote.
- func_li: lista de ordinales de enum de función
- arg_li: lista de cargas de bytes codificadas en icode para los argumentos correspondientes

La respuesta devuelve HTTP 200, utilizando un encuadre explícito basado en longitud dentro de Transfer-Encoding: chunked de HTTP/1.1 o del flujo DATA de HTTP/2 y HTTP/3; el análisis es independiente de los límites de segmentación de la capa de transporte:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Dentro del mismo lote, diferentes call_id se devuelven en el orden real de finalización; un punto final de transmisión por flujo del lado del servidor emite múltiples tramas StreamItem consecutivas para el mismo call_id, seguidas de una trama StreamEnd o de error. Cuando call_id es 0, indica un error de encuadre a nivel de lote, como un fallo de decodificación, un desbordamiento de recuento o la superación del límite de tamaño.

### Definiciones de códigos de estado

La representación subyacente utiliza u8 para el estado de cada llamada individual; el marco reserva las siguientes semánticas:

- Ok: llamada unaria exitosa; la carga es el valor de retorno en bytes icode
- StreamItem: elemento de datos de transmisión por flujo individual; la carga es el tipo de elemento en bytes icode
- StreamEnd: la transmisión por flujo finalizó correctamente; la carga está vacía
- Err: error de la capa de negocio devuelto; la carga es el tipo de error del punto final en bytes icode
- Captcha: se requiere verificación humana; la carga es el dato de desafío captcha opcional
- NeedSignin: no hay sesión iniciada o la sesión ha expirado
- NoPermission: permisos insuficientes
- RateLimit: se ha activado el límite de velocidad
- MissFunc: el ordinal de función no se encuentra o ha sido descontinuado
- ArgsInvalid: fallo al decodificar el cuerpo de la solicitud, los argumentos de entrada o la cabecera de solicitud captcha.
- BatchLimit: el número de llamadas o el tamaño de la carga por lote superó el límite
- Internal: error interno del servidor inesperado
- MiddlewareErr: el middleware rechazó la solicitud o no pudo ejecutarse

### Mecanismo de reintento de Captcha

Cuando múltiples subllamadas concurrentes activan Captcha simultáneamente, el frontend no combina los diálogos de captcha; en su lugar, invoca de forma independiente la función asincrónica de captcha registrada por el usuario para cada call_id y luego reenvía una única solicitud PUT que porta la credencial base64url en el encabezado de solicitud HTTP `c` directamente al servidor.

## Generación de código y evolución incremental

### Escaneo y argumentos de la CLI

La herramienta CLI analiza los argumentos mediante clap_args y escanea los módulos y funciones públicos bajo un directorio de origen especificado:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Argumento posicional: ruta al directorio de origen de la API en Rust (que contiene mod.rs o lib.rs).
- --rs: Directorio de salida para los enums Rust generados, los enlaces de rutas y el despachador
- --js: Directorio de salida para los codificadores de frontend generados, las funciones de puntos de acceso y las declaraciones de tipos
- --runtime: Ruta de importación del runtime de frontend en el código generado; el valor predeterminado es ./_.js
- --icode-pkg: nombre del paquete de importación del runtime base de icode en el código generado; el valor predeterminado es @i18n.site/icode.
- --bigint-type: asocia un alias de tipo especificado al codificador BigInt (u64n o i64n); admite valores separados por comas o flags repetidos.

### Generación de enums estables incrementalmente y de structs de argumentos

Cada escaneo primero lee los archivos generados existentes y alinea la numeración por el nombre completo de la función; las funciones nuevas reciben el número secuencial siguiente, las funciones eliminadas conservan su número como marcador de posición en un comentario que nunca se reutiliza, y una función restaurada con el mismo nombre continúa usando su número original, garantizando la compatibilidad del protocolo entre versiones durante los lanzamientos progresivos y los reinicios en caliente:

```rust
// NO EDITAR , GENERADO POR hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Para los argumentos de las funciones de negocio (excluyendo los parámetros del framework), se aplican automáticamente las siguientes reglas:

- Cero argumentos de negocio: se envía directamente una carga vacía; no se genera ningún struct.
- Un único argumento de negocio que ya sea un struct personalizado: se reutiliza directamente ese struct.
- Los parámetros de entrada escalares, contenedores o enums de uno solo, así como las funciones de multiparámetro, sintetizan automáticamente un struct de entrada oculto en el archivo generado para transportar anotaciones de cola de metadatos de icode, lo que facilita añadir parámetros opcionales al final en un momento posterior sin romper la compatibilidad con clientes antiguos.
- Si una función de negocio acepta argumentos como &str o &[u8], la estructura de argumentos generada incluye automáticamente parámetros de vida útil y toma prestados datos del búfer de solicitud mediante decodificación sin copias; los parámetros Option consecutivos al final se anotan automáticamente con marcadores de valores predeterminados de icode.

### Seguimiento y validación de la accesibilidad de tipos

El escáner parte de los tipos de interfaz raíz expuestos por cada ruta y sigue su rastro a través de argumentos, valores de retorno, elementos StreamTx y errores de negocio para rastrear estructuras personalizadas, enumeraciones y alias de tipo referenciados en los distintos módulos y en todo el espacio de trabajo:

- Solo se generan los tipos que son realmente accesibles desde la interfaz; las estructuras de datos privadas internas no se exponen al frontend.
- Las estructuras genéricas se monomorfizan según los argumentos de tipo de cada interfaz; los alias de tipo se resuelven de forma transparente.
- Los atributos de omisión y de valor predeterminado constante a nivel de campo se sincronizan; si un valor predeterminado contiene una expresión compleja que no puede evaluarse durante el análisis estático, se informa de un error en la fase de escaneo.
- Para los tipos enteros que requieren una precisión completa de sesenta y cuatro bits, --bigint-type asigna un alias especificado al códec BigInt para evitar la pérdida de precisión causada por los números de punto flotante de doble precisión del navegador.
- Si un tipo personalizado accesible carece de la derivación Encode o Decode de icode, la fase de escaneo informa de un error con la ruta exacta del archivo.

### Estructura de los artefactos JS y propagación de comentarios

Siguiendo el estilo de compilación estática de [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), la generación de código para el frontend se implementa en Rust puro, sin depender de un entorno de ejecución anfitrión de Node o Bun:

- Las estructuras y las tuplas conservan su representación compacta como arrays posicionales; en tiempo de compilación, los combinadores nativos de uso repetido se extraen a los archivos compartidos _e.js y _d.js; los tipos con la misma firma de transmisión se reexportan automáticamente para su reutilización, lo que permite al empaquetador aplicar tree-shaking según sea necesario.
- Se genera un objeto de constantes de índices de campo sincronizado con cada estructura, compatible tanto con la desestructuración de arrays como con el acceso a campos por nombre mediante constantes de índice, sin sobrecarga por encapsulación en objetos.
- Las enumeraciones sin carga útil generan objetos de constantes enteras con nombre; las enumeraciones con carga útil generan uniones discriminadas de tuplas; las enumeraciones y estructuras de errores de negocio se vinculan automáticamente al decodificador de errores de la llamada correspondiente.
- Cada archivo de interfaz importa las primitivas básicas de invocación desde ./_.js, vinculando automáticamente el ID de función, el codificador de entrada, el decodificador de salida y el decodificador de errores.
- Además, genera de forma síncrona archivos de declaración .d.ts completos, utilizando tuplas con nombre de TypeScript para preservar todos los nombres de campo, los tipos constantes de índice de campo y las definiciones de variantes de enumeración.
- Extrae los comentarios de documentación del código fuente de Rust y los transmite automáticamente a las funciones, parámetros, estructuras, campos y variantes de enumeración en los archivos .js y .d.ts generados.

## Ergonomía del frontend

### Configuración en tiempo de ejecución

El entorno de ejecución del frontend ./_.js exporta State, StatusError y los siguientes hooks de configuración del entorno:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Establecer la dirección base de la API o el prefijo de ruta
setBase('/api')

// Opcional: ajustar el límite de lotes (por defecto: hasta 64 elementos y 256 KiB por lote).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Registrar la lógica asíncrona de la ventana emergente de CAPTCHA; cada activación la invoca por separado, sin fusionar
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Registrar un hook global para códigos de estado; el valor devuelto puede usarse para darse de baja.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Llamadas de negocio y agrupación automática

Las funciones de frontend generadas se comportan de forma idéntica a las funciones asíncronas habituales; el entorno de ejecución mantiene una cola de pendientes por ruta y permite pasar señales y encabezados mediante un parámetro opcional al final:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Las llamadas a la misma ruta dentro del mismo bucle de eventos se fusionan automáticamente en un único PUT mediante microtareas
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Los campos pueden accederse mediante desestructuración o constantes de índice de estructura, sin objetos envolventes adicionales
const [uid, name] = user
console.log(uid, name, user[User.name])

// Los errores de negocio fuertemente tipados se decodifican automáticamente y luego se lanzan
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Incorrect password')
  }
}

// Las devoluciones de streaming del lado del servidor devuelven un AsyncIterable y admiten la cancelación activa mediante AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Reglas de agrupación y envío directo:

- Las llamadas unarias en la misma ruta se encolan, y se programa una microtarea en el primer elemento para vaciar la cola de forma masiva; cuando el número de elementos en la cola o el tamaño en bytes codificados alcanza el límite, el lote se envía inmediatamente.
- Las llamadas de reintentos que incluyen el encabezado de captcha c, las cargas útiles excesivas que superan el umbral de bytes por lote único y las llamadas de transmisión del lado del servidor omiten automáticamente la cola de lotes y emiten solicitudes PUT independientes, evitando que una cancelación en el frontend de una solicitud de transmisión interrumpa accidentalmente llamadas cortas en el mismo lote.

## Almacenamiento en caché dinámico de certificados

Para escenarios TLS y QUIC con múltiples dominios, proporciona un contrato de carga de certificados y una caché sin bloqueos de un solo núcleo:

- Adaptación de almacenamiento desacoplada: hio_cert_trait::CertLoader no requiere una restricción Send, por lo que la capa subyacente puede mantener directamente un grupo de conexiones local al hilo; load acepta un SNI opcional (devuelve CertScope::Default cuando no hay SNI) y admite los ámbitos Exact y Wildcard.
- Coalescencia y expulsión concurrentes: hio_cert::CertStore se comparte mediante un Rc por núcleo; las cargas en frío concurrentes para el mismo dominio se coalescen en una única obtención ascendente con control de tiempo de espera; admite políticas de expulsión S3-FIFO y LRU, almacenamiento en caché negativo para resultados vacíos y errores, y limpieza periódica en segundo plano.
- Eliminación segura frente a la expiración: cuando se detecta un certificado caducado, se pasa a CertLoader::remove un ExpiredCert que contiene la huella SHA-256 del certificado hoja, lo que evita la eliminación accidental de un certificado recién emitido durante una renovación concurrente.
- Reutilización entre protocolos: el mismo CertStore genera y almacena en caché configuraciones de servidor TCP y QUIC mediante resolve_tcp y resolve_quic, según las listas ALPN configuradas, e implementa la interfaz SniResolve para su integración directa con el proceso de enlace TLS.

## Apagado controlado y reinicios sin interrupciones

### Señales de apagado y desvío de conexiones

El servidor supervisa las señales de interrupción y terminación mediante hio_signal::ShutdownFlag (Server::with_shutdown_flag o la fachada Server::with_ctrl_c):

- Al recibir la señal, deja de aceptar inmediatamente nuevas conexiones, activa y cierra las conexiones inactivas de larga duración; al mismo tiempo, envía tramas GOAWAY a las conexiones HTTP/2 y HTTP/3 activas para notificar a los clientes que realicen la migración.
- Espera a que las solicitudes en curso y los flujos activos finalicen de forma natural dentro del intervalo de drain_timeout; después, recupera de manera controlada las conexiones restantes y termina el proceso si se agota el tiempo.

### Reinicio en caliente en Linux e integración con systemd

Dirigido a una arquitectura de bucle de eventos independiente por núcleo en Linux, hio_restart y hio_quic_dcid trabajan conjuntamente para lograr un reinicio en caliente sin pérdida de paquetes:

- División de tráfico a nivel de kernel y migración de TCP: cada núcleo de trabajador escucha en el puerto mediante SO_REUSEPORT; en Linux, KernelRouter crea un mapa compartido y adjunta un BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Una vez que la nueva instancia está lista, la generación active_gen se conmuta para enrutar nuevas conexiones al nuevo proceso, mientras que net.ipv4.tcp_migrate_req migra las conexiones de handshake que aún no han sido recuperadas por accept.
- Enrutamiento QUIC basado en DCID: el servidor QUIC codifica la versión mágica, el número de generación y el ID del núcleo de trabajador en el identificador de conexión de destino DcidRoute. Durante la ventana de actualización, el programa eBPF enruta los paquetes de handshake de encabezado largo a la nueva generación y los paquetes de datos de encabezado corto que portan la generación antigua de vuelta al núcleo correspondiente del proceso anterior, el cual coopera emitiendo un GOAWAY de HTTP/3 para guiar la migración del cliente.
- Flujo de coordinación con systemd: la unidad de servicio utiliza el modo Type=notify; SdNotify informa a systemd de los estados Ready, Reloading y Stopping, y transfiere el descriptor de archivo del mapa BPF mediante un socket de dominio Unix antes de notificar a la instancia anterior que inicie el drenado.
- Alternativa para máquina de desarrollo y entorno restringido: en macOS o en entornos que carecen de los privilegios CAP_BPF / CAP_NET_ADMIN, el sistema degrada automáticamente a la transferencia del descriptor de archivo de escucha mediante un socket de dominio Unix SCM_RIGHTS (handoff_listener) y completa el drenado de conexiones en conjunto con GOAWAY.

## Construcción de este espacio de trabajo

Los crates dependen del tiempo de ejecución a través de un requisito `path` junto a una `version` de registro, por lo que una copia de [hio](https://atomgit.com/net3/hio) debe estar colocada junto a este repositorio. `cargo publish` elimina la ruta y mantiene el requisito de versión, de modo que la disposición local no modifica el lanzamiento.
