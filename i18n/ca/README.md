# hio_api

Un marc unificat per a HTTP (HTTP/1.1, HTTP/2, HTTP/3), memòria cau dinàmica de certificats i processament per lots en flux, construït sobre el temps d'execució asincrònic local a fils d'hio i el codificador binari columnar [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Totes les sol·licituds RPC utilitzen uniformament el mètode PUT; les entrades, les sortides i els errors de negoci s'codifiquen tots amb icode. Una única sol·licitud admet invocations concurrents multiplexades i enviaments en flux des del servidor, i una enumeració incremental i un mòdul de crides des del navegador es generen automàticament mitjançant un escaneig basat exclusivament en convencions i sense macros.

## Objectius de disseny

- Servidor unificat multiprotocol: HTTP/1.1 es proporciona per defecte, mentre que TLS, HTTP/2 (QUIC desenvolupat íntegrament internament) i HTTP/3 s'activen sota demanda mitjançant funcions, i ofereixen una abstracció coherent de rutes i respostes en flux.
- Arquitectura sense bloquejos i local a fils: hereta el model d'hio d'un bucle d'esdeveniments exclusiu per nucli; els camins crítics no incorporen bloquejos entre nuclis, operacions atòmiques ni empaquetat mitjançant despatx dinàmic, i la cadena de programari intermediari es monomorfitza en temps de compilació.
- Processament per lots agrupat i flux multiplexat: permet muntar programari intermediari independent en les rutes. Les crides concurrents a la mateixa ruta s'agrupen en una única sol·licitud PUT; el servidor les executa concurrentment i retorna els resultats per ordre de finalització mitjançant un flux explícitament delimitat per fotogrames, alhora que admet enviaments continus des del servidor per a una única crida.
- Mecanisme de barrera d'escriptura inicial: el generador de codi escaneja en temps de compilació les signatures de les interfícies en cerca de SetCookie o SetHeader i genera RpcHandler::writes_head. El servidor ajorna l'enviament dels encapçalaments de resposta fins que es completen totes les crides d'escriptura inicial, i després fusiona els encapçalaments i reprèn la sortida en flux.
- Memòria cau de certificats dinàmica sense bloquejos i d'un únic nucli: es carrega sota demanda segons el SNI i aglutina les sol·licituds concurrents; admet el compartiment de certificats comodí i callbacks d'expiració. La mateixa instància de memòria cau genera respectivament les configuracions de servidor per a TCP i QUIC segons l'ALPN.
- Generació de codi basada exclusivament en convencions i sense macros: utilitza l'analitzador sintàctic de Rust per escanejar el directori de convencions i les funcions async públiques, manté incrementalment una enumeració de funcions amb identificadors que no es reutilitzen mai i un despatxador, i genera sota demanda mòduls JS eliminables per poda d'arbre i declaracions completes de tipus alineades amb [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Processament per lots automàtic i transparent i reintent de CAPTCHA: el temps d'execució del navegador agrupa automàticament les microtarefes per ruta; les trucades de transmissió del servidor s'envien de manera independent i admeten la cancel·lació. Quan es desencadena un codi d'estat de CAPTCHA, les finestres emergents no es fusionen—cada trucada es reintenta individualment, amb les credencials retornades mitjançant els encapçalaments de la sol·licitud.
- Reinici sense interrupcions i tancament elegant: integra un senyal ShutdownFlag per al desguàs i proporciona un flux de reinici en calent sense pèrdua de paquets a Linux, en coordinació amb systemd, que abasta la migració TCP i l'encaminament QUIC a nivell de nucli basat en la codificació DCID.

## Distribució dels mòduls

Aquest espai de treball només conté el paquet RPC de nivell superior:

- core (hio_api_core): el nucli de processament per lots en transmissió basat en icode, que defineix el marcatge explícit de les respostes, els codis d'estat State, el context de sol·licitud Ctx i l'accés a propietats, la memòria cau d'extractors per lot, la barrera d'escriptura writes_head de RpcHandler i StreamTx.
- cookie (hio_api_cookie): middleware de galetes de dispositiu i extractor de DeviceId; una única galeta i conté un identificador de longitud fixa i la data d'emissió.
- captcha (hio_api_captcha): extractor de credencials per al reintent de CAPTCHA, que descodifica la base64url sense farciment de l'encapçalament c.
- gen (hio_api_gen / hio-api-gen): una eina CLI d'escaneig de sintaxi Rust i generació de codi que analitza els arguments mitjançant clap_args i produeix un enum Func incrementalment estable, un distribuïdor del servidor, mòduls de codificació per al frontend i declaracions de tipus.
- js: el temps d'execució del navegador _.js, que proporciona una cua de lots amb coalescència automàtica basada en microtarefes, anàlisi de trames en transmissió, reintent independent de CAPTCHA i ganchos per a codis d'estat.

## Ergonomia del backend

### Definició d'interfícies basada exclusivament en convencions i sense macros

Seguint les convencions de directori de [hpc](https://github.com/i18n-site/hpc), es recorren els submòduls públics de l'arrel, que corresponen a grups de rutes; les funcions async públiques d'un submòdul s'exposen directament com a interfícies, sense necessitat d'afegir-hi anotacions de macros procedimentals a les funcions de negoci.

Per exemple, el mapeig de directoris és el següent:

- El pub mod pub_api d'api/mod.rs s'exposa com el mòdul d'encaminament gen::pub_api
- pub async fn signin d'api/auth.rs s'exposa com una interfície dins d'aquest grup.

Els paràmetres es classifiquen automàticament per tipus durant l'anàlisi sintàctica:

- Les primitives i les manetes del marc, inclosos &Ctx, SetCookie, SetHeader i StreamTx, no s'inclouen a la llista de paràmetres del frontend.
- Els extractors es declaren uniformement mitjançant Ext, per exemple Ext(user): Ext<AuthUser>; els tipus de negoci utilitzen camins complets, per exemple Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, i són extrets automàticament pel context del costat del servidor.
- Tots els paràmetres restants es mapegen als arguments de la crida al front-end en l'ordre de declaració, i tota la càrrega útil es transmet com a icode.

Exemple de funció de negoci:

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

// Crida unària: ometeu el segon paràmetre genèric quan no calgui cap tipus d'error personalitzat.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Extractors personalitzats i errors de negoci fortament tipats.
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

// Interfície d'escriptura d'encapçalament: es marca com a true en l'escriptura d'encapçalaments generada quan la signatura inclou SetCookie o SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Retorna un codi d'estat de CAPTCHA amb una càrrega útil opcional de repte.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Els errors de negoci es converteixen automàticament en trames d'error fortament tipades mitjançant ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Enviament en flux pel costat del servidor: emet entrades contínuament mitjançant StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Quan el client es desconnecta, send retorna un error; surt immediatament i allibera la tasca amunt.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extractors i emmagatzematge en memòria cau intra-lot

Les crides simultànies dins del mateix lot comparteixen el context de la sol·licitud Ctx. Un cop un extractor personalitzat implementa Extract, queda emmagatzemat per TypeId en el context local del fil dins d'aquell lot, cosa que evita que múltiples subcrides simultànies consultin redundantment l'estat d'inici de sessió o la base de dades.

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
      // Avorta la subtrucada actuala directament amb un còdi d'estat del framework.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Barrera Write-Header i execució concurrent

Les capçaleres de resposta HTTP s'han d'enviar abans del primer tros del cos; altrament, el servidor ja no pot emetre Set-Cookie.

El generador de codi produeix RpcHandler::writes_head(&self, func_id: u32) -> bool basat en les signadures de les funcions de negoci; el servidor canvia el mode de sortida segons si el lot conté trucades write-head:

- Per a un lot normal sense interfícies write-head, el middleware més extern buida les capçaleres de resposta HTTP immediatament després d'escriur-les; les subtrucades s'executen en paral·lel i tornen a escriure els trams en ordre de completament.
- Quan el lot conté interfícies write-head, totes les subtrucades s'inicien encara en paral·lel, però la buidada de les capçaleres de resposta HTTP s'ajorna fins que totes les trucades write-head s'han completat; els trams de les trucades normals acabades abans es retenen en un tampons de memòria. Quan l'última trucada write-head s'acaba o surt aviat, les capçaleres de resposta es fusionen i s'envien immediatament, el tampons es buida, i la sortida en flux directe reprèn.

### Enrutat, Middleware i Inici

L'enrutat utilitza muntatge genèric basat en cadenes, admetent la coexistència de rutes HTTP planes i rutes de tractament per lots agrupats; totes les rutes i els middleware es monomorfitzen en temps de compilació, sense sobrecàrrega de dispatch dinàmic. Les capes s'embolcallen de dins cap a fora en l'ordre de registre; les capes registrades més tard es troben al costat extern i reben les peticions primer.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Grup públic: munta el middleware de Cookie d'identificador de dispositiu
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Grup d'autenticació: adjunta opcionalment middleware independent abans de fusionar-lo a la ruta principal
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Ruta HTTP regular.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Middleware extern compartit.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Les galetes de dispositiu entre orígens requereixen que s'habilitin explícitament les credencials
        .with_credential(true)
        // L'encapçalament de reintent de captcha requereix una llista explícita d'admissió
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

El servidor subjacent hio_srv::Server proporciona punts d'entrada explícits per al controlador: Server::on(core, addr) i Server::with_listener(listener); quan s'activa la funcionalitat h3, with_alt_svc i serve_h3(app, h3_cfg) permeten servir HTTP/1.1, HTTP/2 i HTTP/3 simultàniament al mateix port, compartint el mateix encaminament, les mateixes capes intermèdies i el mateix indicador d'apagada.

### Capes intermèdies i utilitats de sol·licitud

Destil·lats de [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) i [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) en capes intermèdies i extractors locals al fil. Les galetes de dispositiu les proporciona `hio_api_cookie`, les capes intermèdies HTTP d'ús general les proporciona `hio_srv_mw` i les credencials de captcha les proporciona `hio_api_captcha`:

- CookieI: utilitza una única galeta i el valor de la qual és un identificador de dispositiu de setze bytes més una data d'emissió fixa de quatre caràcters; quan falta o està mal formada, es generen bytes aleatoris i es lliuren codificats en base64url, amb els atributs HttpOnly, Secure, Path=/, Partitioned i un període de caducitat màxim de quatre-cents dies.
- Renovació automàtica: quan la data d'emissió supera l'interval de renovació predeterminat d'uns 12 dies o es troba en el futur, es torna a emetre la mateixa galeta i amb una data d'emissió actualitzada; no s'escriu cap encapçalament de resposta per a les sol·licituds realitzades dins d'aquest interval. Els proxies de límit utilitzen els primers 22 caràcters com a clau d'encaminament estable.
- Política de domini: per defecte utilitza CookieDomain::AUTO_TLD, que extreu l'etiqueta del sufix públic final de l'Host de la sol·licitud (ajustable mitjançant with_tld_level); també s'admeten CookieDomain::fixed per a un domini fix especificat i CookieDomain::HOST_ONLY per limitar l'abast a l'Host actual.
- RealIp: per defecte, no es confia en els encapçalaments de proxy; després de cridar .trusted(), l'adreça real del client es resol segons l'ordre de prioritat CF-Connecting-IP, X-Real-IP, X-Forwarded-For, i es recorre a l'adreça de connexió del par quan cap encapçalament no coincideix o la confiança no està habilitada.
- CaptchaToken: llegeix la credencial de captcha codificada en base64url de l'encapçalament de reintent c i la injecta en el context per a la verificació de l'API.
- Cors: admet CorsOrigin::Any, CorsOrigin::Echo i CorsOrigin::Fixed; intercepta automàticament les sol·licituds prèvies OPTIONS i retorna 204; per defecte només es permet content-type, i l'encapçalament de captcha s'afegeix mitjançant allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: valida el límit de longitud en bytes del cos de la sol·licitud durant la fase de middleware i retorna 413 Payload Too Large quan se supera.
- TraceLog: quan està habilitat el correspondent objectiu de registre Info, registra el mètode, la ruta, el codi d'estat, l'adreça del par i la durada en microsegons de cada sol·licitud.

## Protocol Wire i codis d'estat

### Marcatge de sol·licituds i respostes

El mètode de la sol·licitud està fixat a PUT; el cos és una única CallLi codificada amb icode:

- id_li: una llista de números de seqüència de crides; els números de seqüència són únics dins del mateix lot.
- func_li: Llista d'ordinals d'enumeració de funcions
- arg_li: Llista de càrregues en bytes codificades amb icode per als arguments corresponents

La resposta retorna HTTP 200 mitjançant un marcatge explícit basat en la longitud dins de HTTP/1.1 Transfer-Encoding: chunked o del flux de dades de HTTP/2 i HTTP/3; l'analitzat és independent dels límits de segmentació de la capa de transport:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Dins del mateix lot, els diferents call_id es reescriuen segons l'ordre real de finalització; un punt final d'emissió en sèrie al servidor emet diversos fotogrames StreamItem consecutius per al mateix call_id, seguits d'un fotograma StreamEnd o d'un error. Quan call_id és 0, indica un error de marcatge a nivell de lot, com ara un error de descodificació, un desbordament del recompte o un límit de mida superat.

### Definicions dels codis d'estat

La representació subjacent utilitza u8 per a l'estat de cada crida; el marc reserva les semàntiques següents:

- Ok: La crida unària ha tingut èxit; la càrrega útil conté els bytes icode del valor retornat
- StreamItem: Element de dades en sèrie únic; la càrrega útil conté els bytes icode del tipus d'element
- StreamEnd: L'emissió en sèrie s'ha completat normalment; la càrrega útil està buida
- Err: S'ha retornat un error de capa de negoci; la càrrega útil conté els bytes icode del tipus d'error del punt final
- Captcha: Es requereix verificació humana; la càrrega útil conté opcionalment dades del repte de captcha
- NeedSignin: No s'ha iniciat sessió o la sessió ha caducat
- NoPermission: Permisos insuficients
- RateLimit: S'ha activat el límit de velocitat
- MissFunc: No s'ha trobat l'ordinal de la funció o ha estat retirat
- ArgsInvalid: error en descodificar el cos de la sol·licitud, els arguments d'entrada o l'encapçalament de sol·licitud de captcha.
- BatchLimit: El nombre de crides o la mida de la càrrega útil per lot ha superat el límit
- Internal: Error intern inesperat del servidor
- MiddlewareErr: El middleware ha rebutjat o no ha pogut executar l'operació

### Mecanisme de reintentativa del Captcha

Quan múltiples subtrucades simultànies activen el Captcha alhora, el frontend no fusiona els avisos de captcha; en canvi, invoca independentment la funció asíncrona de captcha registrada per l'usuari per a cada call_id i, a continuació, torna a enviar una única sol·licitud PUT que transporta les credencials en base64url a l'encapçalament `c` de la sol·licitud HTTP, directament al servidor.

## Generació de codi i evolució incremental

### Escaneig i arguments de la CLI

L'eina CLI analitza els arguments mitjançant clap_args i escaneja els mòduls i les funcions públics d'un directori d'origen especificat:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Argument posicional: camí del directori d'origen de l'API de Rust (que conté mod.rs o lib.rs).
- --rs: Directori de sortida per als enumerats, les vinculacions de rutes i el distribuïdor generats en Rust
- --js: Directori de sortida per als codificadors del frontend, les funcions de punt final i les declaracions de tipus generats
- --runtime: Camí d'importació del temps d'execució del frontend en el codi generat; per defecte, ./_.js
- --icode-pkg: nom del paquet d'importació del temps d'execució base d'icode en el codi generat; per defecte, @i18n.site/icode.
- --bigint-type: associa un alias de tipus especificat al codificador BigInt (u64n o i64n); admet valors separats per comes o banderes repetides.

### Generació incremental d'enumerats estables i d'estructures d'arguments

Cada escaneig llegeix primer els fitxers generats existents i alinea la numeració segons el nom complet de la funció; les funcions noves reben el número seqüencial següent, les funcions eliminades conserven el seu número com a marcador de posició en un comentari que mai no es reutilitza, i una funció restaurada amb el mateix nom continua utilitzant el seu número original, cosa que garanteix la compatibilitat del protocol entre versions durant els desplegaments grisos i els reinicis ràpids:

```rust
// NO EDITEU , GENERAT PER hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Per als arguments de funcions de negoci (excloent els paràmetres del marc), s'apliquen automàticament les regles següents:

- Cap argument de negoci: enviar directament una càrrega útil buida; no es genera cap estructura.
- Un únic argument de negoci que ja sigui una estructura personalitzada: reutilitzar directament aquesta estructura.
- Els paràmetres d'entrada únics escalars, de contenidor o d'enumerat, així com les funcions amb múltiples paràmetres, sintetitzen automàticament una estructura d'entrada oculta en el fitxer generat per transportar les anotacions posteriors de metadades d'icode, cosa que facilita afegir posteriorment paràmetres opcionals al final sense trencar la compatibilitat amb clients antics.
- Si una funció de negoci accepta arguments com a &str o &[u8], l'estructura d'arguments generada porta automàticament paràmetres de vida i pren del búfer de sol·licitud mitjançant una descodificació sense còpies; els paràmetres Option consecutius al final s'annoten automàticament amb marcadors de valor predeterminat icode.

### Seguiment i validació de l'accessibilitat de tipus

L'escàner parteix dels tipus d'interfície arrel exposats per cada ruta i rastreja cap avall a través dels arguments, els valors de retorn, els elements de StreamTx i els errors de negoci per seguir les estructures personalitzades, les enumeracions i els àlies de tipus referenciats en diversos mòduls i a l'espai de treball:

- Només es generen els tipus realment accessibles des de la interfície; les estructures de dades privades internes no s'exposen al frontend.
- Les estructures genèriques es monomorfitzen segons els arguments de tipus de la interfície; els àlies de tipus es resolen de manera transparent.
- Els atributs d'omissió i predeterminat const a nivell de camp es sincronitzen; si un valor predeterminat conté una expressió complexa que no es pot avaluació en el costat estàtic, es reporta un error en temps d'escaneig.
- Per als tipus enteros que requereixen precisió completa de seixanta-quatre bits, --bigint-type associa un àlies especificat al codific/descodific BigInt per evitar la pèrdua de precisió dels decimals de doble precisió dels navegadors.
- Si un tipus personalitzat accessible no disposa del derivat icode Encode o Decode, la fase d'escaneig reporta un error amb la ruta exacta del fitxer.

### Estructura dels artefactes JS i transmissió de comentaris

Seguint l'estil de compilació estàtica de [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), la generació de codi frontend s'implementa en Rust pur, sense dependència d'un temps d'execució Node o Bun amfitrió:

- Les estructures i les tuples conserven la seva representació compacta d'arrays posicionals; en temps de compilació, els combinadors natius reutilitzats repetidament s'extreuen en els fitxers compartits _e.js i _d.js; els tipus amb la mateixa signatura de sèrie es reexporten automàticament per reutilitzar-los, permetent que l'empaquetador apliqui tree-shaking segons calgui.
- Per a cada estructura es genera un objecte constant d'índexs de camps, que suporta tant el desestructurat d'arrays com l'accés als camps per nom mitjançant constants d'índex, sense cap sobrecàrrega d'envoltament d'objectes.
- Els enums sense càrrega generen objectes constants amb noms i valors enteros; els enums amb càrrega generen unions de tuples discriminades; els enums i les estructures d'errors de negoci queden vinculats automàticament al descodificador d'errors de la crida corresponent.
- Cada fitxer d'interfície importa les primitives bàsiques d'invocació des de ./_.js, vinculant automàticament l'ID de la funció, el codificador d'entrada, el descodificador de sortida i el descodificador d'errors.
- També genera de manera síncrona fitxers de declaració .d.ts complets, utilitzant tuples anomenades de TypeScript per preservar tots els noms dels camps, els tipus constants d'índex de camp i les definicions de les variants dels enums.
- Extreu els comentaris de documentació del codi font de Rust i els transmet automàticament a les funcions, els paràmetres, les estructures, els camps i les variants dels enums dels fitxers .js i .d.ts generats.

## Ergonomia del frontend

### Configuració en temps d'execució

El runtime del frontend ./_.js exporta State, StatusError i els següents hooks de configuració de l'entorn:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Estableix l'adreça base de l'API o el prefix de la ruta
setBase('/api')

// Opcional: ajusta el límit del lot (per defecte: fins a 64 elements i 256 KiB per lot).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Registra la lògica asíncrona del finestret emergent de CAPTCHA; cada activació l'invoca per separat, sense fusionar-les
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Registra un hook global de codi d'estat; el valor retornat es pot utilitzar per dessubscriure's.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Crides de negoci i agrupació automàtica en lots

Les funcions de frontend generades es comporten de manera idèntica a les funcions asíncrones normals; el runtime manté una cua pendent per ruta i permet passar el senyal i les capçaleres mitjançant un paràmetre opcional final:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Les crides a la mateixa ruta dins del mateix bucle d'esdeveniments es fusionen automàticament en una sol·licitud PUT única mitjançant microtasques
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Els camps es poden accedir mitjançant desestructuració o constants d'índex d'estructura, sense objectes envoltants addicionals
const [uid, name] = user
console.log(uid, name, user[User.name])

// Els errors de negoci fortament tipats es decodifiquen automàticament i després es llencen
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Contrasenya incorrecta')
  }
}

// Les emissions de transmissió des del servidor retornen un AsyncIterable i admeten la cancel·lació activa mitjançant AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Regles d'agrupació en lots i d'enviament directe:

- Les crides unàries a la mateixa ruta s'afegeixen a la cua, i es programa una microtasca sobre el primer element per buidar la cua en bloc; quan el nombre d'elements de la cua o el nombre de bytes codificats arriba al límit, el lot s'envia immediatament.
- Les trucades de reintent que transporten l'encapçalament de captcha c, les càrregues útils excessives que superen el llindar de bytes per a un sol lot, i les trucades de transmissió en sèrie del costat del servidor eludeixen automàticament la cua de lots i emeten sol·licituds PUT independents, evitant que la cancel·lació des del front d'una sol·licitud de transmissió en sèrie interrompi inadvertidament les trucades curtes del mateix lot.

## Memòria cau dinàmica de certificats

Per a escenaris TLS i QUIC amb múltiples dominis, proporciona un contracte de càrrega de certificats i una memòria cau sense bloquejos d'un sol nucli:

- Adaptació desacoblada de l'emmagatzematge: hio_cert_trait::CertLoader no requereix la restricció Send, de manera que la capa subjacent pot mantenir directament un grup de connexions local al fil; load accepta un SNI opcional (devol CertScope::Default quan no hi ha SNI) i admet els àmbits Exact i Wildcard.
- Fusió i expulsió simultànies: hio_cert::CertStore es comparteix mitjançant un Rc per nucli; les càrregues en fred simultànies per al mateix domini es fusionen en una única recuperació amunt amb control de temps d'espera; admet les polítiques d'expulsió S3-FIFO i LRU, la memòria cau negatiu per a resultats buits i errors, i una neteja periòdica en segon pla.
- Eliminació segura davant de l'expiració: quan es detecta un certificat caducat, es passa a CertLoader::remove una instància d'ExpiredCert que conté la empremta SHA-256 del certificat fulla, evitant l'esborrament accidental d'un certificat acabat d'emetre durant una renovació simultània.
- Reutilització entre protocols: el mateix CertStore genera i desa a la memòria cau les configuracions de servidor TCP i QUIC mitjançant resolve_tcp i resolve_quic, d'acord amb les llistes ALPN configurades, i implementa la interfície SniResolve per a una integració directa amb l'apretada de mans TLS.

## Tancament controlat i reinicis sense interrupció

### Senyals de tancament i desconnexió progressiva de les connexions

El servidor supervisa els senyals d'interrupció i terminació mitjançant hio_signal::ShutdownFlag (Server::with_shutdown_flag o la interfície Server::with_ctrl_c):

- En rebre el senyal, s'atura immediatament l'acceptació de noves connexions, s'activen i tanquen les connexions inactives de llarga durada; alhora, s'envien trames GOAWAY a les connexions HTTP/2 i HTTP/3 actives per notificar als clients que migrin.
- S'espera que les sol·licituds en curs i els fluxos actius finalitzin de manera natural dins del període drain_timeout; després, es recuperen controladament les connexions restants i es finalitza el procés quan s'esgoti el temps.

### Reinici en calent a Linux i integració amb systemd

Dirigit a una arquitectura Linux amb bucles d'esdeveniments independents per nucli, hio_restart i hio_quic_dcid treballen conjuntament per aconseguir un reinici en calent sense pèrdua de paquets:

- Divisió del trànsit a nivell de nucli i migració de TCP: cada nucli de treball escolta al port mitjançant SO_REUSEPORT; a Linux, KernelRouter crea un mapa compartit i hi adjunta un BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Un cop la nova instància està preparada, es commuta la generació active_gen per dirigir les connexions noves al nou procés, mentre que net.ipv4.tcp_migrate_req migra les connexions en fase d'handshake que encara no han estat recuperades mitjançant accept.
- Enrutejament QUIC basat en DCID: el servidor QUIC codifica la versió màgica, el número de generació i l'ID del nucli de treball a l'identificador de connexió de destinació DcidRoute. Durant la finestrella d'actualització, el programa eBPF dirigeix els paquets d'handshake de capçalera llarga a la nova generació i retorna els paquets de dades de capçalera curta que porten la generació antiga al nucli corresponent del procés antic, que col·labora emetent HTTP/3 GOAWAY per orientar la migració dels clients.
- Flux de coordinació de systemd: la unitat de servei utilitza el mode Type=notify; SdNotify notifica a systemd els estats Ready, Reloading i Stopping, i transfereix el descriptor de fitxer del mapa BPF mitjançant un sòcol de domini Unix abans d'indicar a la instància antiga que esbuixi les connexions.
- Solució alternativa per a màquina de desenvolupament i entorns restringits: a macOS o en entorns que no disposen dels privilegis CAP_BPF / CAP_NET_ADMIN, el sistema passa automàticament a transferir el descriptor de fitxer d'escolta mitjançant SCM_RIGHTS d'un sòcol de domini Unix (handoff_listener) i completa l'esbuxament de connexions conjuntament amb GOAWAY.

## Construcció d'aquest espai de treball

Els crates depenen del runtime mitjançant un requisit `path` al costat d'una `version` del registre, de manera que una còpia de treball de [hio](https://atomgit.com/net3/hio) ha de situar-se al costat d'aquest repositori. `cargo publish` elimina el path i manté el requisit de versió, de manera que la disposició local no modifica la publicació.
