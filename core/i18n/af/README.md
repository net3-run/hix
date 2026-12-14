# hio_api_core

Gebou op hio se enkern-tydraak en [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) se stroomverwerking-RPC-kern, met [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) as basis.

'n Enkele PUT-versoek dra 'n klomp icode-gekodeerde oproepe. Die bediener voer al die suboproepe gelyktydig uit op die kern wat die verbinding aanvaar, en skryf die resultate in volgorde van voltooiing na 'n responsstroom met eksplisiete raamafbakening; 'n enkele oproep kan ook voortdurend data stuur. Wanneer die klomp 'n oproep bevat wat die responskop skryf, word die kop eers uitgereik nadat die laaste skryfkop-oproep voltooi is.

## Kernkenmerke

- Die versoekliggaam is `CallLi`; die parallelle lysse gee onderskeidelik die oproepvolgnummer, funksienommer en icode-gekodeerde invoerparameters. Tydens ontkodering word gelyklengte, 'n nie-nul en unieke oproepvolgnummer, asook die klomptal en maksimum aantal grepe geverifieer. Versoekliggame wat die limiete oorskry, word verwerp voordat memorie vir kolomontkodering toegewys word.
- Die responsstroom gebruik binne die HTTP-stukliggaam die eksplisiete raam `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`. Oproepvolgnummers begin by 1, terwyl 0 vir protokol-foute op klompniveau gereserveer is; ontkodering is nie afhanklik van pakketgrense op die oordraglaag nie. Langtevariabele heelgetalle gebruik kompakte LEB128; koderings wat die heelgetalbreedte oorskry of oorbodige grepe gebruik, word as protokol-foute verwerp.
- Raamontkodering leen die responsbuffer direk en kopieer nie die nuttige data nie; die oproeper kan rame een vir een volgens hul aankomsvolgorde lees. Indien ontkodering misluk, word die oproeper se kursor nie verskuif nie.
- Statuskodes dek sukses, stroomitem, einde van stroom, sakefout, verifikasiekode, nie aangemeld nie, geen toestemming nie, vloeilimiet, funksie bestaan nie, invoerparameterfout, klomplimiet oorskry, interne fout en middelwarefout.
- Die foutmodel onderskei tussen raamwerkstatus en sterkgetipeerde sakefoute. Sakefoute kan outomaties met `?` omgeskakel word; statuskodes kan bloot teruggegee word of 'n gekodeerde nuttige data dra, en statusse wat deur ekstrakteerders teruggegee word, kan ook na enige sakefouttipe omgeskakel word.
- Gelyktydige suboproepe binne dieselfde klomp deel die versoekkonteks. Pasgemaakte ekstrakteerders word volgens tipe gebuffer; wanneer verskeie suboproepe terselfdertyd dieselfde tipe ekstraheer, word `from_ctx` net een keer uitgevoer, terwyl die res wag en die resultaat hergebruik. Foute word eweneens hergebruik; wanneer 'n ekstraksietaak gekanselleer word, ontvang die wagende oproepe die fout eerder as om vas te sit.
- `Ctx::attr` maak die versoek-eienskappe wat deur middelware gemonteer is, beskikbaar. Eksterne `Extract`-implementasies kan hierdie eienskappe daarvolgens lees, sonder dat die kern enige sakeveld hoef te ken. Toestelkoekies, verifikasiekodes en betroubare kliënt-IP's is onderskeidelik in [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) en [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Die skryfkop-barrière word deur 'n tydsberekeningsteken gemerk: wanneer die klomp geen skryfkop-oproepe bevat nie, word die responskop onmiddellik uitgereik; wanneer dit skryfkop-oproepe bevat, word eers al die suboproepe gelyktydig uitgevoer, terwyl die resultaatrame van gewone oproepe tydelik gestoor word. Wanneer die laaste skryfkop-oproep voltooi is, word die responskop saamgevoeg en in een slag uitgereik. Die barrière word deur die `Drop` van die oproepseender afgehandel; selfs wanneer 'n skryfkop-oproep panic veroorsaak of gekanselleer word, kan die responskop steeds uitgereik word.
- Die oproep word ná die beëindigingsraam gesluit; daaropvolgende herhaalde versendings word geïgnoreer.
- Die bediener se stroomkoppelvlak stuur items voortdurend deur `StreamTx`; wanneer die kliënt se verbinding breek en die onderliggende kanaal gesluit word, gee die versending onmiddellik 'n fout terug, sodat die sake-taak kan afsluit.
- Alle statusse gebruik `Rc`, `Cell` en `RefCell`, sonder om kern-oorhebbende slotte, atomiese operasies of ingepakte futures in te voer.

## Gebruik

Die volgende voorbeeld stem ooreen met `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstrasie van die verspreider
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

// Extraheer die aangemelde gebruiker een keer per klomp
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

// Demonstrasie van sakefoute
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Sakefunksie: `?` stuur die ekstrakteerder se status regdeur na `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Echo 'n UTF-8-parameter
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

`Extract::from_ctx` gee die crate se `Result` terug, terwyl `Ctx::extract` `StatusErr` teruggee. Hierdie twee omskakelings maak dit moontlik om sakefunksies wat óf `Result<T>` óf `Result<T, BizErr>` teruggee, direk met `?` regdeur te stuur.

## Koppelvlakke

- `RpcHandler`: `writes_head` en `call`; die gegenereerde kode implementeer die verspreiding vir elke groep funksies.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementeer `Handler`, kan direk aan `Router::put` gekoppel word en kan verdere middelwarelaeë opeenstapel.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` en `Ext`: die kontrak vir pasgemaakte ekstrakteerders en die omhul-tipes vir sakefunksies.
- `SetHeader`: voeg responskoppe by en oorskry statuskodes. `SetCookie`: voeg koekies by.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, stuur `StreamItem`-rame.
- `State`, `ApiErr`, `StatusErr`, `Result`: statuskodes, foutdraers, ekstrakteerderstatusse en resultaataliasse.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` en `decode_frame_li`: kodeer en ontkodeer responsrame; `FrameRef` leen die bronbuffer sonder kopieer.
- `CallLi` en `RpcCfg`: versoekklompe en die limiete vir aantal, lengte en die oorspronklike versoekliggaam.
