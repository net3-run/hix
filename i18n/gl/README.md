# hio_api

Un marco unificado de procesamento HTTP (HTTP/1.1, HTTP/2, HTTP/3), almacenamento en caché dinámico de certificados e procesamento por lotes con transmisión, construído sobre o tempo de execución asíncrono hio con datos locais por fío e o codificador binario columnar [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Todas as solicitudes RPC empregan uniformemente o método PUT; as entradas, as saídas e os erros de negocio codifícanse con icode. Unha única solicitude admite invocacións concurrentes multiplexadas e envíos por transmisión no lado do servidor, mentres que un enumerador incremental e un módulo de chamada para o navegador se xeran automaticamente mediante unha exploración baseada unicamente en convencións e sen macros.

## Obxectivos de deseño

- Servidor unificado multiprotocolo: HTTP/1.1 ofrécese de maneira predeterminada, mentres que TLS, HTTP/2 (con QUIC totalmente desenvolvido internamente) e HTTP/3 se activan baixo demanda mediante funcionalidades, expoñendo unha abstracción coherente de enrutamento e respostas por transmisión.
- Arquitectura sen bloqueos e con datos locais por fío: Herda o modelo de bucle de eventos exclusivo por núcleo de hio; as rutas críticas non introducen bloqueos entre núcleos, operacións atómicas nin empaquetamento mediante despacho dinámico, e a cadea de middleware monomorfízase no momento da compilación.
- Procesamento por lotes agrupado e transmisión multiplexada: Permite montar middleware independente nas rutas. As chamadas concurrentes á mesma ruta empaquétanse nunha única solicitude PUT; o servidor execútaas de forma concurrente e devolve as respostas segundo a orde de finalización mediante transmisión explícita delimitada por fotogramas, ademais de admitir envíos continuos desde o servidor para unha única chamada.
- Mecanismo de barreira de cabeceiras de escrita: o xerador de código examina as sinaturas das interfaces no momento da compilación en busca de SetCookie ou SetHeader e xera RpcHandler::writes_head. O servidor adía o envío das cabeceiras de resposta ata que se completen todas as chamadas de cabeceira de escrita, tras o cal fusiona as cabeceiras e retoma a saída por transmisión.
- Caché dinámico de certificados sen bloqueos e para un único núcleo: carga os certificados baixo demanda segundo o SNI e agrupa as solicitudes concurrentes; admite o uso compartido de certificados comodín e callbacks de expiración. A mesma instancia da caché emite as configuracións de servidor TCP e QUIC segundo ALPN.
- Xeración de código baseada unicamente en convencións e sen macros: emprega a análise da sintaxe de Rust para explorar o directorio de convencións e as funcións async públicas, mantendo de maneira incremental unha enumeración de funcións con identificadores nunca reutilizados e un despachador; ademais, xera baixo demanda módulos JS eliminables mediante tree-shaking e declaracións completas de tipos en liña con [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Conxuntado automático sen interrupcións e reintento de CAPTCHA: o tempo de execución do navegador agrupa automaticamente as microtarefas por ruta; as chamadas de transmisión no lado do servidor envíanse de forma independente e admiten a cancelación. Cando se activa un código de estado de CAPTCHA, as xanelas emerxentes non se fusionan: cada chamada reinténtase individualmente, coas credenciais devoltas mediante cabeceiras de solicitude.
- Reinicio sen interrupcións e peche elegante: integra un sinal ShutdownFlag para completar as operacións pendentes e proporciona un fluxo de reinicio en quente sen perda de paquetes en Linux, coordinado con systemd, que abrangue a migración TCP e o enrutamento QUIC a nivel de kernel baseado na codificación DCID.

## Estrutura dos módulos

Este espazo de traballo só contén a suite RPC de nivel superior:

- core (hio_api_core): O núcleo de procesamento por lotes mediante transmisión baseado en icode, que define a delimitación explícita de respostas, os códigos de estado State, o contexto de solicitude Ctx e o acceso a propiedades, a caché de extractores por lote, a barreira de cabeceira de escritura RpcHandler::writes_head e StreamTx.
- cookie (hio_api_cookie): Middleware de cookies de dispositivo e extractor de DeviceId; unha única i Cookie contén un identificador de lonxitude fixa e a data de emisión.
- captcha (hio_api_captcha): Extractor de credenciais para reintento de Captcha, que decodifica o base64url sen recheo da cabeceira c.
- gen (hio_api_gen / hio-api-gen): unha ferramenta CLI de análise da sintaxe de Rust e xeración de código que analiza os argumentos mediante clap_args e produce un enum Func incrementalmente estable, un despachador do lado do servidor, módulos de codificación para o frontend e declaracións de tipos.
- js: o tempo de execución do lado do navegador _.js, que proporciona unha cola de lotes autoconverxente baseada en microtarefas, análise de tramas de transmisión, reintento independente de CAPTCHA e ganchos para códigos de estado.

## Ergonomía do backend

### Definición de interfaces baseada unicamente en convencións e sen macros

Seguindo as convencións de directorio de [hpc](https://github.com/i18n-site/hpc), escánanse os submódulos públicos situados no directorio raíz, que corresponden a grupos de rutas; as funcións async públicas dun submódulo expóñense directamente como interfaces, sen necesidade de anotacións de macros procedementais nas funcións de negocio.

Por exemplo, a correspondencia de directorios é a seguinte:

- O pub mod pub_api de api/mod.rs expóñese como o módulo de enrutamento gen::pub_api
- pub async fn signin de api/auth.rs expóñese como unha interface dentro dese grupo.

Os parámetros clasifícanse automaticamente por tipo durante a análise sintáctica:

- As primitivas e manillares do framework, incluídos &Ctx, SetCookie, SetHeader e StreamTx, non se inclúen na lista de parámetros do frontend.
- Os extractores decláranse uniformemente mediante Ext, por exemplo, Ext(user): Ext<AuthUser>; os tipos de negocio empregan rutas completas, por exemplo, Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, extraídos automaticamente polo contexto do lado do servidor.
- Todos os parámetros restantes mapeanse aos argumentos da chamada do front-end segundo a orde de declaración, e todo o contido transmítese como icode.

Exemplo de función de negocio:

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

// Chamada unaria: omítase o segundo parámetro xenérico cando non se precise un tipo de erro personalizado.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Extractores personalizados e erros de negocio fortemente tipados.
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

// Interfaz de cabeceira de escritura: márcase como true en writes_head xerada cando a sinatura inclúe SetCookie ou SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Devolve un código de estado de CAPTCHA cun contido opcional de desafío.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Os erros de negocio convértense automaticamente en marcos de erro fortemente tipados mediante ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Envío por fluxo no lado do servidor: emítese entradas continuamente mediante StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Cando o cliente se desconecta, send devolve un erro; sáese inmediatamente e libérase a tarefa ascendente.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extractores e almacenamento en caché intra-lote

As chamadas concurrentes no mesmo lote comparten o contexto da solicitude Ctx. Unha vez que un extractor personalizado implementa Extract, almacénase en caché por TypeId no contexto local do fío dentro dese lote, evitando que múltiples subchamadas concurrentes consulten de maneira redundante o estado de inicio de sesión ou a base de datos.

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
      // Abortar directamente a subchamada actual cun código de estado do marco.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Barreira de Escritura de Cabeceras e Execución Concurrente

As cabeceras da resposta HTTP deben enviarse antes do primeiro fragmento do corpo; doutro xeito, o servidor xa non poderá emitir Set-Cookie.

O xerador de código produce RpcHandler::writes_head(&self, func_id: u32) -> bool a partir das sinaturas das funcións de negocio; o servidor cambia o modo de saída segundo o lote contea ou non chamadas de escritura de cabeceras:

- Para un lote normal sen interfaces de escritura de cabeceras, o middleware máis externo descarga as cabeceras da resposta HTTP inmediatamente despois de escribilas; as subinvocacións execútanse concurrentemente e devolven os fotogramas por orde de finalización.
- Cando o lote contén interfaces de escritura de cabeceras, todas as subinvocacións seguen iniciándose concurrentemente, pero a descarga das cabeceras da resposta HTTP aprázase ata que rematen todas as chamadas de escritura de cabeceras; os fotogramas das chamadas normais rematadas antes quedan almacenados nun búfer de memoria. Cando a última chamada de escritura de cabeceras remata ou sae antes de tempo, fusionanse e envíanse inmediatamente as cabeceras da resposta, bárrase o búfer e reanímase a saída por fluxo directo.

### Enrutamento, Middleware e Inicio

O enrutamento emprega unha montaxe xenérica baseada en cadeas e permite a coexistencia de rutas HTTP normais e rutas agrupadas de procesamento por lotes; todas as rutas e o middleware monomorfízanse en tempo de compilación, sen sobrecarga de despacho dinámico. As capas envólvense de dentro cara fóra segundo a orde de rexistro; as capas rexistradas posteriormente sitúanse no lado exterior e reciben primeiro as solicitudes.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Grupo público: montar o middleware de Cookie do identificador do dispositivo
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Grupo de autenticación: engadir opcionalmente middleware independente antes de fusionalo coa ruta principal
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Ruta HTTP normal.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Middleware externo compartido.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // As cookies de dispositivo cross-origin requiren que as credenciais estean activadas explicitamente
        .with_credential(true)
        // O cabeceiro de reintento de captcha require inclusión explícita na lista de permisos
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

O servidor subxacente hio_srv::Server proporciona puntos de entrada explícitos a nivel de controlador: Server::on(core, addr) e Server::with_listener(listener); cando a funcionalidade h3 está activada, with_alt_svc e serve_h3(app, h3_cfg) permiten servir HTTP/1.1, HTTP/2 e HTTP/3 simultaneamente no mesmo porto, compartindo a mesma enrutación, middleware e indicador de peche.

### Middleware e utilidades de solicitudes

Destilados de [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) e [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) en middleware e extractores locais do fío. As cookies de dispositivo son proporcionadas por `hio_api_cookie`, a middleware HTTP de uso xeral por `hio_srv_mw` e as credenciais de captcha por `hio_api_captcha`:

- CookieI: utiliza unha única cookie i cuxo valor é un identificador de dispositivo de dezaseis bytes máis unha data de emisión fixa de catro caracteres; cando falta ou está mal formada, xéranse bytes aleatorios e envíanse codificados en base64url, cos atributos HttpOnly, Secure, Path=/, Partitioned e un período de caducidade máximo de catrocentos días.
- Renovación automática: cando a data de emisión supera o intervalo de renovación predeterminado de ~12 días ou se atopa no futuro, emítese de novo a mesma cookie i cunha data de emisión actualizada; non se escribe ningún cabeceiro de resposta para as solicitudes realizadas dentro dese intervalo. Os proxies de bordo empregan os primeiros 22 caracteres como clave estable de enrutamento.
- Política de dominio: por defecto utilízase CookieDomain::AUTO_TLD, que extrae a etiqueta de sufixo público final do Host da solicitude (axustable mediante with_tld_level); tamén se admiten CookieDomain::fixed para un dominio fixo especificado e CookieDomain::HOST_ONLY para limitar o ámbito ao Host actual.
- RealIp: por defecto non se confía nos cabeceiros de proxy; despois de chamar a .trusted(), o enderezo real do cliente resólvese segundo a orde de prioridade CF-Connecting-IP, X-Real-IP, X-Forwarded-For, e recórrese ao enderezo da conexión peer cando ningún cabeceiro coincide ou a confianza non está activada.
- CaptchaToken: le a credencial de captcha codificada en base64url do cabeceiro de reintento c e inxértaa no contexto para a verificación da API.
- Cors: admite CorsOrigin::Any, CorsOrigin::Echo e CorsOrigin::Fixed; intercepta automaticamente as solicitudes preflight OPTIONS e devolve 204; por defecto, só se permite content-type, e o cabeceiro de captcha engádese mediante allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: valida o límite de lonxitude en bytes do corpo da solicitude na etapa de middleware e devolve 413 Payload Too Large cando se supera.
- TraceLog: cando está activado o obxectivo de rexistro Info correspondente, rexistra o método, a ruta, o código de estado, a dirección do par e a duración en microsegundos de cada solicitude.

## Protocolo Wire e códigos de estado

### Enquadramento de solicitudes e respostas

O método da solicitude está fixado en PUT; o corpo é unha única CallLi codificada en icode:

- id_li: unha lista de números de secuencia de chamadas; os números de secuencia son únicos dentro do mesmo lote.
- func_li: Lista de ordinais de enumeración de funcións
- arg_li: Lista de cargas en bytes codificadas en icode para os argumentos correspondentes

A resposta devolve HTTP 200, empregando un enquadramento explícito baseado na lonxitude dentro de HTTP/1.1 Transfer-Encoding: chunked ou do fluxo DATA de HTTP/2 e HTTP/3; a análise é independente dos límites de segmentación da capa de transporte:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Dentro do mesmo lote, os distintos call_ids escríbense de volta na orde real de finalización; un punto final de transmisión no lado do servidor emite varios fotogramas StreamItem consecutivos para o mesmo call_id, seguidos dun fotograma StreamEnd ou dun fotograma de erro. Cando call_id é 0, indica un erro de enquadramento a nivel de lote, como un fallo de descodificación, un desbordamento do recuento ou un exceso do límite de tamaño.

### Definicións dos códigos de estado

A representación subxacente emprega u8 para o estado individual de cada chamada; o marco reserva as seguintes semánticas:

- Ok: A chamada unaria tivo éxito; a carga útil son os bytes icode do valor de retorno
- StreamItem: Un único elemento de datos en transmisión; a carga útil son os bytes icode do tipo de elemento
- StreamEnd: A transmisión completouse normalmente; a carga útil está baleira
- Err: Devolveuse un erro da capa de negocio; a carga útil son os bytes icode do tipo de erro do punto final
- Captcha: Requírese verificación humana; a carga útil son datos opcionais do desafío de captcha
- NeedSignin: Non se iniciou sesión ou a sesión expirou
- NoPermission: Permisos insuficientes
- RateLimit: Actívase o límite de taxa
- MissFunc: Non se atopou o ordinal da función ou foi retirada
- ArgsInvalid: fallo ao descodificar o corpo da solicitude, os argumentos de entrada ou o cabeceiro de captcha da solicitude.
- BatchLimit: O número de chamadas ou o tamaño da carga útil por lote superou o límite
- Internal: Erro interno inesperado do servidor
- MiddlewareErr: O middleware rexeitou ou non puido executar a operación

### Mecanismo de reintento de Captcha

Cando varias subchamadas simultáneas activan Captcha ao mesmo tempo, o frontend non fusiona as solicitudes de Captcha; en lugar diso, invoca de maneira independente a función asíncrona de Captcha rexistrada polo usuario para cada call_id e, a continuación, reenvía unha única solicitude PUT que transporta a credencial base64url no cabeceiro HTTP `c` directamente ao servidor.

## Xeración de código e evolución incremental

### Escaneo e argumentos da CLI

A ferramenta CLI analiza os argumentos mediante clap_args e escanea os módulos e as funcións públicos situados nun directorio de código fonte especificado:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Argumento posicional: ruta do directorio de código fonte da API de Rust (que conteña mod.rs ou lib.rs).
- --rs: Directorio de saída para os enumerados, as vinculacións de rutas e o despachante xerados en Rust
- --js: Directorio de saída para os codificadores do frontend, as funcións de punto final e as declaracións de tipos xerados
- --runtime: Ruta de importación do runtime do frontend no código xerado; o valor predeterminado é ./_.js
- --icode-pkg: nome do paquete de importación do runtime base de icode no código xerado; o valor predeterminado é @i18n.site/icode.
- --bigint-type: asocia un alias de tipo especificado ao codificador BigInt (u64n ou i64n); admite valores separados por comas ou bandeiras repetidas.

### Xeración de enumerados incrementalmente estables e de estruturas de argumentos

Cada escaneo le primeiro os ficheiros xerados existentes e axusta a numeración segundo o nome completo da función; as funcións novas reciben o seguinte número secuencial, as funcións eliminadas conservan o seu número como marcador de posición nun comentario que nunca se reutiliza, e unha función restaurada co mesmo nome continúa usando o seu número orixinal, o que garante a compatibilidade do protocolo entre versións durante as publicacións graduais e os reinicios en quente:

```rust
// NON MODIFICAR , XERADO POR hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Para os argumentos das funcións de negocio (agás os parámetros do framework), aplícanse automaticamente as seguintes regras:

- Cero argumentos de negocio: envía directamente unha carga útil baleira; non se xera ningunha estrutura.
- Un único argumento de negocio que xa sexa unha estrutura personalizada: reutilízase directamente esa estrutura.
- Os parámetros de entrada escalares, de contedor ou de enumerado individuais, así como as funcións con varios parámetros, sintetizan automaticamente unha estrutura de entrada oculta no ficheiro xerado para transportar as anotacións posteriores dos metadatos de icode, o que permite engadir facilmente parámetros opcionais ao final máis adiante sen romper a compatibilidade cos clientes antigos.
- Se unha función de negocio acepta argumentos como &str ou &[u8], a estrutura de argumentos xerada transporta automaticamente parámetros de tempo de vida e toma prestado do búfer de solicitude con descodificación sen copia; os parámetros Option consecutivos de final anótanse automaticamente con marcadores de valor predeterminado de icode.

### Seguimento e validación da alcanzabilidade de tipos

O escáner parte dos tipos de interface raíz expostos por cada ruta e rastreia cara abaixo a través dos argumentos, valores de retorno, elementos de StreamTx e erros de negocio para rastrear estruturas personalizadas, enumeracións e alias de tipos referenciados entre módulos e o espazo de traballo:

- Só se xeran os tipos realmente alcanzables desde a interface; as estruturas de datos privadas internas non se exponen ao frontend.
- As estruturas xénericas monomorfízanse segundo os argumentos de tipo da interface; os alias de tipos resólvense de forma transparente.
- Os atributos de omisión e valor predeterminado const a nivel de campo sincronízanse; se un valor predeterminado contén unha expresión complexa que non se pode avaliar no lado estático, iníciase un erro en tempo de escaneo.
- Para tipos enteros que requiren precisión completa de sesenta e catro bits, --bigint-type mapea un alias especificado ao codificador BigInt para evitar perda de precisión por flotantes de dobre precisión do navegador.
- Se un tipo personalizado alcanzable carece do derive icode Encode ou Decode, a fase de escaneo informa dun erro coa ruta de ficheiro exacta.

### Estrutura do artefacto JS e pasaxe de comentarios

Seguindo o estilo de compilación estática de [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), a xeración de código de frontend implímase en Rust puro sen dependencia dun runtime Node ou Bun de hóspede:

- As estruturas e tuplas manteñen a súa representación compacta en arrays posicionais; en tempo de compilación, os combinadores nativos empregados repetidamente extraense a ficheiros compartidos _e.js e _d.js; os tipos con sinatura de cable idéntica reexportan se automaticamente para reutilización, permitindo o tree-shaking do empacetador segundo a demanda.
- Xérase un obxecto de constantes de índice de campo sincronizado con cada estrutura, que admite tanto a destruturización de arrays como o acceso a campos por nome mediante constantes de índice, sen sobrecarga de envoltura de obxectos.
- As enumeracións sen carga xeran obxectos de constantes enteras nomeadas; as enumeracións con carga xeran unións de tuplas discriminadas; as enumeracións e estruturas de erros de negocio liganse automaticamente ao descodificador de erros da chamada correspondente.
- Cada ficheiro de interface importa as primitivas básicas de invocación desde ./_.js, ligando automaticamente o ID da función, o codificador de entrada, o descodificador de saída e o descodificador de erros.
- Tamén xera de forma síncrona ficheiros de declaración .d.ts completos, empregando tuplas nomeadas de TypeScript para preservar todos os nomes dos campos, os tipos constantes de índice de campo e as definicións das variantes dos enumerados.
- Extrae os comentarios de documentación do código fonte de Rust e transmíteos automaticamente ás funcións, parámetros, estruturas, campos e variantes de enumerados dos ficheiros .js e .d.ts xerados.

## Ergonomía do frontend

### Configuración en tempo de execución

O tempo de execución do frontend ./_.js exporta State, StatusError e os seguintes ganchos de configuración do entorno:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Establece o enderezo base da API ou o prefixo da ruta
setBase('/api')

// Opcional: axusta o límite de lotes (predeterminado: ata 64 elementos e 256 KiB por lote).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Rexistra a lóxica asíncrona da xanela emerxente de CAPTCHA; cada activación invócaa por separado sen fusionar
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Rexistra un gancho global para códigos de estado; o valor devolto pode empregarse para darse de baixa.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Chamadas de negocio e agrupación automática en lotes

As funcións de frontend xeradas compórtanse exactamente igual que as funcións asíncronas habituais; o tempo de execución mantén unha cola de pendentes por ruta e permite pasar signal e headers mediante un parámetro opcional final:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// As chamadas á mesma ruta dentro do mesmo bucle de eventos fúndense automaticamente nunha única operación PUT mediante microtarefas
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Os campos poden accederse mediante desestruturación ou constantes de índice de estrutura, sen obxectos envoltorios adicionais
const [uid, name] = user
console.log(uid, name, user[User.name])

// Os erros de negocio fortemente tipados descódificanse automaticamente e despois lánzanse
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Incorrect password')
  }
}

// As respostas de transmisión do lado do servidor devolven un AsyncIterable e admiten a cancelación activa mediante AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Regras de agrupación en lotes e envío directo:

- As chamadas unarias na mesma ruta enrúlanse na cola, e prográmase unha microtarefa no primeiro elemento para vaciar a cola en bloque; cando o número de elementos da cola ou a contaxe de bytes codificados alcanza o límite, o lote envíase de inmediato.
- As chamadas de reintento que inclúen o encabezado c de captcha, as cargas útiles excesivas que superan o límite de bytes dun único lote e as chamadas de transmisión no lado do servidor evitan automaticamente a cola de lotes e emiten solicitudes PUT independentes, impedindo que a cancelación dunha solicitude de transmisión desde o frontend interrompa inadvertidamente chamadas curtas no mesmo lote.

## Almacén dinámico de certificados

Para escenarios TLS e QUIC con múltiples dominios, proporciona un contrato de carga de certificados e un almacén sen bloqueos dun único núcleo:

- Adaptación desacoplada do almacenamento: hio_cert_trait::CertLoader non require unha restrición Send, polo que a capa subxacente pode manter directamente un conxunto de conexións local por fío; load acepta un SNI opcional (devolve CertScope::Default cando non hai SNI) e admite os ámbitos Exact e Wildcard.
- Fusión e expulsión concurrentes: hio_cert::CertStore compártese mediante un Rc por núcleo; as cargas en frío concurrentes para o mesmo dominio fúndense nunha única obtención ascendente con control de tempo de espera; admite as políticas de expulsión S3-FIFO e LRU, o almacenamento en caché negativo para resultados baleiros e erros, e unha limpeza periódica en segundo plano.
- Eliminación segura fronte á expiración: cando se detecta un certificado caducado, pásase a CertLoader::remove un ExpiredCert que contén a pegada SHA-256 do certificado folla, evitando a eliminación accidental dun certificado recentemente emitido durante unha renovación concurrente.
- Reutilización entre protocolos: o mesmo CertStore xera e almacena en caché as configuracións de servidor TCP e QUIC mediante resolve_tcp e resolve_quic, segundo as listas ALPN configuradas, e implementa a interface SniResolve para a integración directa co proceso de manllevo TLS.

## Apagado controlado e reinicios sen interrupcións

### Sinais de apagado e liberación de conexións

O servidor supervisa os sinais de interrupción e terminación mediante hio_signal::ShutdownFlag (Server::with_shutdown_flag ou a fachada Server::with_ctrl_c):

- Ao recibir o sinal, deixa de aceptar conexións novas de inmediato, esperta e pecha as conexións longas inactivas; ao mesmo tempo, envía fotogramas GOAWAY ás conexións HTTP/2 e HTTP/3 activas para notificar aos clientes que migren.
- Aguarda a que as solicitudes en curso e os fluxos activos rematen de forma natural dentro do intervalo de drain_timeout; despois, recupera de maneira controlada as conexións restantes e termina o proceso se se esgota o tempo.

### Reinicio en quente en Linux e integración con systemd

Dirixido a unha arquitectura Linux con bucles de eventos independentes por núcleo, hio_restart e hio_quic_dcid colaboran para lograr un reinicio en quente sen perda de paquetes:

- División do tráfico a nivel de kernel e migración de TCP: cada núcleo de traballo escoita no porto mediante SO_REUSEPORT; en Linux, KernelRouter crea un mapa compartido e engade un BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Unha vez que a nova instancia está lista, a xeración active_gen cámbiase para enrutar as novas conexións ao novo proceso, mentres que net.ipv4.tcp_migrate_req migra as conexións de aperta de man aínda non obtidas mediante accept.
- Enrutamento QUIC baseado en DCID: o servidor QUIC codifica a versión máxica, o número de xeración e o ID do núcleo de traballo no identificador de conexión de destino DcidRoute. Durante a xanela de actualización, o programa eBPF enruta os paquetes de aperta de man de cabeceira longa á nova xeración e os paquetes de datos de cabeceira curta que levan a xeración antiga de volta ao núcleo correspondente do proceso vello, o cal coopera emitindo HTTP/3 GOAWAY para guiar a migración do cliente.
- Fluxo de coordinación de systemd: a unidade de servizo utiliza o modo Type=notify; SdNotify comunica os estados Ready, Reloading e Stopping a systemd e transmite o descritor de ficheiro do mapa BPF mediante un socket de dominio Unix antes de notificar á instancia vella para que esgote as conexións.
- Alternativa para máquinas de desenvolvemento e entornos restrinxidos: en macOS ou en entornos sen os privilexios CAP_BPF / CAP_NET_ADMIN, o sistema degrada automaticamente para transmitir o descritor de ficheiro de escucha mediante un socket de dominio Unix SCM_RIGHTS (handoff_listener) e completa o esgotamento das conexións en conxunto con GOAWAY.

## Construción deste espazo de traballo

Os crates dependen do tempo de execución mediante un requisito `path` xunto cunha `version` de rexistro, polo que unha copia de [hio](https://atomgit.com/net3/hio) debe situarse ao lado deste repositorio. `cargo publish` elimina a ruta e mantén o requisito de versión, de modo que a estrutura local non modifica o lanzamento.
