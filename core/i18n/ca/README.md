# hio_api_core

Nucli RPC de processament per lots en flux basat en el temps d'execució mononucle hio i en [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), construït sobre [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Una única sol·licitud PUT transporta un lot de crides codificades amb icode. El servidor executa concorrentment totes les subcrides al nucli que accepta la connexió i escriu els resultats en un flux de resposta amb segmentació explícita segons l'ordre de finalització; una sola crida també pot enviar dades de manera contínua. Quan el lot inclou crides que escriuen capçaleres de resposta, aquestes s'envien de manera conjunta en finalitzar l'última crida d'escriptura de capçaleres.

## Característiques principals

- El cos de la sol·licitud és `CallLi`: les llistes paral·leles indiquen respectivament el número de seqüència de la crida, el número de funció i els paràmetres d'entrada codificats amb icode. Durant la descodificació es comprova que les longituds coincideixin, que els números de seqüència siguin diferents de 0 i no es repeteixin, i que el nombre de lots i el límit de bytes no es superin; els cossos de sol·licitud que excedeixen aquests límits es rebutgen abans d'assignar memòria mitjançant la descodificació columnar.
- El flux de resposta utilitza, dins del cos fragmentat HTTP, una segmentació explícita `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`. Els números de seqüència comencen a 1, i el 0 està reservat per als errors de protocol a nivell de lot; l'anàlisi no depèn dels límits de fragmentació de la capa de transport. Els enters de longitud variable utilitzen LEB128 compacte, i qualsevol codificació que excedeixi l'amplada de l'enter o utilitzi bytes redundants es rebutja com a error de protocol.
- L'anàlisi de segments reutilitza directament el búfer de resposta sense copiar la càrrega útil, de manera que el cridador pot llegir els segments un per un segons arriben; si la descodificació falla, el cursor del cridador no es mou.
- Els codis d'estat cobreixen èxit, entrada en flux, fi del flux, error de negoci, codi de verificació, no autenticat, permisos insuficients, limitació de velocitat, funció inexistent, paràmetres d'entrada invàlids, lot excessiu, error intern i error de middleware.
- El model d'errors distingeix entre l'estat del marc i els errors de negoci fortament tipats; els errors de negoci es poden convertir automàticament amb `?`, i els codis d'estat es poden retornar directament o portar una càrrega útil codificada. L'estat retornat per l'extractor també es pot convertir en qualsevol tipus d'error de negoci.
- Les subcrides concorrentes d'un mateix lot comparteixen el context de la sol·licitud. Els extractors personalitzats s'emmagatzemen en memòria cau per tipus; quan diverses subcrides extreuen simultàniament el mateix tipus, només s'executa una vegada `from_ctx` i la resta esperen i reutilitzen el resultat. En cas de fallida també es reutilitza; si la tasca d'extracció s'anul·la, els esperants reben l'error en lloc de quedar penjats indefinidament.
- `Ctx::attr` exposa els atributs de sol·licitud vinculats pel middleware, de manera que les implementacions externes d'`Extract` els poden llegir sense que el nucli conegui cap camp de negoci. Les cookies de dispositiu, els codis de verificació i les IP de clients de confiança es troben respectivament a [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) i [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- La barrera d'escriptura de capçaleres es marca segons la signatura en temps de compilació: si el lot no inclou cap crida que escrigui capçaleres, aquestes s'envien immediatament; si n'hi ha, primer s'executen concorrentment totes les subcrides, els resultats de les crides normals s'emmagatzemen temporalment i, quan finalitza l'última crida d'escriptura de capçaleres, aquestes es combinen i s'envien d'una sola vegada. La barrera es liquida mitjançant el `Drop` del transmissor de crides; fins i tot si una crida d'escriptura de capçaleres provoca un panic o s'anul·la, les capçaleres de resposta es poden enviar igualment.
- La crida es tanca després del marc de terminació; els enviaments repetits posteriors s'ignoren.
- La interfície de flux del servidor envia entrades de manera contínua mitjançant `StreamTx`; quan la desconnexió del client provoca el tancament del canal subjacent, l'enviament retorna immediatament un error i les tasques de negoci poden finalitzar.
- Tots els estats utilitzen `Rc`, `Cell` i `RefCell`, sense introduir bloquejos entre nuclis, operacions atòmiques ni futures empaquetats.

## Ús

L'exemple següent correspon a `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demostració del distribuïdor
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, func_id: u32) -> bool {
    func_id == 2
  }

  async fn call(
    &self,
    ctx: Rc<Ctx>,
    func_id: u32,
    _call_id: u32,
    arg: Vec<u8>,
    tx: FrameTx,
  ) {
    match func_id {
      1 => {
        let _ = tx.reply(echo(&arg)).await;
      }
      2 => {
        SetCookie::new(Rc::clone(&ctx)).set_max("sid", "token");
        let _ = tx.ok(&"signed in").await;
      }
      3 => {
        let stream = tx.stream_tx::<u32>();
        for item in [1, 2, 3] {
          if stream.send(&item).await.is_err() {
            return;
          }
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      4 => {
        let _ = tx.reply(profile(&ctx).await).await;
      }
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

// Extrau l'usuari autenticat una vegada per lot
struct AuthUser {
  name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Some(name) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

// Demostració d'errors de negoci
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Funció de negoci: `?` propaga l'estat de l'extractor a `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Reenvia un paràmetre UTF-8
fn echo(arg: &[u8]) -> Result<String> {
  Ok(from_utf8(arg).unwrap_or_default().to_owned())
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new().put("/rpc", RpcService::new(Api));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

`Extract::from_ctx` retorna el `Result` del crate, mentre que `Ctx::extract` retorna un `StatusErr`; aquestes dues conversions permeten que les funcions de negoci retornin tant `Result<T>` com `Result<T, BizErr>` i es puguin propagar directament amb `?`.

## Interfícies

- `RpcHandler`: `writes_head` i `call`; el codi generat implementa la distribució per a cada grup de funcions.
- `RpcService`: `new`, `with_cfg` i `with_batch_limit`; implementa `Handler` i es pot connectar directament a `Router::put`, amb possibilitat d'afegir-hi capes de middleware.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` i `Ext`: contracte per a extractors personalitzats i tipus d'envoltura per a funcions de negoci.
- `SetHeader`: afegeix capçaleres de resposta i sobrescriu el codi d'estat. `SetCookie`: afegeix cookies.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream` i `stream_tx`.
- `StreamTx`: `send`, per enviar marcs `StreamItem`.
- `State`, `ApiErr`, `StatusErr` i `Result`: codis d'estat, portadors d'error, estat de l'extractor i àlies de resultat.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` i `decode_frame_li`: codificació i descodificació de marcs de resposta; `FrameRef` pren emprestat el búfer d'origen sense copiar-lo.
- `CallLi` i `RpcCfg`: lot de sol·licituds i límits de quantitat, longitud i cos original de la sol·licitud.
