# hio_api_core

Tógtha ar an rithchlár aon-chroí hio agus ar chroílár RPC sraithe sruthaithe ó [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), os cionn [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Tugann iarratas PUT amháin le chéile sraith glaochanna atá códaithe in icode. Feidhmíonn an freastalaí na fo-glaochanna go léir go comhuaineach ar an gcroí a ghlac an nascadh agus scríobhann sé na torthaí isteach i sruth freagartha frámaithe go sainráite de réir ord na gcomhlánuithe; is féidir le glaochanna aonair sonraí a bhrú go leanúnach freisin. Nuair a bhíonn glaochanna inar scríobhtar ceannteidil freagartha sa sraith, coinnítear na ceannteidil go dtí go gcríochnaíonn an glaoch deireanach a scríobhann ceannteideal, agus ansin seoltar iad le chéile.

## Príomhghnéithe

- Is é `CallLi` corp an iarratais; soláthraíonn na liostaí comhthreomhara, faoi seach, uimhir seicheamhach an ghlaoch, ID an fheidhme agus argóintí ionchuir atá códaithe in icode; le linn an dhíchóidithe, déantar a sheiceáil go bhfuil a bhfadanna cothrom, go bhfuil uimhreacha seicheamhacha na nglaochanna neamh-nialasacha agus uathúil, agus go gcomhlíontar líon na sraithe agus an teorainn bhaithe; diúltófar do chorp iarratais a sháraíonn an teorainn sula n-aisocóidh an díchódú colúnach cuimhne.
- Baineann an sruth freagartha úsáid as frámaíocht shainráite laistigh de chorp roinnte HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; tosóidh uimhreacha seicheamhacha na nglaoch ag 1, agus tá 0 coinnithe do ghlottaí prótacail ar leibhéal na sraithe; ní bhraitheann an pharsáil ar theorainneacha pacáiste an tsraithe iompair; úsáideann slánuimhreacha fad-athraitheach LEB128 dlúth, agus diúltófar do chóidithe neamh-íosmhéide a sháraíonn leithead an tslánuimhreach nó a úsáideann baitheanna iomarcacha mar ghlottaí prótacail.
- Baineann an pharsáil frámaí úsáid go díreach as an gcomhad taisce freagartha gan na torthaí a chóipeáil, rud a ligeann do na glaoiteoirí na frámaí a léamh de réir ord a dtagann siad isteach. Má theipeann ar an díchódú, ní dhéantar imréiteach an ghlaoiteora a ardú.
- Cumhdaíonn na cóid stádais rath, iontráil sruthaithe, deireadh srutha, earráid ghnó, cód fíoraithe, neamhfhíordheimhnithe, neamhúdaraithe, teorainn ráta, feidhm gan aimsiú, ionchur neamhbhailí, teorainn sraithe sháraithe, earráid inmheánach, agus earráid mheánbhogearraí.
- Déanann an tsamhail earráidí idirdhealú idir stádais an fhréamhchláir agus earráidí gnó atá láidir-típeáilte. Is féidir earráidí gnó a thiontú go huathoibríoch le `?`; is féidir cóid stádais a thabhairt ar ais gan athrú nó le torthaí códaithe a iompar. Is féidir stádais a thugann na heastóscáin ar ais a thiontú freisin ina gcineál ar bith earráide gnó.
- Roinneann fo-ghlaoch comhuaineacha laistigh den bhaisc chéanna an comhthéacs iarratais. Déantar bainteoirí saincheaptha a thaisceadh de réir cineáil: nuair a bhaineann roinnt fo-ghlaoch an cineál céanna ag an am céanna, ní ritear `from_ctx` ach uair amháin agus fanann an chuid eile chun an toradh a athúsáid. Roinntear teipeanna ar an mbealach céanna; má chuirtear an tasc bainte ar ceal, gheobhaidh na cinn atá ag fanacht an earráid seachas fanacht go deo.
- Nochtann `Ctx::attr` airíonna an iarratais a chuir meánbhogearraí isteach, ionas gur féidir le cur i bhfeidhm seachtracha `Extract` iad a léamh gan gá don ghnéitheán a bheith ar an eolas faoi aon réimsí gnó. Soláthraítear fianáin ghléas, códanna fíoraithe agus seoláin IP cliant iontaofa ag [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha), agus [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) faoi seach.
- Sonraítear bacainn scríbhneoireachta ceannais ag an am compaillte de réir shínithe: mura bhfuil aon ghlaoch a scríobhann ceannais sa bhaisc, seoltar ceannais an fhreagartha láithreach. Má tá, déantar na fo-ghlaoch go léir a chur chun feidhme go comhuaineach ar dtús, coinnítear na frámaí toraidh ó ghlaocháin ghnáth, agus nuair a chríochnaíonn an glaoch deireanach a scríobhann ceannais, comhcheanglaítear na ceannais agus scaoiltear iad in aon iarracht amháin. Réitítear an bhacainn trí `Drop` an seoltóra glaocháin, mar sin scaoiltear na ceannais fós fiú má bhuaileann glaoch a scríobhann ceannais nó má chuirtear ar ceal í.
- Dhúnar glaoch tar éis a fhráma deiridh; déantar neamhaird ar sheoltaí iolracha ina dhiaidh sin.
- Seolann comhéadan sruthaithe an fhreastalaí iontrálacha go leanúnach trí `StreamTx`; nuair a dhúnann dícheangal cliant an cainéal bunúsach, thugann an seoladh earráid ar ais láithreach, rud a ligeann don tasc gnó imeacht.
- Úsáidtear `Rc`, `Cell`, agus `RefCell` don staid go léir; ní thugtar isteach aon ghlasáin idir-chroíthe, oibríochtaí atamacha, ná todhchaí bogsaí.

## Úsáid

Freagraíonn an sampla thíos do `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Taispeánann sé an díriú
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

// Tarraing an t-úsáideoir logáilte amach uair amháin in gach buidéal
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

// Léiríonn sé earráidí gnó
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Feidhm ghnó: scaipeann `?` stádas an t-earrthóra go `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Frithchaitheann paraiméadar UTF-8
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

Ardaíonn `Extract::from_ctx` `Result` an chreata; ardaíonn `Ctx::extract` `StatusErr`. Ligfidh an dá thiontú do fheidhm ghnó `?` a úsáid chun earráidí a scaipeadh go díreach, cibé acu `Result<T>` nó `Result<T, BizErr>` a ardaíonn sí.

## Comhéadain

- `RpcHandler`: `writes_head` agus `call`; déanann an cód ghinte sárú do gach grúpa feidhmeanna.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; déanann sé `Handler` agus féadfar é a shuiteáil go díreach ar `Router::put` le sraitheanna meánbhogearraí breise os a chionn.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` agus `Ext`: an conradh do tharraingithear saincheaptha agus cineál mballa do fheidhmeanna gnó.
- `SetHeader`: cuireann sé ceannteidil freagartha leis agus athshocraíonn sé an cód stádais. `SetCookie`: cuireann sé fianán leis.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, a sheolann fráma `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: cóid stádais, iompróirí earráide, stádas an t-earrthóra, agus ainmíochtaí toraidh.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, agus `decode_frame_li`: códú/díchódú frámaí freagartha, áit a n-íocann `FrameRef` an buhfar foinse gan cóipeáil.
- `CallLi` agus `RpcCfg`: buidéal iarratas le teorainneacha ar líon na nglaoite, ar fhaid, agus ar mhéid an bhodraigh iarratais bhunaidh.
