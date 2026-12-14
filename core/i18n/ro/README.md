# hio_api_core

A kernel RPC de procesare în loturi în flux, bazat pe runtime-ul hio single-core și pe [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), construit pe [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

O singură cerere PUT transportă un lot de apeluri codificate în icode. Serverul execută concurent toate subapelurile pe nucleul care a acceptat conexiunea și scrie rezultatele în fluxul de răspuns, împărțit explicit în cadre, în ordinea finalizării; un singur apel poate, de asemenea, să trimită date în mod continuu. Dacă lotul conține apeluri care scriu antetele de răspuns, acestea vor fi emise unificate abia după finalizarea ultimului apel de scriere a antetului.

## Caracteristici principale

- Corpul cererii este `CallLi`; lista paralelă specifică, pentru fiecare apel, numărul de ordine, ID-ul funcției și parametrii de intrare codificați în icode. La decodare se verifică consistența lungimilor, faptul că numerele de ordine ale apelurilor sunt nenule și unice, precum și limita de număr de loturi și de octeți; corpurile de cerere care depășesc aceste limite sunt respinse înainte de alocarea memoriei pentru decodarea pe coloane.
- Fluxul de răspuns utilizează în interiorul corpului fragmentat HTTP cadre explicite `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`. Numerele de ordine ale apelurilor încep de la 1, iar 0 este rezervat pentru erorile de protocol la nivel de lot; parsarea nu depinde de granițele de fragmentare ale stratului de transport. Numerele întregi de lungime variabilă folosesc codificarea compactă LEB128; codificările care depășesc lățimea întregului sau care folosesc octeți redundanți sunt respinse ca erori de protocol.
- Parsarea cadrelor împrumută direct bufferul de răspuns, fără a copia datele utile, iar apelantul poate citi cadrele în ordinea sosirii; la eșecul decodării, cursorul apelantului nu este mutat.
- Codurile de stare acoperă succesul, elementele în flux, sfârșitul fluxului, erorile de business, codul de verificare, neautentificarea, lipsa permisiunilor, limitarea ratei, funcția inexistentă, parametrii de intrare invalizi, depășirea limitei de lot, erorile interne și erorile de middleware.
- Modelul de erori distinge între starea framework-ului și erorile de business puternic tipizate; erorile de business pot fi convertite automat cu `?`, iar codurile de stare pot fi returnate direct sau pot conține date utile codificate. Starea returnată de extractor poate fi, de asemenea, convertită în orice tip de eroare de business.
- Subapelurile concurente din același lot partajează contextul cererii. Extractoarele personalizate sunt stocate în cache pe tip; atunci când mai multe subapeluri extrag simultan același tip, `from_ctx` este executat o singură dată, iar celelalte așteaptă și reutilizează rezultatul; în caz de eșec, rezultatul este de asemenea reutilizat, iar dacă sarcina de extragere este anulată, așteptătorii primesc eroarea în loc să rămână blocați.
- `Ctx::attr` expune atributele de cerere atașate de middleware, permițând implementărilor externe `Extract` să le citească fără ca nucleul să cunoască vreun câmp de business. Cookie-urile de dispozitiv, codurile de verificare și IP-urile clienților de încredere se află în [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) și, respectiv, [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Bariera de scriere a antetelor este marcată prin semnătura de la compilare: dacă lotul nu conține apeluri care scriu antete, antetul de răspuns este emis imediat; dacă conține astfel de apeluri, toate subapelurile sunt executate mai întâi concurent, cadrele cu rezultatele apelurilor obișnuite fiind stocate temporar, iar la finalizarea ultimului apel de scriere a antetului, antetele de răspuns sunt fuzionate și emise dintr-o singură dată. Bariera este finalizată de `Drop`-ul expeditorului de apeluri; chiar dacă un apel de scriere a antetului intră în panică sau este anulat, antetul de răspuns poate fi totuși emis.
- Apelul este închis după cadrul de terminare, iar retrimiterile ulterioare sunt ignorate.
- Interfața de flux a serverului trimite continuu elemente prin `StreamTx`; când deconectarea clientului închide canalul subiacent, trimiterea returnează imediat o eroare, permițând sarcinilor de business să iasă.
- Toate stările utilizează `Rc`, `Cell` și `RefCell`, fără a introduce blocări între nuclee, operații atomice sau future-uri ambalate.

## Utilizare

Exemplul de mai jos corespunde cu `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Exemplu de distribuitor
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

// Extrage o singură dată utilizatorul autentificat pe fiecare lot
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

// Exemplu de eroare de business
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

// Echoează un parametru UTF-8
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

`Extract::from_ctx` returnează `Result`-ul crate-ului, iar `Ctx::extract` returnează `StatusErr`; aceste două conversii permit funcțiilor de business să propage direct rezultatele cu `?`, indiferent dacă returnează `Result<T>` sau `Result<T, BizErr>`.

## Interfețe

- `RpcHandler`: `writes_head` și `call`, implementate de codul generat pentru a distribui fiecare grup de funcții.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementează `Handler` și poate fi atașat direct la `Router::put`, permițând adăugarea ulterioară de straturi de middleware.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` și `Ext`: contractul pentru extractoare personalizate și tipul de înveliș pentru funcțiile de business.
- `SetHeader`: adaugă antete de răspuns și suprascrie codul de stare. `SetCookie`: adaugă cookie-uri.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, trimite cadre `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: coduri de stare, purtători de erori, stări ale extractoarelor și aliasuri pentru rezultate.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` și `decode_frame_li`: codificare și decodificare a cadrelor de răspuns; `FrameRef` împrumută bufferul sursă fără copiere.
- `CallLi` și `RpcCfg`: lotul de cereri, precum și limitele pentru număr, lungime și corpul original al cererii.
