# hio_api_core

Изграђено на хити hio за једно језгро и стриминг пакетном RPC језгру из [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), изнад [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Један PUT захтев преноси пакет позива кодираних у icode. Сервер истовремено извршава све потпозиве на језгру које је прихватило везу и уписује резултате у експлицитно оквирисани ток одговора редоследом завршетка; појединачни позиви такође могу непрекидно да шаљу податке. Када пакет садржи позиве који уписују заглавља одговора, заглавља се задржавају док се не заврши последњи позив који уписује заглавље, а затим се шаљу заједно.

## Кључне карактеристике

- Тело захтева је `CallLi`; паралелне листе редом пружају редни број позива, идентификатор функције и улазне аргументе кодиране у icode; током декодирања проверава се да ли се њихове дужине подударају, да ли су редни бројеви позива ненулти и јединствени, као и да ли су поштовани број елемената пакета и ограничење броја бајтова; тело захтева које превазилази ограничење одбија се пре него што колонарско декодирање алоцира меморију.
- Ток одговора користи експлицитно оквирисање унутар HTTP тела подељеног на чанкове: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; редни бројеви позива почињу од 1, док је 0 резервисан за протоколне грешке на нивоу пакета; парсирање не зависи од граница пакета транспортног слоја; цели бројеви променљиве дужине користе компактан LEB128, а неминимална кодирања која превазилазе ширину целог броја или користе вишак бајтова одбијају се као протоколне грешке.
- Парсирање оквира директно позајмује бафер одговора без копирања података, омогућавајући позиваоцима да читају оквире редоследом њиховог стицања. У случају неуспеха декодирања, курсор позиваоца се не помера напред.
- Кодови статуса обухватају успех, улазак у стриминг, крај стрима, пословну грешку, код верификације, неаутентификованост, неовлашћеност, ограничење учесталости, непостајање функције, неважећи улаз, превазилажење ограничења пакета, интерну грешку и грешку посредничког софтвера.
- Модел грешака разликује статус оквира од строго типизованих пословних грешака. Пословне грешке могу се аутоматски конвертовати помоћу `?`; кодови статуса могу се враћати самостално или садржати кодирани податак. Статус који враћају екстрактори такође се може конвертовати у било који тип пословне грешке.
- Конкурентни подпозиви унутар истог пакета деле контекст захтева. Прилагођени екстрактори се кеширају по типу: када више подпозива истовремено екстрахује исти тип, `from_ctx` се извршава само једном, а остали чекају да поново искористе резултат. Истим путем деле се и грешке; ако се задатак екстракције откаже, чекајући позиви добијају грешку уместо да бескрајно чекају.
- `Ctx::attr` открива атрибуте захтева које је поставила посредничка софтверска компонента, тако да спољне имплементације `Extract` могу да их читају без потребе да језгро зна за било која пословна поља. Колачиће уређаја, кодове за верификацију и поверљиве IP адресе клијената обезбеђују [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) и [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw), редом.
- Баријера за писање заглавља означава се приликом компајлирања према сигнатури: ако пакет не садржи позиве који пишу заглавља, заглавља одговора се шаљу одмах. Ако их садржи, сви подпозиви се најпре извршавају конкурентно, оквири резултата обичних позива се задржавају, а када се последњи позив који пише заглавље заврши, заглавља се спајају и шаљу у једном потезу. Баријера се разрешава приликом уништавања пошиљаоца позива (`Drop`), тако да се заглавља ипак шаљу чак и ако позив који пише заглавље изазове панику или буде отказан.
- Позив се затвара након свог оквира завршетка; накнадне дуплиране поруке се занемарују.
- Интерфејс за стриминг на страни сервера непрекидно шаље уносе преко `StreamTx`; када прекид везе клијента затвори основни канал, слање одмах враћа грешку, омогућавајући пословном задатку да изађе.
- Све стање користи `Rc`, `Cell` и `RefCell`; не уводе се закључавања између језгара, атомске операције нити замотани будући задаци.

## Употреба

Доњи пример одговара датотеци `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Демонстрира диспечер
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

// Izvlači prijavljenog korisnika jednom po paketu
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

// Ilustrira poslovne greške
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Poslovna funkcija: `?` prosleđuje status ekstraktora u `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Vraća UTF-8 parametar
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

`Extract::from_ctx` vraća `Result` iz ovog paketa; `Ctx::extract` vraća `StatusErr`. Obe konverzije omogućavaju poslovnoj funkciji da koristi `?` za direktno prosleđivanje grešaka, bez obzira na to da li vraća `Result<T>` ili `Result<T, BizErr>`.

## Interfejsi

- `RpcHandler`: `writes_head` i `call`; generisani kod implementira raspoređivanje za svaku grupu funkcija.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; implementira `Handler` i može se direktno montirati na `Router::put` uz dodatne slojeve middlewarea.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` i `Ext`: ugovor za prilagođene ekstraktore i omotač za poslovne funkcije.
- `SetHeader`: dodaje zaglavlja odgovora i prebacuje statusni kod. `SetCookie`: dodaje kolačić.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, koji šalje okvir `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: statusni kodovi, nosioci grešaka, status ekstraktora i aliasi za rezultate.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` i `decode_frame_li`: kodiranje i dekodiranje okvira odgovora, pri čemu `FrameRef` pozajmljuje izvorni buffer bez kopiranja.
- `CallLi` i `RpcCfg`: paket zahteva sa ograničenjima broja poziva, dužine i veličine sirovog tela zahteva.
