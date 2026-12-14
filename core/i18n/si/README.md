# hio_api_core

hio තනි-කර්ණ්‍ය රන්ටයිම් සහ [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) ස්‍රිත බැච්-ප්‍රෝසරණ RPC න්‍යසූලය, [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) මත ගොඩනඟා ඇත.

තනි PUT අපේක්ෂාවක icode කෝඩ් කළ හමුල් ගොනුවක් රැගෙන යයි. සේවාදායකය සම්බන්ධනය පිළිගත් කර්ණ්‍යය මත සියලු උප-හමුල් සමාන්තරව ධාවනය කර, සම්පූර්ණ වූ අනුපිළිවෙලට ප්‍රතිඵල ස්පෂ්ට ෆ්‍රේම්-විච්ඡේදිත ප්‍රතිකාර ස්‍රාවයට ලියයි; තනි හමුල්ක් ද දත්ත අඛණ්ඩව තල්ලු කළ හැක. බැච් එකක ප්‍රතිකාර ශීර්ෂය ලියන හමුල් ඇත්ත්ව, ශීර්ෂය අවසාන ශීර්ෂ-ලිඛක හමුල් අවසන් වන තෙක් රැඳී එකවරින් යවයි.

## මූලික විශේෂාංග

- අපේක්ෂා ශරීරය `CallLi` වේ; සමාන්තර ලැයිස්තු වලින් හමුල් අංකය, ෆන්‍ක්ෂන් අංකය සහ icode කෝඩ් කළ ආදාන වෙන්වෙන් දෙනු ලබයි. විකෝඩනයේදී දිග ඒකකතාව, හමුල් අංකය 0 නොවන බව සහ නැවත නැවත නොවන බව, බැච් සංඛ්‍යා සහ බයිට සීමාවන් පරීක්ෂා කරයි; සීමාව ඉතිරි කරන අපේක්ෂා ශරීරයක් ලිඛිත විකෝඩනය මතකය බෙදීමට ඉහින් ප්‍රතික්ෂේප වේ.
- ප්‍රතිකාර ස්‍රාවය HTTP චංක්‍ය ශරීරය තුළ ස්පෂ්ට ෆ්‍රේම්-විච්ඡේදනය `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` භාවිතා කරයි; හමුල් අංක 1 ඉඟට, 0 බැච්-තානා ප්‍රෝටෝකෝල දෝෂ සඳහා ඉවත් කර ඇත; විශ්ලේෂණය සම්ප්‍රේෂණ පිටත කපන මායිම් මත රඳා නොපවතී; විචල්‍ය-දිග පූර්ණසංඛ්‍යා සංක්ෂිත LEB128 භාවිතා කර, පූර්ණසංඛ්‍යා පළල ඉතිරි කරන හෝ අතිරික්ත අක්ෂර මත තහංචි සංකේතයක් භාවිතා කරන ඒවා ප්‍රෝටෝකෝල දෝෂ ලෙස ප්‍රතික්ෂේප වේ.
- ෆ්‍රේම්-විච්ඡේදනය ප්‍රතිකාර බෆරය සෘජුවම උරා ගනී, ගාලය පිටපත් නොකරයි; අදාළයාට පැමිණි අනුපිළිවෙලට ෆ්‍රේම් එකින් එක කියවිය හැක; විකෝඩනය අසාර්ථක වූ විට අදාළයාගේ සංචාලකය චලනය නොවේ.
- තත්ත්ව කෝඩ් සාර්ථකත්වය, ස්‍රිත අයිටම්, ස්‍රාව අවසන්, ව්‍යාපාර දෝෂ, කැප්චා, ඇතුළත් නොවී, අයිතිය නොමැති, සීමා, ෆන්‍ක්ෂන් නොමැති, ආදාන දෝෂ, බැච් සීමාව ඉතිරි, අභ්‍යන්තර දෝෂ සහ මැදියම් දෝෂ ආවරණය කරයි.
- දෝෂ ආකෘතිය ෆ්‍රේම්වර්ක් තත්ත්ව සහ ශක්තිමත්-ප්‍රභේද ව්‍යාපාර දෝෂ වෙන් කරයි; ව්‍යාපාර දෝෂ `?` මගින් ස්වයංක්‍රීයව පරිවර්තනය කළ හැක, තත්ත්ව කෝඩ් එකලස්ව නැවත දිය හැක හෝ කෝඩ් කළ ගාලය සමඟ දිය හැක, ඉවත්කරුණ්‍යෙන් ලැබෙන තත්ත්වය ද ඕනෑම ව්‍යාපාර දෝෂ ප්‍රභේදයකට පරිවර්තනය කළ හැක.
- එකම බැච් එකක සමාන්තර උප-හමුල් අපේක්ෂා ප්‍රායෝගිකය බෙදාගනී. ස්වාධීන ඉවත්කරන්නන් ප්‍රභේදයට අනුව කැූෂ් කරයි; එකම ප්‍රභේදයක් ඉවත් කරන උප-හමුල් කිහිපයක් එකවර ක්‍රියාත්මක වන විට `from_ctx` එකවරක් පමණක් ධාවනය වන අතර, අනිත් සියල්ල ප්‍රතිඵලය බෙදාගනී; අසාර්ථකත්වය ද බෙදාගනී, ඉවත්කරන කාර්යය ඉවත් වන විට අපේක්ෂා කරන්නන් දෝෂයක් ලබා ගනී, සදහා රැඳී නොතැරේ.
- `Ctx::attr` මැදියම් විසින් පිහිටුවූ අපේක්ෂා ගුණාංග ප්‍රදර්ශනය කරයි; බාහිර `Extract` අවබෝධයන් ඒ අනුව ගුණාංග කියවයි, න්‍යසූලය ව්‍යාපාර ප්‍රභේද කිසිවක් හඳුනාගත යුතු නොවේ. උපාංග Cookie, කැප්චා සහ විශ්වාස කළ ක්ලයන්ට් IP අනුවයෙන් [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) සහ [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) වල ඇත.
- ශීර්ෂ-ලිඛක බාධකය සංගනන-කාල ලෙසින් සලකුණු කරයි: බැච් එකක ශීර්ෂ-ලිඛක හමුල් නොමැති විට ප්‍රතිකාර ශීර්ෂය වහාම යවයි; ශීර්ෂ-ලිඛක හමුල් ඇත්ත්ව පළමුව සියලු උප-හමුල් සමාන්තරව ධාවනය කර, සාමාන්‍ය හමුල්වල ප්‍රතිඵල ෆ්‍රේම් අලෙවියට සුරැකයි, අවසාන ශීර්ෂ-ලිඛක හමුල් අවසන් වන විට ප්‍රතිකාර ශීර්ෂය ඒකක කර එකවරින් ආරෝපණය කරයි. බාධකය හමුල් පිටවැස්සාගේ `Drop` මගින් විසඳයි; ශීර්ෂ-ලිඛක හමුල්ක් panic වූ හෝ ඉවත් වූ විටත් ප්‍රතිකාර ශීර්ෂය ආරෝපණය කළ හැක.
- හමුලක් අවසන් ෆ්‍රේම් පසුින් වැසේ, පසුව නැවත යැවූ දේ නොසලකා හැරේ.
- සේවාදායක ස්‍රිත අන්තර්මුඛය `StreamTx` මගින් අඛණ්ඩව අයිටම් යවයි; ක්ලයන්ට් විසඳීමෙන් පිළිබිඹු සහනය වැසුණු විට, යැවීම වහාම දෝෂයක් ලබා දේ, ව්‍යාපාර කාර්යයෙන් පිවිසා යන්නට හැක.
- සියලු තත්ත්ව `Rc`, `Cell` සහ `RefCell` භාවිතා කරයි; කර්ණ්‍ය-ප්‍රතික ලොක්, පරමාණුක ක්‍රියා හෝ බින්දු-පෝට්ඩි future යුතු නොවේ.

