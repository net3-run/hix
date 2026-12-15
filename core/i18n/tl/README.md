# hio_api_core

Ginawa sa ibabaw ng hio single-core runtime at ng streaming batch RPC kernel mula sa [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), na nakatayo sa [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Ang isang PUT request ang nagdadala ng batch ng mga icode-encoded na tawag. Sabay-sabay na isinasagawa ng server ang lahat ng subcall sa core na tumanggap ng koneksyon at isinusulat ang mga resulta sa isang response stream na may eksplisitong framing ayon sa pagkakasunod-sunod ng pagkumpleto; maaari ring patuloy na mag-push ng data ang bawat indibidwal na tawag. Kapag may mga tawang nagsusulat ng response header sa loob ng batch, pinapanatili ang mga header hanggang matapos ang huling tawag na nagsusulat ng header, at pagkatapos ay isinusabi na sabay ang lahat.

## Mga Pangunahing Tampok

- Ang request body ay `CallLi`; ang mga parallel list sa pagkakasunod-sunod ay nagbibigay ng call sequence number, function ID, at icode-encoded na input arguments; sa pag-decode, i-validate na magkapareho ang haba ng bawat isa, na ang mga call sequence number ay hindi zero at natatangi, at na nasusunod ang bilang ng batch at limitasyon sa byte; ang request body na lumalampas sa limitasyon ay tinatanggihan bago pa mag-allocate ng memory ang columnar decoding.
- Gumagamit ang response stream ng eksplisitong framing sa loob ng HTTP chunked body: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; nagsisimula sa 1 ang mga call sequence number, habang ang 0 ay nakareserba para sa mga batch-level na protocol error; hindi nakadepende ang parsing sa mga packet boundary ng transport layer; gumagamit ang mga variable-length integer ng compact na LEB128, at ang mga non-minimal na encoding na lumalampas sa lapad ng integer o gumagamit ng mga redundant na byte ay tinatanggihan bilang mga protocol error.
- Kinukuha nang direkta ng frame parsing ang response buffer nang hindi kinokopya ang mga payload, kaya maaari ng mga caller na basahin ang mga frame ayon sa pagkakasunod-sunod ng pagdating. Kapag nabigo ang decode, hindi inuusad ang cursor ng caller.
- Sumasaklaw ang mga status code ang tagumpay, pagpasok sa streaming, pagtatapos ng stream, business error, verification code, unauthenticated, unauthorized, rate-limited, function not found, invalid input, paglampas sa limitasyon ng batch, internal error, at middleware error.
- Pinaghihiwalay ng error model ang status ng framework mula sa mga strongly typed na business error. Maaaring awtomatikong i-convert ang mga business error gamit ang `?`; maaaring ibalik ang mga status code nang walang dagdag o may encoded na payload. Ang status na ibinalik ng mga extractor ay maaari ring i-convert sa anumang uri ng business error.
- Ang mga sabay-sabay na subcall sa loob ng iisang batch ay nagbabahagi ng request context. Ang mga custom extractor ay naka-cache ayon sa uri: kapag sabay-sabay na nag-extract ang maraming subcall ng parehong uri, isang beses lang tumatakbo ang `from_ctx` at naghihintay ang iba para muling gamitin ang resulta. Ganito rin ang pagbabahagi ng mga failure; kung kanselahin ang extraction task, matatanggap ng mga naghihintay ang error sa halip na manatiling nakabinbin nang walang hanggan.
- Inilalantad ng `Ctx::attr` ang mga request attribute na inilagay ng middleware, kaya mababasa ito ng mga panlabas na implementasyon ng `Extract` nang hindi kailangang malaman ng kernel ang anumang business field. Ang mga device cookie, verification code, at trusted client IP ay ibinibigay ng [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha), at [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) ayon sa pagkakasunod-sunod.
- Ang header-write barrier ay minamarkahan sa compile time batay sa signature: kung walang call na nagsusulat ng header ang batch, agad na ipinapadala ang mga response header. Kung mayroon, isinasagawa muna nang sabay-sabay ang lahat ng subcall, pinipigilan ang mga result frame mula sa mga ordinaryong call, at kapag natapos na ang huling call na nagsusulat ng header, pinagsasama at inilalabas ang mga header nang isang beses. Nalulutas ang barrier sa pamamagitan ng `Drop` ng call sender, kaya mailalabas pa rin ang mga header kahit mag-panic o makansela ang isang call na nagsusulat ng header.
- Isinasara ang isang call pagkatapos ng termination frame nito; binabalewala ang mga kasunod na paulit-ulit na pagpapadala.
- Ang server-side streaming interface ay patuloy na nagpapadala ng mga entry sa pamamagitan ng `StreamTx`; kapag isinara ng pag-disconnect ng client ang pinagbabatayang channel, agad na nagbabalik ng error ang send, na nagpapahintulot sa business task na matapos.
- Gumagamit ang lahat ng state ng `Rc`, `Cell`, at `RefCell`; walang cross-core lock, atomic operation, o boxed future na ipinakilala.

## Paggamit

Ang halimbaba sa ibaba ay tumutugma sa `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Ipinapakita ang dispatcher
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

// Kinukuha ang naka-log in na user nang isang beses bawat batch
struct AuthUser {
  name: String,
}

impl Extract para sa AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Some(name) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

// Nagpapakita ng mga error sa negosyo
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Function sa negosyo: Ang `?` ay nagpapalaganap ng status ng extractor sa `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Nag-e-echo pabalik ng isang UTF-8 na parameter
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

`Extract::from_ctx` ay nagbabalik ng `Result` ng crate; ang `Ctx::extract` ay nagbabalik ng `StatusErr`. Ang parehong conversion ay nagpapahintulot sa isang function sa negosyo na gamitin ang `?` upang direktang ipalaganap ang mga error, kahit na ito ay nagbabalik ng `Result<T>` o `Result<T, BizErr>`.

## Mga Interface

- `RpcHandler`: `writes_head` at `call`; ang generated code ay nagpapatupad ng dispatch para sa bawat grupo ng function.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; nagpapatupad ng `Handler` at maaaring direktang i-mount sa `Router::put` na may karagdagang mga middleware layer na nakasalansan sa itaas.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` at `Ext`: ang kontrata para sa mga custom extractor at isang wrapper type para sa mga function sa negosyo.
- `SetHeader`: nagdaragdag ng mga response header at nag-o-override ng status code. `SetCookie`: nagdaragdag ng cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, na nagpapadala ng isang `StreamItem` frame.
- `State`, `ApiErr`, `StatusErr`, `Result`: mga status code, mga error carrier, status ng extractor, at mga alias para sa result.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, at `decode_frame_li`: encoding/decoding ng response frame, kung saan ang `FrameRef` ay humihiram ng source buffer nang walang kopya.
- `CallLi` at `RpcCfg`: batch ng request na may mga limitasyon sa bilang ng call, haba, at laki ng raw request body.
