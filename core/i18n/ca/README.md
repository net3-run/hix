# hio_api_core

Es basa en l'entorn d'execució d'un sol nucli de hio i en el nucli RPC per lots en flux continu d'[icode](https://atomgit.com/i18n-site/rs/tree/main/icode), sobre [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Una sola sol·licitud PUT transporta un lot de crides codificades amb icode. El servidor executa de manera concurrent totes les subcrides al nucli que ha acceptat la connexió i escriu els resultats en un flux de resposta amb delimitació explícita de trames, seguint l'ordre de finalització; les crides individuals també poden enviar dades contínuament. Quan el lot conté crides que escriuen capçaleres de resposta, aquestes es retenen fins que finalitza l'última crida que n'escriu i, a continuació, s'envien totes juntes.

## Característiques principals

- El cos de la sol·licitud és `CallLi`; unes llistes paral·leles proporcionen, respectivament, el número de seqüència de la crida, l'identificador de la funció i els arguments d'entrada codificats amb icode; durant la descodificació, cal comprovar que les longituds coincideixin, que els números de seqüència de les crides no siguin zero i siguin únics, i que es respectin el nombre màxim d'elements del lot i el límit de bytes; un cos de sol·licitud que superi el límit es rebutja abans que la descodificació per columnes reservi memòria.
- El flux de resposta utilitza una delimitació explícita de trames dins del cos HTTP fragmentat: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; els números de seqüència de les crides comencen per 1, i el 0 es reserva per als errors de protocol a nivell de lot; l'anàlisi no depèn dels límits dels paquets de la capa de transport; els enters de longitud variable utilitzen LEB128 compacte, i les codificacions no mínimes que excedeixin l'amplada de l'enter o utilitzin bytes redundants es rebutgen com a errors de protocol.
- L'anàlisi de trames pren en préstec directament el búfer de resposta sense copiar les càrregues útils, cosa que permet als cridants llegir les trames en l'ordre d'arribada. En cas d'error de descodificació, no s'avança el cursor del cridant.
- Els codis d'estat cobreixen l'èxit, l'entrada en flux continu, el final del flux, l'error de negoci, el codi de verificació, la falta d'autenticació, la falta d'autorització, la limitació de freqüència, la funció no trobada, l'entrada no vàlida, el límit del lot superat, l'error intern i l'error de middleware.
- El model d'errors distingeix entre l'estat del marc de treball i els errors de negoci fortament tipats. Els errors de negoci es poden convertir automàticament amb `?`; els codis d'estat es poden retornar tal qual o incloure una càrrega útil codificada. L'estat retornat pels extractors també es pot convertir en qualsevol tipus d'error de negoci.
- Les subtrucades concurrents dins del mateix lot comparteixen el context de la petició. Els extractors personalitzats s'emmagatzemen en memòria cau per tipus: quan diverses subtrucades extreuen el mateix tipus simultàniament, `from_ctx` s'executa només una vegada i la resta esperen per reutilitzar el resultat. Els fallits es comparteixen de la mateixa manera; si la tasca d'extracció es cancel·la, els que esperen reben l'error en lloc de quedar bloquejats indefinidament.
- `Ctx::attr` exposa els atributs de la petició muntats pel middleware, de manera que les implementacions externes d'`Extract` poden llegir-los sense que el nucli hagi de conèixer cap camp de negoci. Les cookies del dispositiu, els codis de verificació i les adreces IP de clients de confiança es proporcionen respectivament per [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) i [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- La barrera d'escriptura de capçaleres es marca en temps de compilació per signatura: si el lot no conté cap trucada d'escriptura de capçaleres, les capçaleres de resposta s'envien immediatament. Si en conté, primer s'executen totes les subtrucades concurrentment, es retenen els quadres de resultat de les trucades ordinàries i, quan l'última trucada d'escriptura de capçaleres s'acaba, les capçaleres es fusionen i es lliberen en un sol cop. La barrera es resol pel `Drop` de l'enviador de la trucada, de manera que les capçaleres es lliberen fins i tot si una trucada d'escriptura de capçaleres entra en pànic o es cancel·la.
- Una trucada es tanca després del seu quadre de terminació; els enviaments duplicats posteriors es ignoren.
- La interfície d'enviament per flux del costat del servidor envia contínuament entrades mitjançant `StreamTx`; quan la desconnexió d'un client tanca el canal subjacent, l'enviament retorna un error immediatament, permetent que la tasca de negoci finalitzi.
- Tot l'estat utilitza `Rc`, `Cell` i `RefCell`; no s'introdueixen pètines entre nuclis, operacions atòmiques ni futurs encaixats.

## Ús

L'exemple següent correspon a `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demostra el distribuïdor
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

// Extrau l'usuari autenticat un cop per lot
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

// Demostra errors de negoci
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Funció de negoci: `?` propaga l'estat de l'extretor a `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Retorna un paràmetre UTF-8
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

`Extract::from_ctx` retorna el `Result` del crate; `Ctx::extract` retorna `StatusErr`. Ambdues conversions permeten a una funció de negoci utilitzar `?` per propagar errors directament, tant si retorna `Result<T>` com si retorna `Result<T, BizErr>`.

## Interfícies

- `RpcHandler`: `writes_head` i `call`; el codi generat implementa el despistament per a cada grup de funcions.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementa `Handler` i es pot muntar directament a `Router::put` amb capes addicionals de middleware apilades per sobre.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` i `Ext`: el contracte per a extretors personalitzats i un tipus envoltador per a funcions de negoci.
- `SetHeader`: afegeix capçaleres de resposta i substitueix el codi d'estat. `SetCookie`: afegeix una galeta.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, que envia un marc `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: codis d'estat, portadors d'errors, estat de l'extretor i àlies de resultat.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` i `decode_frame_li`: codificació i descodificació de marcs de resposta, on `FrameRef` pren el bufer d'origen en préstec sense còpia.
- `CallLi` i `RpcCfg`: lot de sol·licituds amb límits de nombre d'invocacions, longitud i mida del cos de sol·licitud en brut.