## භාවිතය

පහත උදාහරණ `examples/rpc.rs` ට අනුරූපයි.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// ප්‍රදර්ශක බෙදුම්කරු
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

// බැච් එකකට ඇතුළත් පරිශීලකයා ඉවත් කිරීම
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

// ව්‍යාපාර දෝෂ ප්‍රදර්ශනය
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// ව්‍යාපාර ෆන්‍ක්ෂන්: `?` ඉවත්කරුණ්‍ය තත්ත්වය `Result<_, BizErr>` වෙත පාර්ශ්විකව යැවේ
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// UTF-8 පරාමිතියක් ප්‍රතිබිම්බිතය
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

`Extract::from_ctx` crate එකේ `Result` ලබා දේ, `Ctx::extract` `StatusErr` ලබා දේ; ස්ථාන දෙකේ පරිවර්තනයෙන් ව්‍යාපාර ෆන්‍ක්ෂන් `Result<T>` හෝ `Result<T, BizErr>` ආපසු දුන් ඕනෑම අවස්ථාවක `?` මගින් සෘජුව පාර්ශ්වික කළ හැක.

## අන්තර්මුඛ

- `RpcHandler`: `writes_head` සහ `call`, ජනනය කළ කෝඩයෙන් සෑම ෆන්‍ක්ෂන් කාණ්ඩයකම බෙදීම ක්‍රියාත්මක වේ.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; `Handler` ක්‍රියාත්මක කර, `Router::put` වෙත සෘජුව අල්ලා, මැදියම් තාරුණිති තවදුරටත් එකතු කළ හැක.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` සහ `Ext`: ස්වාධීන ඉවත්කරුන්ගේ ගිවිසුම සහ ව්‍යාපාර ෆන්‍ක්ෂන්වලට ඇති පැකිං ප්‍රභේද.
- `SetHeader`: ප්‍රතිකාර ශීර්ෂ එකතු කිරීම සහ තත්ත්ව කෝඩ් ආවරණය. `SetCookie`: Cookie එකතු කිරීම.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, `StreamItem` ෆ්‍රේම් යැවීම.
- `State`, `ApiErr`, `StatusErr`, `Result`: තත්ත්ව කෝඩ්, දෝෂ භාරකරු, ඉවත්කරුණ්‍ය තත්ත්වය සහ ප්‍රතිඵල භේද.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` සහ `decode_frame_li`: ප්‍රතිකාර ෆ්‍රේම්-විච්ඡේදන කෝඩ්/විකෝඩනය, අතරතුර `FrameRef` මූල බෆරය ශුන්‍ය-පිටපත් උරා ගනී.
- `CallLi` සහ `RpcCfg`: අපේක්ෂා බැච් සහ සංඛ්‍යා, දිග, මූල අපේක්ෂා ශරීරය සීමා.
