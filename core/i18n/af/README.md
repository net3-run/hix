# hio_api_core

Gebou op die hio-enkelkern-tydraam en die stromende batch-RPC-kern uit [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), bo-op [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Een enkele PUT-versoek dra 'n batch van icode-gekodeerde oproepe. Die bediener voer al die suboproepe gelyktydig uit op die kern wat die verbinding aanvaar het en skryf die resultate in 'n eksplisiet ingekaderde responsstroom in voltooingsvolgorde; individuele oproepe kan ook voortdurend data stuur. Wanneer die batch oproepe bevat wat responskoppe skryf, word die koppe aangehou totdat die laaste kopskrywende oproep voltooi is, waarna hulle saam gestuur word.

## Belangrike kenmerke

- Die versoekliggaam is `CallLi`; parallelle lyste verskaf onderskeidelik die oproepvolgnummer, funksie-ID en icode-gekodeerde invoerargumente; tydens ontkodering word gevalideer dat hul lengtes ooreenstem, dat oproepvolgnommers nie-nul en uniek is, en dat die batchgrootte en bytebeperking nagekom word; 'n versoekliggaam wat die beperking oorskry, word verwerp voordat kolomgewyse ontkodering geheue toewys.
- Die responsstroom gebruik eksplisiete inkadering binne die HTTP-stukgewyse liggaam: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; oproepvolgnommers begin by 1, met 0 gereserveer vir protokolfoute op batchvlak; ontleedings hang nie af van pakketgrense op die vervoerlaag nie; veranderlike-lengteheelgetalle gebruik kompakte LEB128, en nie-minimale koderings wat die heelgetalbreedte oorskry of oorbodige grepe gebruik, word as protokolfoute verwerp.
- Raamontleding leen die responsbuffer direk sonder om ladings te kopieer, sodat oproepers rame in die volgorde waarin hulle aankom kan lees. By 'n ontkoderingsfout word die oproeper se kursor nie gevorder nie.
- Statuskodes dek sukses, stroomtoetrede, stromeinde, sakefout, verifikasiekode, ongeauthentiseer, ongemagtig, koersbeperk, funksie nie gevind nie, ongeldige invoer, batchbeperking oorskry, interne fout en middelwarefout.
- Die foutmodel onderskei raamwerkstatus van sterk getipeerde sakefoute. Sakefoute kan outomaties met `?` omgeskakel word; statuskodes kan los teruggegee word of 'n gekodeerde lading dra. Status wat deur ekstrakters teruggegee word, kan ook na enige sakefouttipe omgeskakel word.
- Gelyktydige subaanroepe binne dieselfde deelgroep deel die versoekkonteks. Pasgemaakte onttrekkers word per tipe geboek: wanneer verskeie subaanroepe gelyktydig dieselfde tipe onttrek, word `from_ctx` slegs een keer uitgevoer en wag die res om die resultaat te hergebruik. Foute word eweneens gedeel; indien die onttrekkingstaak gekanselleer word, ontvang die wagende aanroepe die fout eerder as om onbepaald vas te sit.
- `Ctx::attr` maak versoekatribute beskikbaar wat deur middleware gemonteer is, sodat eksterne `Extract`-implementerings dit kan lees sonder dat die kernel enige sakevelden hoef te ken. Toestelkoekies, verifikasiekodes en vertroude kliënt-IP's word onderskeidelik deur [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) en [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) verskaf.
- Die kop-aanskryf-sperrel word tydens kompilering deur die handtekening aangedui: indien die deelgroep geen aanroepe bevat wat koppe aanskryf nie, word die antwoordkoppe onmiddellik gestuur. Indien dit wel so is, word al die subaanroepe eers gelyktydig uitgevoer, word die resultaatrame van gewone aanroepe terughou, en wanneer die laaste kop-aanskrywende aanroep voltooi, word die koppe saamgevoeg en in een slag vrygestel. Die sperrel word deur die `Drop` van die aanroepafsender afgehandel, sodat koppe steeds vrygestel word selfs indien 'n kop-aanskrywende aanroep misluk of gekanselleer word.
- 'n Aanroep word ná sy beëindigingsraam gesluit; daaropvolgende duplikaatversendings word geïgnoreer.
- Die bedienerkant-stroomkoppelvlak stuur voortdurend inskrywings deur `StreamTx`; wanneer 'n kliënt se ontkoppeling die onderliggende kanaal sluit, lewer die versending onmiddellik 'n fout, wat die sakeproses in staat stel om af te sluit.
- Alle toestand gebruik `Rc`, `Cell` en `RefCell`; geen kern-oorkruisslotings, atomaire operasies of ingekaste futures word ingevoer nie.

## Gebruik

Die onderstaande voorbeeld stem ooreen met `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Toon die dispatcher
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

// Extraheer die aangemeldde gebruiker een keer per batch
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

// Toon besigheidfoute
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Besigheidsfunksie: `?` versprei ekstrakteurstatus na `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Echoer terug 'n UTF-8-parameter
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

`Extract::from_ctx` gee die kiste se `Result` terug; `Ctx::extract` gee `StatusErr` terug. Albei omskakelings laat 'n besigheidsfunksie `?` gebruik om foute direk te versprei, ongeag of dit `Result<T>` of `Result<T, BizErr>` teruggee.

## Koppelvlakke

- `RpcHandler`: `writes_head` en `call`; gegenereerde kode implementeer dispatch vir elke funksiegroep.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementeer `Handler` en kan direk op `Router::put` gemonteer word met bykomende middleware-lae daarop gestapel.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` en `Ext`: die kontrak vir pasgemaakte ekstrakteurs en 'n omhulsel-tipe vir besigheidsfunksies.
- `SetHeader`: voeg responskoppe by en oorskryf die statuskode. `SetCookie`: voeg 'n koekie by.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, wat 'n `StreamItem`-raam stuur.
- `State`, `ApiErr`, `StatusErr`, `Result`: statuskodes, foutdraers, ekstrakteurstatus en resultaataliasse.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` en `decode_frame_li`: responsraam-kodeering/-ontkodeering, waar `FrameRef` die bronbuffer sonder kopieer leen.
- `CallLi` en `RpcCfg`: versoekbatch met limiete op oproepgetal, lengte en ruwe versoekliggaamgrootte.
