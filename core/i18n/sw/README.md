# hio_api_core

Imejengwa juu ya mfumo wa hio single-core na kernel ya RPC ya mikusanyiko inayomiminika kutoka [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), chini ya [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Ombi moja la PUT hubeba mkusanyiko wa maitamko yaliyosimbwa kwa icode. Seva hutekeleza kwa wakati mmoja maitamko yote madogo kwenye kiini kilichokubali muunganisho na kuandika matokeo kwenye mkondo wa majibu wenye fremu zilizowekwa wazi kwa mpangilio wa ukamilishaji; maitamko binafsi pia yanaweza kuendelea kutuma data. Mkusanyiko unapojumuisha maitamko yanayoandika vichwa vya majibu, vichwa hivyo hudaiwa hadi maitamko ya mwisho yanayoandika vichwa yapo, kisha kutumwa pamoja.

## Sifa Kuu

- Mwili wa ombi ni `CallLi`; orodha sambamba hutoa mtambuka wa maitamko, utambulisho wa kazi, na hoja za ingizo zilizosimbwa kwa icode; wakati wa kufasiri, inathibitishwa kuwa urefu wake unalingana, nambari za mtambuka wa maitamko si sifuri na ni za kipekee, na kwamba idadi ya mkusanyiko na kikomo cha baiti zinaheshimiwa; mwili wa ombi uliozidi kikomo hukataliwa kabla ya ufafuzi wa sakafu kuanza kugawia kumbukumbu.
- Mkondo wa majibu hutumia fremu zilizowekwa wazi ndani ya mwili wa HTTP uliogawanywa vipande: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; nambari za mtambuka wa maitamko huanzia kwenye 1, huku 0 ikihifadhiwa kwa makosa ya itifaki ya kiwango cha mkusanyiko; ufafuzi hautegemei mipaka ya pakiti ya tabaka la usafirishaji; nambari zenye urefu unaobadilika hutumia LEB128 iliyopakwa kwa ukaribu, na misimbisho isiyo ya kiwango cha chini inayozidi upana wa nambari au kutumia baiti zisizo za lazima hukataliwa kama makosa ya itifaki.
- Ufafuzi wa fremu hutumia moja kwa moja kumbukumbu ya majibu bila kunakili mizigo, hivyo kuwawezesha watoa maombi kusoma fremu kwa mpangilio wa kuwasili. Kama ufafuzi unashindwa, kura ya mtoa ombi haendelezi mbele.
- Simu za hali zinajumuisha mafanikio, kuingia kwenye mtiririko, mwisho wa mtiririko, kosa la biashara, msimbo wa uthibitishaji, kutokuwa na uthibitishaji, kutokuwa na ruhusa, kushindwa kwa kiwango cha maombi, kutowekana kwa kazi, ingizo lisilofaa, kuzidi kikomo cha mkusanyiko, kosa la ndani, na kosa la middleware.
- Mfumo wa makosa hutofautisha hali za fremeweka na makosa ya biashara yenye aina thabiti. Makosa ya biashara yanaweza kugeuzwa kiotomatiki kwa `?`; simu za hali zinaweza kurudishwa zikiwa zimepelekwa moja kwa moja au zikiwa na mzigo uliosimbwa. Hali inayorudishwa na vichujaji pia inaweza kugeuzwa kuwa aina yoyote ya kosa la biashara.
- Vitendaji vidogo vinavyofanywa kwa wakati mmoja ndani ya batch moja vinashiriki muktadha wa ombi. Vichujio maalumu vinahifadhiwa kwa aina: vitendaji vidogo vingi vinapochuja aina ileile kwa wakati mmoja, `from_ctx` hutekelezwa mara moja tu, na vingine vinasubiri kutumia tena matokeo hayo. Hitilafu pia hushirikiwa; kama kazi ya uchujaji inafutwa, wale wanaosubiri hupokea hitilafu badala ya kubaki wakisubiri milele.
- `Ctx::attr` hufichua sifa za ombi zilizowekwa na middleware, hivyo utekelezaji wa nje wa `Extract` unaweza kuzisoma bila kernel kuhitaji kujua kuhusu viwanja vyoyote vya kibiashara. Viweko vya kifaa, misimbo ya uthibitisho, na IP za wateja waaminifu hutolewa na [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha), na [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) mtawalia.
- Kizuizi cha kuandika vichwa huwekwa wakati wa kutungua programu kwa kutumia saini: ikiwa batch hauna vitendaji vinavyoandika vichwa, vichwa vya jibu hutumwa mara moja. Ikiwa kuna, vitendaji vidogo vyote hutekelezwa kwanza kwa wakati mmoja, fremu za matokeo kutoka vitendaji vya kawaida huhifadhiwa, na kama kitendaji cha mwisho cha kuandika vichwa kinapokamilika, vichwa huvunjikwa pamoja na kutolewa kwa mara moja. Kizuizi hicho hujazwa wakati wa `Drop` ya mtumaji wa kitendaji, hivyo vichwa bado hutolewa hata kama kitendaji cha kuandika vichwa kinapata hitilafu au kifutwa.
- Kitendaji hufungwa baada ya fremu yake ya kumalizika; maumisho yanayofuata yanayotumwa tena hupuuzwa.
- Kiolesura cha mtiririko upande wa seva huendelea kutuma vigezo kupitia `StreamTx`; mteja anapofutwa na kufunga chaneli ya msingi, utumaji hurejesha hitilafu mara moja, hivyo kuiruhusu kazi ya kibiashara kumalizika.
- Hali zote hutumia `Rc`, `Cell`, na `RefCell`; hakuna kufuli za kati ya viini, shughuli za atomiki, wala futures zilizofungwa katika boksi zinazowezeshwa.

## Matumizi

Mfano ulio hapa chini unalingana na `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Inaonyesha kigawanyaji cha ombi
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

// Inatoa mtumiaji aliyeweka jina mara moja kwa kila kundi la ombi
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

// Inaonyesha makosa ya biashara
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Faini ya biashara: `?` hueneza hali ya chujio kwenye `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Inarudisha tena thamani ya UTF-8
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

`Extract::from_ctx` hurudisha `Result` ya crate; `Ctx::extract` hurudisha `StatusErr`. Ubadilishaji wote huwezesha faini ya biashara kutumia `?` kueneza makosa moja kwa moja, iwe inarudisha `Result<T>` au `Result<T, BizErr>`.

## Vichaguzi

- `RpcHandler`: `writes_head` na `call`; msimbo uliotengenezwa hutekeleza kutawanyaji kwa kila kundi la faini.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; hutekeleza `Handler` na inaweza kuwekwa moja kwa moja kwenye `Router::put` pamoja na tabaka zaidi za middleware zilizowekwa juu.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` na `Ext`: mkataba wa vichujio maalum na aina ya kizidili kwa faini za biashara.
- `SetHeader`: huongeza vichwa vya jibu na kubadilisha msimbo wa hali. `SetCookie`: huongeza cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, ambayo hutuma fremu ya `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: misimbo ya hali, vinyongo vya makosa, hali ya chujio, na majina ya mfupi ya matokeo.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, na `decode_frame_li`: uandikishaji/udekodishaji wa fremu za jibu, ambapo `FrameRef` hukopa kumbukumbu ya chanzo bila nakala.
- `CallLi` na `RpcCfg`: kundi la ombi lenye mipaka ya idadi ya miito, urefu, na ukubwa wa mwili wa ombi la asili.
