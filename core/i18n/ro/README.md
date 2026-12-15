# hio_api_core

Construit pe runtime-ul single-core hio și pe kernel-ul RPC în loturi cu streaming din [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), integrat deasupra [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

O singură cerere PUT transportă un lot de apeluri codificate în icode. Serverul execută concurent toate subapelurile pe nucleul care a acceptat conexiunea și scrie rezultatele într-un flux de răspuns cu delimitare explicită, în ordinea finalizării; apelurile individuale pot, de asemenea, a transmite date în mod continuu. Când lotul conține apeluri care scriu antete de răspuns, antetele sunt reținute până când ultimul apel care scrie antete se termină, apoi sunt trimise împreună.

## Funcționalități cheie

- Corpul cererii este `CallLi`; listele paralele furnizează, respectiv, numărul de secvență al apelului, ID-ul funcției și argumentele de intrare codificate în icode; în timpul decodării, se validează că lungimile lor coincid, că numerele de secvență ale apelurilor sunt nenule și unice și că se respectă numărul de apeluri din lot și limita de octeți; un corp de cerere care depășește limita este respins înainte ca decodarea coloanară să aloce memorie.
- Fluxul de răspuns folosește o delimitare explicită în cadrul corpului fragmentat HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; numerele de secvență ale apelurilor încep de la 1, iar 0 este rezervat pentru erorile de protocol la nivel de lot; parsarea nu depinde de granițele pachetelor la nivelul transportului; întregii de lungime variabilă folosesc codificarea compactă LEB128, iar codificările non-minimale care depășesc lățimea întregului sau utilizează octeți redundanți sunt respinse ca erori de protocol.
- Parsarea cadrelor utilizează direct buffer-ul de răspuns, fără a copia payload-urile, permițând apelantilor să citească cadrele în ordinea sosirii. În caz de eșec al decodării, cursorul apelantului nu este avansat.
- Codurile de stare acoperă: succes, intrare în streaming, sfârșit de flux, eroare de business, cod de verificare, neautentificat, neautorizat, limitat prin rată, funcție negăsită, intrare invalidă, limită de lot depășită, eroare internă și eroare de middleware.
- Modelul de erori distinge între starea framework-ului și erorile de business puternic tipizate. Erorile de business pot fi convertite automat cu `?`; codurile de stare pot fi returnate simple sau pot conține un payload codificat. Starea returnată de extractoare poate fi, de asemenea, convertită în orice tip de eroare de business.
- Subapelurile concurente din același lot partajează contextul cererii. Extractoarele personalizate sunt stocate în cache pe tip: atunci când mai multe subapeluri extrag simultan același tip, `from_ctx` se execută o singură dată, iar restul așteaptă pentru a reutiliza rezultatul. Eșecurile sunt, de asemenea, partajate; dacă sarcina de extragere este anulată, așteptătorii primesc eroarea în loc să rămână blocați la nesfârșit.
- `Ctx::attr` expune atributele cererii montate de middleware, astfel încât implementările externe `Extract` le pot citi fără ca nucleul să fie nevoit să cunoască vreun câmp de business. Cookie-urile de dispozitiv, codurile de verificare și IP-urile clienților de încredere sunt furnizate de [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) și, respectiv, [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Bariera de scriere a antetelor este marcată la compilare prin semnătură: dacă lotul nu conține apeluri care scriu antete, antetele de răspuns sunt trimise imediat. Dacă conține, toate subapelurile sunt mai întâi executate concurent, cadrele de rezultate din apelurile obișnuite sunt reținute, iar când ultimul apel care scrie antete se termină, antetele sunt fuzionate și trimise dintr-o singură mișcare. Bariera este rezolvată prin `Drop`-ul expeditorului apelului, astfel încât antetele sunt totuși eliberate chiar dacă un apel care scrie antete intră în panică sau este anulat.
- Un apel este închis după cadrul său de terminare; trimiterile duplicate ulterioare sunt ignorate.
- Interfața de streaming de pe partea de server trimite continuu intrări prin `StreamTx`; când o deconectare a clientului închide canalul subiacent, trimiterea returnează imediat o eroare, permițând sarcinii de business să iasă.
- Toată starea folosește `Rc`, `Cell` și `RefCell`; nu sunt introduse blocaje între nuclee, operații atomice sau viitoruri încapsulate.

## Utilizare

Exemplul de mai jos corespunde cu `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Ilustrează dispatcherul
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

// Extrage utilizatorul autentificat o singură dată pe lot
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

// Ilustrează erorile de business
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Funcție de business: `?` propagă starea extractorului către `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Reîntoarce un parametru UTF-8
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

`Extract::from_ctx` returnează `Result`-ul crate-ului; `Ctx::extract` returnează `StatusErr`. Ambele conversii permit unei funcții de business să folosească `?` pentru a propaga erorile direct, indiferent dacă returnează `Result<T>` sau `Result<T, BizErr>`.

## Interfețe

- `RpcHandler`: `writes_head` și `call`; codul generat implementează dispecerizarea pentru fiecare grup de funcții.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementează `Handler` și poate fi montat direct pe `Router::put` cu straturi suplimentare de middleware adăugate deasupra.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` și `Ext`: contractul pentru extractoare personalizate și un tip wrapper pentru funcții de business.
- `SetHeader`: adaugă antete de răspuns și suprascrie codul de stare. `SetCookie`: adaugă un cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, care trimite un cadru `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: coduri de stare, containere de erori, starea extractorului și aliasuri de rezultat.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` și `decode_frame_li`: codificare/decodificare a cadrelor de răspuns, unde `FrameRef` împrumută bufferul sursă fără copiere.
- `CallLi` și `RpcCfg`: lot de cereri cu limite privind numărul de apeluri, lungimea și dimensiunea corpului brut al cererii.
