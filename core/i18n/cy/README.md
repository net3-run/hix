# hio_api_core

Wedi'i adeiladu ar y rhaglen weithredu un-gronyn hio a chraidd RPC swp ffrydiol o [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), ar ben [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Mae un cais PUT yn cludo swp o alwadau wedi'u codio mewn icode. Mae'r gweinydd yn gweithredu'r holl is-alwadau ar yr un pryd ar y gronyn a dderbyniodd y cysylltiad, ac yn ysgrifennu'r canlyniadau i ffryd ateb wedi'i fframio'n eglur yn nhrefn cwblhau; gall alwadau unigol hefyd wthio data'n barhaus. Pan fydd y swp yn cynnwys alwadau sy'n ysgrifennu pennodion ateb, caiff y pennodion eu dal nes bod yr alwad olaf sy'n ysgrifennu pennodion wedi gorffen, ac yna'u hanfon gyda'i gilydd.

## Prif Nodweddion

- Mae corff y cais yn `CallLi`; mae rhestrau cyfochrog yn darparu rhif dilyniant yr alwad, ID y ffwythiant, a'r dadleuon mewnbwn wedi'u codio mewn icode, yn y drefn honno; pan dechoddi, gwirio bod eu hydau'n cyfateb, bod rhifau dilyniant yr alwadau'n fwy na sero ac yn unigryw, a bod cyfrif y swp a'r terfyn baitau yn cael eu parchu; caiff corff cais sy'n gororwchdo'r terfyn ei wrthod cyn i ddechoddi colofnol neilltuo cof.
- Mae'r ffryd ateb yn defnyddio fframio eglur o fewn corff wedi'i rannu'n darnau HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; mae rhifau dilyniant yr alwadau'n dechrau o 1, gyda 0 wedi'i neilltuo ar gyfer camgymeriadau protocol ar lefel y swp; nid yw'r dechoddi yn dibynnu ar ffiniau pecynnau'r haen gludo; mae cyfanrifau hyd amrywiol yn defnyddio LEB128 cydlyn, ac mae codiadau anghyfanrwydd sy'n fwy na lled y cyfanrif neu'n defnyddio baitau gormodol yn cael eu gwrthod fel camgymeriadau protocol.
- Mae dechoddi fframiau'n benthyg y buffr ateb yn uniongyrchol heb gopïo'r llwythi, gan alluogi galwyr i ddarllen fframiau yn nhrefn eu cyrraedd. Os methu â dechoddi, ni chaiff cyrchwr y galwr ei symud ymlaen.
- Mae codau statws yn cwmpasu llwyddiant, cofrestriad ffrydio, diwedd ffryd, camgymeriad busnes, cod dilyswch, heb ddilysu, heb awdurdodi, cyfradd wedi'i chyfyngu, ffwythiant heb ei chael, mewnbwn annilys, terfyn swp wedi'i gorgyffwrdd, camgymeriad mewnol, a chamgymeriad meddalwedd ganol.
- Mae'r model camgymeriad yn gwahaniaethu rhwng statws y fframwaith a chamgymeriadau busnes â theip cryf. Gellir trosi camgymeriadau busnes yn awtomatig gyda `?`; gellir dychwelyd codau statws yn berthnasau neu gyda llwyth wedi'i godi. Gellir hefyd drosi statws a ddychwelir gan echdynnwyr i unrhyw fath o gamgymeriad busnes.
- Mae isgaision cydweithredol yn yr un batch yn rhannu'r cyswllt gofyniad. Caiff asgellwyr addasol eu caisio yn ôl math: pan fydd sawl isgais yn echdynnu'r un math ar yr un pryd, dim ond unwaith y rhedegir `from_ctx` ac mae'r lleill yn aros i aildefnyddio'r canlyniad. Mae methiannau hefyd yn cael eu rhannu; os caiff y dasg echdynnu ei chanslo, mae'r rhai sy'n aros yn derbyn y gwall yn hytrach na pharhau'n ddiddiwedd.
- Mae `Ctx::attr` yn datgelu nodweddion gofyniad a osodir gan wasanaethau canol, fel bod gweithrediadau `Extract` allanol yn gallu'u darllen heb fod angen i'r kernel wybod am unrhyw feysydd busnes. Darperir cwcis dyfais, codau gwirio, ac IPs cleientiau hyderus gan [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha), a [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) yn y drefn honno.
- Caiff y barier ysgrifennu penawd ei nodi ar adeg cyfansoddi gan y sain: os nad oes yna alwadau ysgrifennu penawd yn y batch, anfonir penawdau ymateb ar unwaith. Os oes, gweithredir pob isgais yn gydweithredol yn gyntaf, caiff fframiau canlyniad o alwadau arferol eu dal, ac pan fydd yr olaf o'r alwadau ysgrifennu penawd yn gorffen, cyfunir y penawdau a'u rhyddhau mewn un tro. Caiff y barier ei ddatrys gan `Drop` y sendwr alwad, felly caiff y penawdau eu rhyddhau hyd yn oed os yw alwad ysgrifennu penawd yn panicio neu'n cael ei ganslo.
- Mae alwad yn cael ei chau ar ôl ei ffram terfynu; caiff anfonion deublyg dilynol eu hanwybyddu.
- Mae'r rhyngwyneb ffrydio ochr gweinydd yn anfon cofnodion yn barhaus trwy `StreamTx`; pan fydd dadgysylltu cleient yn cau'r sianel sylfaenol, mae'r anfon yn dychwelyd gwall ar unwaith, gan ganiatáu i'r gwaith busnes allan.
- Mae pob cyflwr yn defnyddio `Rc`, `Cell`, a `RefCell`; nid oes cloeon croes-core, gweithrediadau atomig, na futures wedi'u blwch yn cael eu cyflwyno.

