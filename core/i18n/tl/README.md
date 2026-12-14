# hio_api_core

Isang stream-based na batch RPC kernel batay sa single-core runtime ng hio at sa [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), na binuo sa ibabaw ng [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Iisang PUT request ang nagdadala ng isang batch ng mga tawag na naka-encode sa icode. Isinasagawa nang sabay-sabay ng server ang lahat ng subcall sa core na tumanggap ng koneksyon, at isinusulat ang mga resulta sa isang response stream na may explicit frame ayon sa pagkakasunod ng pagkumpleto; maaari ring patuloy na mag-push ng data ang isang solong tawag. Kapag may tawag na nagsusulat ng response header sa loob ng batch, hihintayin ang response header hanggang matapos ang huling tawag na nagsusulat ng header bago ito ipadala nang sabay.

## Mga pangunahing katangian

- Ang request body ay `CallLi`, kung saan ang parallel list ay naglilista ng call sequence number, function number, at icode-encoded na input parameter. Sa pag-decode, tinitignan na magkapareho ang haba, hindi 0 at hindi nauulit ang mga call sequence number, at nasa limitasyon ang bilang ng batch at byte count; ang mga request body na lumalampas sa limitasyon ay tinatanggihan bago pa man mag-allocate ng memory para sa columnar decoding.
- Ginagamit ng response stream ang explicit frame na `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` sa loob ng HTTP chunked body. Nagsisimula sa 1 ang mga call sequence number, at reserbado ang 0 para sa mga protocol error sa antas ng batch; hindi nakadepende ang parsing sa mga packet boundary ng transport layer. Gumagamit ang variable-length integer ng compact LEB128, at ang anumang non-minimal encoding na lumalampas sa integer width o gumagamit ng redundant bytes ay tinatanggihan bilang protocol error.
- Direktang ginagamit ng frame parsing ang response buffer nang hindi kinokopya ang payload, kaya maaaring basahin ng caller ang bawat frame ayon sa pagdating nito; kapag nabigo ang decoding, hindi inililipat ang cursor ng caller.
- Sakop ng mga status code ang tagumpay, stream item, katapusan ng stream, business error, verification code, hindi naka-log in, walang pahintulot, rate limiting, hindi umiiral na function, error sa input parameter, batch overflow, internal error, at middleware error.
- Pinaghihiwalay ng error model ang status ng framework at mga strongly typed na business error; maaaring awtomatikong i-convert ang business error gamit ang `?`, maaaring ibalik nang diretso ang status code o dalhin ang naka-encode na payload, at maaari ring i-convert ang status na ibinalik ng extractor sa anumang business error type.
- Ibinabahagi ng mga concurrent subcall sa iisang batch ang request context. Nagca-cache ang mga custom extractor ayon sa type; kapag sabay-sabay na kumukuha ng parehong type ang maraming subcall, isang beses lamang isinasagawa ang `from_ctx`, at naghihintay at muling ginagamit ng iba ang resulta; muling ginagamit din kapag nabigo, at kapag kinansela ang extraction task, matatanggap ng mga naghihintay ang error sa halip na manatiling nakabinbin.
- Inilalantad ng `Ctx::attr` ang mga request attribute na naka-mount ng middleware, kaya mababasa ito ng external `Extract` implementation nang hindi kailangang kilalanin ng kernel ang anumang business field. Nasa [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha), at [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) ang device Cookie, verification code, at trusted client IP, ayon sa pagkakasunod-sunod.
- Minamarkahan ng compile-time signature ang write-head barrier: kung walang tawag na nagsusulat ng header ang batch, agad na ipinapadala ang response header; kung mayroon, isinasagawa muna nang sabay ang lahat ng subcall, pansamantalang iniimbak ang mga result frame ng mga ordinaryong tawag, at kapag natapos na ang huling tawag na nagsusulat ng header, pinagsasama ang response header at ipinapadala nang isang beses. Ang barrier ay inaayos sa pamamagitan ng `Drop` ng call sender, kaya mailalabas pa rin ang response header kahit mag-panic o makansela ang tawag na nagsusulat ng header.
- Isinasara ang tawag pagkatapos ng termination frame, at binabalewala ang anumang kasunod na paulit-ulit na pagpapadala.
- Patuloy na nagpapadala ng mga item ang server-side streaming interface sa pamamagitan ng `StreamTx`; kapag naputol ang koneksyon ng client at nagsara ang underlying channel, agad na magbabalik ng error ang pagpapadala, at maaaring lumabas ang business task.
- Ginagamit ang `Rc`, `Cell`, at `RefCell` para sa lahat ng state; walang ipinapasok na cross-core lock, atomic operation, o boxed future.

## Paggamit

Ang sumusunod na halimbawa ay tumutugma sa `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Halimbawa ng dispatcher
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

// Isang beses na i-extract ang naka-log in na user bawat batch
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

// Halimbawa ng business error
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Business function: dinadala ng `?` ang extractor status patungong `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// I-echo ang isang UTF-8 parameter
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

Ang `Extract::from_ctx` ay nagbabalik ng `Result` ng crate, habang ang `Ctx::extract` ay nagbabalik ng `StatusErr`; dahil sa dalawang conversion na ito, maaaring direktang gamitin ang `?` para ipasa ang resulta ng business function, `Result<T>` man o `Result<T, BizErr>`.

## Interface

- `RpcHandler`: `writes_head` at `call`; ipinapatupad ng generated code ang dispatching para sa bawat grupo ng function.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; ipinapatupad ang `Handler`, direktang ikinakabit sa `Router::put`, at maaaring dagdagan pa ng middleware layer.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` at `Ext`: custom extractor contract at wrapper type para sa mga business function.
- `SetHeader`: nagdaragdag ng response header at nagpapalit ng status code. `SetCookie`: nagdaragdag ng Cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, para magpadala ng `StreamItem` frame.
- `State`, `ApiErr`, `StatusErr`, `Result`: mga status code, error carrier, extractor status, at result alias.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, at `decode_frame_li`: encoding at decoding ng response frame; ginagamit ng `FrameRef` ang source buffer nang zero-copy.
- `CallLi` at `RpcCfg`: request batch, bilang, haba, at limitasyon sa orihinal na request body.
