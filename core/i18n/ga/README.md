# hio_api_core

Croí RPC próiseála bhaiseach sruthaithe, bunaithe ar rithsheastáin aonchroí hio agus ar [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), tógtha ar [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Iarratas PUT aonair iolraíonn baisc glaochanna atá códaithe in icode. Riteann an freastalaí gach fho-glaoin go comhuaineach ar an gcroí a ghlac an nasc, agus scríobhann sé na torthaí isteach i sruth freagartha le frámaí soiléire de réir ord a gcríochnaithe; is féidir le glaoch aonair sonraí a bhrú go leanúnach freisin. Nuair a bhíonn glaoch a scríobhann ceanntaisc sa bhaisc, coinnítear ceanntaisc an fhreagartha go dtí go gcríochnóidh an glaoch deireanach atá ag scríobh ceanntaisc, ansin éarlófar iad uile in aon chéim amháin.

## Príomhthréithe

- Is é `CallLi` corp an iarratais; tugann na liostaí comhpháirteacha ar leith ord na nglaoch, uimhir an fheidhme, agus paraiméadair ionchuir códaithe in icode. Le linn an déchódaithe, seiceáiltear go bhfuil fadanna comhionann, go bhfuil ord na nglaoch neamh-nol agus gan dul ar ais, agus go bhfuil líon na mbaiseach agus srianta beiteanna comhlíonta; diúltófar do chorp iarratais a sháraíonn srianta sula ndéanfaí cuimhne a leithdháil don déchódú colúnach.
- Úsáideann an sruth freagartha frámaí soiléire `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` laistigh de chorp bloic HTTP; toscheann ord na nglaoch ó 1, agus glactar 0 chun earráidí prótacail ar leibhéal na mbaiseach; ní bhraitheann an t-éavóiriú ar theorainneacha pacáistí sraithe tarchuir; úsáidtear LEB128 dlúth do shlánuimhreacha fad-athraitheach, agus diúltófar do chódú a sháraíonn leithead an tslánuimhreacha nó a úsáideann beith iomráiteacha i bhfoirm neamh-íosúil mar earráid phrótacail.
- Glacann an t-éavóiriú frámaí go díreach leis an mbufr freagartha gan an t-ábhar a chóipeáil; is féidir leis an nglaoithigh na frámaí a léamh ceann ar cheann de réir ord a dtíoc; má theipeann ar an ndéchódú, ní chuardaíonn sé imréiteach an nglaoighigh.
- Clúdaíonn códanna stádais: rath, ionad sruthaithe, deireadh srutha, earráid ghnó, cód fíora, gan logáil isteach, gan ceada, srian ráta, feidhm gan bheith ann, earráid pharaiméadair, sárú srianta bhaiseach, earráid ghintreach, agus earráid mheadain.
- Idirdhealaíonn an tsamhail earráide stádais an fhreicil ó earráidí ghnó láidirchineál; is féidir earráidí ghnó a thiontú go huathoibríoch le `?`, is féidir cód stádais a thabhairt ar ais gan aonábhar nó le habhar códaithe, agus is féidir stádais a thugann aisghabhálaí ar ais a thiontú chuig haon chineál earráide ghnó.
- Roinneann na fho-glaoinneacha comhuaineacha sa bhaisc chéanna comhchiall an iarratais. Stóráiltear aisghabhálaithe saincheaptha de réir chineáil; nuair a aisghabhann glaoinneacha ilchionach an cineál céanna ag an am céanna, ní dhéantar `from_ctx` ach uair amháin, fanann na cinn eile agus úsáideann siad an toradh arís; déantar úsáid as teip arís, agus nuair a chuirtear deireadh le tasc aisghabhairt, faigheann na cinn a bhí ag fanacht earráid seachas fanacht gan cheart.
- Nochtann `Ctx::attr` airíonna iarratais a ghréasann mheadán; léann curthaígn aisghabhairt seachtrach `Extract` na hairíonna sin, agus ní gá don chroí aon réimse ghnó a aithint. Tá Cookie gléasra, cód fíora, agus IP cliant iontaofa ar fáil faoi seach i [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) agus [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Marcáiltear bacainn ceanntaisc de réir shainneoidh comhchlárúcháin: nuair nach bhfuil glaoch atá ag scríobh ceanntaisc sa bhaisc, éarlófar ceanntaisc an fhreagartha láithreach; nuair atá ann, ritear gach fho-glaoin go comhuaineach ar dtús, coinnítear frámaí toradh na dglaochanna gnáth go sealadach, agus nuair a chríochnóidh an glaoch deireanach atá ag scríobh ceanntaisc, cuitear ceanntaisc an fhreagartha in aige agus éarlófar in aon chéim amháin. Réitíonn `Drop` an tseoladóra glaon an bhacainn; fiú má mhothaíonn glaoch ceanntaisc panic nó má chuirtear deireadh leis, éarlófar ceanntaisc an fhreagartha fós.
- Dúnnaíonn an glaoch tar éis an fhráma críochnaigh; déantar neamhaird ar sheoladh aon-réamhach ina dhiaidh sin.
- Seolann comhéadan sruthaithe an fhreastalaí ionaid go leanúnach trí `StreamTx`; nuair a bhriseann an t-úsáideoir an nasc agus a dhúnnaíonn an t-ardán bunúsach, faighireann an seoladh earráid láithreach, agus is féidir leis an tasc ghnó amhaint.
- Úsáidtear `Rc`, `Cell` agus `RefCell` do gach staid; ní thugtar aon ghlús idirghearrtha, oibreoidí atómacha, ná todhchaí ghobhtaithe isteach.

## Úsáid

Freagraíonn an samhaltas seo do `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Sampla den dáileoir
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

// Aisghabh an t-úsáideoir logáilte uair amháin in aghaidh an bhaiseach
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

// Sampla d'earráid ghnó
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Feidhm ghnó: cuireann `?` staid an aisghabhálaí tríd go `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Aithscaoileann paraiméadar UTF-8 amháin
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

Tugann `Extract::from_ctx` ar ais `Result` an chrate, agus tugann `Ctx::extract` ar ais `StatusErr`; leiseann an dá thiontú seo feidhmeanna ghnó `?` a úsáid go díreach chun staid a chur tríd, bíodh siad ag tabhairt `Result<T>` nó `Result<T, BizErr>` ar ais.

## Comhéadain

- `RpcHandler`: `writes_head` agus `call`, a chuirann cód giniúna in oiriúnú chun gach grúpa feidhme a dháileáil.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; léiríonn sé `Handler`, greamaítear é go díreach le `Router::put`, agus is féidir ciseacha mheadán a chur leis ina dhiaidh sin.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` agus `Ext`: conradh aisghabhálaí saincheaptha agus cineál ghlóige do fheidhmeanna ghnó.
- `SetHeader`: cuir ceanntaisc freagartha leis agus scrios cód stádais. `SetCookie`: cuir Cookie leis.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, chun fráma `StreamItem` a sheoladh.
- `State`, `ApiErr`, `StatusErr`, `Result`: códanna stádais, iompróirí earráide, staid aisghabhálaí, agus ainmneacha eile do thorthaí.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` agus `decode_frame_li`: códú agus déchódú frámaí an fhreagartha, áit a n-úsáideann `FrameRef` an bhufr foinse gan cóipeáil.
- `CallLi` agus `RpcCfg`: baisc iarratais agus srianta ar líon, fad, agus corp iarratais bunaidh.
