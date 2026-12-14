# hio_api_core

Kiini cha RPC cha uchakataji wa mikusanyiko kwa mtiririko, kinachotegemea runtime ya kiini kimoja ya hio na [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), kilijengwa juu ya [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Ombi moja la PUT hubeba mkusanyiko wa miitiko iliyosimbwa kwa icode. Upande wa seva unatekeleza miitiko yote midogo kwa wakati mmoja kwenye kiini kilichopokea muunganisho, na kuandika matokeo katika mtiririko wa majibu wenye fremu zilizoainishwa wazi kwa mpangilio wa ukamilishaji; ombi moja linaweza pia kuendelea kutuma data. Ikiwa mkusanyiko una miitiko ya kuandika vichwa vya majibu, vichwa hivyo hutarajia hadi ombi la mwisho la kuandika kichwa kukamilika kabla ya kutumwa kwa pamoja.

## Sifa kuu

- Mwili wa ombi ni `CallLi`; orodha ya sambamba hutoa namba ya mpangilio wa ombi, namba ya utendaji na hali halzi zilizosimbwa kwa icode. Wakati wa kufasiri, huangaliwa kuwa urefu unaendana, namba za mpangilio si 0 wala hazirudiwi, na idadi ya mikusanyiko pamoja na kikomo cha baiti zimezingatiwa; miili ya maombi inayozidi vikomo hukataliwa kabla ya ugawaji wa kumbukumbu wa ufasiri wa safu.
- Mtiririko wa majibu hutumia fremu zilizoainishwa wazi ndani ya sehemu iliyogawanywa ya HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`. Namba za mpangilio wa miitiko huanzia 1, huku 0 ikihifadhiwa kwa makosa ya kitendaji ya kiwango cha mkusanyiko; ufasiri hautegemei mipaka ya kugawanya pakiti ya tabaka la uwasilishaji. Nambari zenye urefu unaobadilika hutumia LEB128 iliyopakwa; ufasiri usio wa urefu unaofaa au ule unaotumia baiti zisizohitajika hukataliwa kama kosa la kitendaji.
- Ufasiri wa fremu hutumia moja kwa moja kumbukumbu ya majibu bila kunakili mizigo; upande unaomita unaweza kusoma fremu moja baada ya nyingine kwa mpangilio wa kuwasili. Ikiwa ufasiri hushindwa, kiashiria cha upande unaomita hakihamishwi.
- Simbo la hali linahusu mafanikio, kipande cha mtiririko, mwisho wa mtiririko, kosa la biashara, msimbo wa uthibitishaji, kutokuwa na uingiliaji, kukosa ruksa, udhibiti wa kasi, kutokuwapo kwa utendaji, hitilafu za hali halzi, kuzidi kikomo cha mkusanyiko, hitilafu ya ndani na hitilafu za middleware.
- Mtindo wa makosa hutofautisha hali ya fremeworki na makosa ya biashara yenye aina kali; makosa ya biashara yanaweza kubadilishwa kiotomatiki kwa `?`, na simbo la hali linaweza kurudishwa moja kwa moja au kubeba mizigo iliyosimbwa. Hali inayorudishwa na chujio pia inaweza kubadilishwa kuwa aina yoyote ya kosa la biashara.
- Miitiko midogo inayotekelezwa kwa wakati mmoja katika mkusanyiko mmoja hushirika muktadha wa ombi. Vichujio vya kawaida huhifadhiwa kulingana na aina; ikiwa miitiko midogo kadhaa inachukua aina ileile kwa wakati mmoja, `from_ctx` hutekelezwa mara moja tu, na mingine inasubiri na kutumia upya matokeo hayo. Hitilafu pia hutumiwa upya; ikiwa kazi ya uchukuzi inafutwa, wale wanaosubiri hupokea hitilafu badala ya kubaki wakisubiri milele.
- `Ctx::attr` hufichua sifa za ombi zilizosakinishwa na middleware, na utekelezaji wa nje wa `Extract` unaweza kusoma sifa hizo; kiini hakihitaji kuelewa uga wowote wa biashara. Cookie za kifaa, misimbo ya uthibitishaji na IP za vifaa vinavyoaminika ziko katika [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) na [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw), mtawalia.
- Kizuizi cha kuandika vichwa huashiriwa kwa saini ya wakati wa kutungwa: ikiwa mkusanyiko hauna miitiko ya kuandika vichwa, vichwa vya majibu hutumwa mara moja; ikiwa kuna miitiko ya kuandika vichwa, miitiko yote midogo hutekelezwa kwanza kwa wakati mmoja, na fremu za matokeo ya miitiko ya kawaida huhifadhiwa kwa muda. Baada ya ombi la mwisho la kuandika kichwa kukamilika, vichwa vya majibu huvunjikwa pamoja na kutumwa kwa wakati mmoja. Kizuizi hiki hahesabiwa na `Drop` ya mtumaji wa miitiko; hata ikiwa ombi la kuandika kichwa linashindwa au lifutwe, vichwa vya majibu bado hutumwa.
- Ombi hufungwa baada ya fremu ya mwisho; maombi yoyote ya kurudia yanayotumwa baadaye hupuuzwa.
- Kiolesura cha mtiririko cha upande wa seva hutuma vipande kwa mfululizo kupitia `StreamTx`; ikiwa upande wa mteja unakatika na kufunga njia ya chini, utumaji hurudisha hitilafu mara moja, na kazi za biashara zinaweza kuondoka.
- Hali zote hutumia `Rc`, `Cell` na `RefCell`, bila kuingiza kufuli kati ya viini, operesheni za atomiki wala future zilizopakwa.

## Matumizi

Mfano ufuatao unaendana na `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Onyesho la mgawaji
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

// Chukua mtumiaji aliyeingia mara moja kwa kila mkusanyiko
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

// Onyesho la makosa ya biashara
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Utendaji wa biashara: `?` huhamisha hali ya chujio moja kwa moja kuwa `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Rudisha kigezo kimoja cha UTF-8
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

`Extract::from_ctx` hurudisha `Result` ya crate, huku `Ctx::extract` ikirudisha `StatusErr`; mabadiliko haya mawili yanaruhusu utendaji wa biashara utumie `?` moja kwa moja kuhamisha matokeo, iwe yamerudishwa kama `Result<T>` au `Result<T, BizErr>`.

## Kiolesura

- `RpcHandler`: `writes_head` na `call`; msimbo uliotengenezwa hutekeleza ugawaji wa kila seti ya utendaji.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; hutekeleza `Handler` na inaweza kuunganishwa moja kwa moja kwenye `Router::put`, huku ikiendelea kuongezewa tabaka za middleware.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` na `Ext`: mkataba wa vichujio vya kawaida na aina za kuzungushia utendaji wa biashara.
- `SetHeader`: huongeza vichwa vya majibu na kubadilisha simbo la hali. `SetCookie`: huongeza Cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, hutuma fremu ya `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: simbo la hali, chombo cha hitilafu, hali ya chujio na jina lingine la matokeo.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` na `decode_frame_li`: ufasiri na uundaji wa fremu za majibu; `FrameRef` huchukua kumbukumbu ya chanzo bila kunakili.
- `CallLi` na `RpcCfg`: mkusanyiko wa maombi pamoja na kikomo cha idadi, urefu na mwili wa ombi la awali.