## Defnydd

Mae'r enghraifft isod yn cyfateb i `examples/rpc.rs`.

```rust
Defnyddio `from_utf8` o `core::str`
Defnyddio `Rc` o `std::rc`

use hio::rt::{Runtime, current_net_core};
Defnyddio `Ctx`, `Extract`, `FrameTx`, `Result`, `RpcHandler`, `RpcService`, `SetCookie`, a `State` o `hio_api_core`
use hio_srv::{Router, Server};

// Yn dangos y dosbarthwr
Strwythur `Api`

Gweithrediad `RpcHandler` ar gyfer `Api`
  Ffyniant `writes_head` sy'n dychwelyd `bool`
    Yn gwirio a yw `func_id` yn hafal i 2
  }

  Ffyniant `call` asincron
    Cyfeiriad at `self`
    ctx: Rc<Ctx>,
    ID swyddogaeth fel `u32`
    ID alwad heb ei ddefnyddio (`u32`)
    Argumaint fel `Vec<u8>`
    Sendwr fframiau (`FrameTx`)
  ) {
    Damcaniaethu ar `func_id`
      1 => {
        Ymateb gyda `echo` ar yr `arg`
      }
      2 => {
        Creu a gosod cwcis newydd gyda `Rc` wedi'i glonio
        Ymateb `ok` gyda neges "signed in"
      }
      3 => {
        let stream = tx.stream_tx::<u32>();
        Chwilio dros y tri gwerth
          Os yw anfon yn methu, gwrthod
            Gwrthod y ffyniant
          }
        }
        Ymateb ffrydio gyda `Ok(())`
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

// Tynnu'r defnyddiwr sydd wedi mewngofnodi unwaith ym mhob swp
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

// Dangos camgymeriadau busnes
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Ffwythiant busnes: mae `?` yn gyrchu statws y tynnyddwr i `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Adlewyrchu paramedr UTF-8 yn ôl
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

Mae `Extract::from_ctx` yn dychwelyd `Result` y crate; mae `Ctx::extract` yn dychwelyd `StatusErr`. Mae'r ddau drawsnewidiad yn caniatáu i ffwythiant busnes ddefnyddio `?` i gyrchu camgymeriadau'n uniongyrchol, pa un ai mae'n dychwelyd `Result<T>` neu `Result<T, BizErr>`.

## Rhyngwynebau

- `RpcHandler`: `writes_head` a `call`; mae'r cod a gynhyrchir yn gweithredu dosbarthu ar gyfer pob grŵp ffwythiant.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; yn gweithredu `Handler` a gellir ei fowntio'n uniongyrchol ar `Router::put` gyda haenau meddalwedd canol ychwanegol wedi'u stacio ar ei ben.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` ac `Ext`: y contract ar gyfer tynnyddwyr addasadwy a math cawsmer ar gyfer ffwythiannau busnes.
- `SetHeader`: yn ychwanegu pennod ymateb a'n drosi'r cod statws. `SetCookie`: yn ychwanegu cwc.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, sy'n anfon ffrâm `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: codau statws, cludwyr camgymeriadau, statws y tynnyddwr, a chyfnewidlyrau canlyniad.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, a `decode_frame_li`: codio/dadcod ffrâm ymateb, lle mae `FrameRef` yn benthyg y buffer ffynhonnell heb gopïo.
- `CallLi` ac `RpcCfg`: swp gofynion gyda therfynau ar nifer y galwadau, hyd, a maint corff y gofyniad crai.
