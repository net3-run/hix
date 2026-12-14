# hio_api_core

Perustuu hion ydinkohtaisen ajonaajiston ja [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) -kirjaston suoratoimopohjaisen erämuotoisen RPC-ytimen päälle ja on rakennettu [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) -kirjastolle.

Yksi PUT-pyyntö sisältää erän icode-koodattuja kutsuja. Palvelin suorittaa kaikki alikutsut rinnakkain yhteyden vastaanottaneessa ytimessä ja kirjoittaa tulokset suoritusjärjestyksessä selkeästi ruudutettuun vastausvirtaan; yksittäinen kutsu voi myös lähettää dataa jatkuvana suoratoistona. Jos erä sisältää vastauspäitä kirjoittavia kutsuja, vastauspäät lähetetään yhtä aikaa vasta viimeisen päitä kirjoittavan kutsun päätyttyä.

## Keskeiset ominaisuudet

- Pyynnön runko on tyyppiä `CallLi`. Rinnakkaisluettelot sisältävät kutsumerkin, funktion numeron ja icode-koodatut syötteet. Dekoodauksessa tarkistetaan, että pituudet vastaavat toisiaan, kutsumerkit eivät ole nollia eivätkä toistu, sekä eräjen määrä ja tavumäärä pysyvät enimmäisrajoissa. Liian suuri pyynnön runko hylätään ennen sarakemuotoisen dekoodauksen muistinvarausta.
- Vastausvirta käyttää HTTP:n lohkojen sisällä selkeästi ruudutettua muotoa `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`. Kutsumerkit alkavat arvosta 1, ja 0 on varattu erätason protokollavirheille. Tulkinta ei riipu siirtokerroksen pakkausrajoista. Muuttuvanpituisten kokonaislukujen tiivis LEB128-koodaus edellyttää, että kokonaislukujen leveyttä ylittävät tai ylimääräisiä tavuja käyttävät, epäoptimaaliset koodaukset hylätään protokollavirheinä.
- Ruutujen tulkinta käyttää suoraan vastauspuskuria lainaamalla eikä kopioi hyötykuormaa. Kutsujaka voi lukea ruudut saapumisjärjestyksessä; dekoodausvirheen sattuessa kutsujan kursoria ei siirretä.
- Statuskoodit kattavat onnistumisen, suoratoimikohteen, suoratoimopäätteen, liiketoimintavirheen, vahvistuskoodin, kirjautumattomuuden, käyttöoikeuden puutteen, rajoituksen, funktion puuttumisen, syötevirheen, erän ylityksen, sisäisen virheen ja välityspalvelinvirheen.
- Virhemalli erottaa runkojärjestelmän tilat vahvasti tyypitetyistä liiketoimintavirheistä. Liiketoimintavirheet voidaan muuntaa automaattisesti `?`-operaattorilla, ja statuskoodit voidaan palautaa sellaisenaan tai koodatun hyötykuorman kera. Myös poimijalta palautetut tilat voidaan muuntaa minkä tahansa liiketoimintavirheen tyypiksi.
- Saman erän rinnakkaiset alikutsut jakavat pyyntökontekstin. Mukautetut poimijat välimuistitetaan tyypin mukaan: kun useat alikutsut poimivat samaa tyyppiä samanaikaisesti, `from_ctx` suoritetaan vain kerran, ja muut odottavat ja käyttävät tulosta uudelleen. Myös virheet jaetaan uudelleen; jos poimintatehtävä keskeytyy, odottajat saavat virheen eivätkä jää roikkumaan.
- `Ctx::attr` paljastaa välityspalvelimille liitetyt pyyntöattribuutit. Ulkoiset `Extract`-toteutukset lukevat attribuutteja niiden perusteella, eikä ytimen tarvitse tuntea liiketoimintakenttiä. Laitteen evästeet, vahvistuskoodit ja luotettavien asiakkaiden IP-osoitteet sijaitsevat vastaavasti osoitteissa [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) ja [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Päitä kirjoittavan esteen määrittely tapahtuu käännösajassa signatuurin perusteella: jos erä ei sisällä päitä kirjoittavia kutsuja, vastauspäät lähetetään välittömästi. Jos erä sisältää niitä, kaikki alikutsut suoritetaan ensin rinnakkain, tavallisten kutsujen tuloksruudut tallennetaan väliaikaisesti, ja vastauspäät yhdistetään sekä lähetetään kerralla viimeisen päitä kirjoittavan kutsun päätyttyä. Este käsitellään kutsun lähettäjän `Drop`-toteutuksessa, joten vastauspäät voidaan lähettää myös silloin, kun päitä kirjoittava kutsu aiheuttaa panicin tai keskeytyy.
- Kutsu suljetaan päätösruudun jälkeen, ja myöhemmät samankaltaiset lähetykset ohitetaan.
- Palvelimen suoratoimoliitäntä lähettää kohteita jatkuvasti `StreamTx`:n kautta. Kun asiakas katkaisee yhteyden ja alustason kanava sulkeutuu, lähetys palauttaa virheen välittömästi, jolloin liiketoimintatehtävä voi poistua.
- Kaikki tilat toteutetaan `Rc`:llä, `Cell`:llä ja `RefCell`:llä; ydinten välistä lukitusta, atomisia operaatioita tai pakattuja futureja ei oteta käyttöön.

## Käyttö

Seuraava esimerkki vastaa kohtaa `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Esimerkki jakelijasta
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

// Kirjautuneen käyttäjän poiminta kerran per erä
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

// Esimerkki liiketoimintavirheestä
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Liiketoimintafunktio: `?` välittää poimijan tilan `Result<_, BizErr>`:iin
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Palauttaa UTF-8-parametrin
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

`Extract::from_ctx` palauttaa krate-alueen `Result`:n, kun taas `Ctx::extract` palauttaa `StatusErr`:n. Nämä kaksi muunnosta mahdollistavat, että liiketoimintafunktiot voivat käyttää `?`-operaattoria suoraan riippumatta siitä, palautavatko ne `Result<T>` vai `Result<T, BizErr>`.

## Rajapinnat

- `RpcHandler`: `writes_head` ja `call`. Generoitu koodi toteuttaa kunkin funktioryhmän jakelun.
- `RpcService`: `new`, `with_cfg` ja `with_batch_limit`. Se toteuttaa `Handler`-rajapinnan, voidaan liittää suoraan `Router::put`:hin ja sen päälle voidaan lisätä välityspalvelinkerroksia.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` ja `Ext`: mukautettujen poimijoiden rajapinta ja liiketoimintafunktioille tarkoitettu pakkaustyyppi.
- `SetHeader`: lisää vastauspäitä ja korvaa statuskoodin. `SetCookie`: lisää evästeen.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, lähettää `StreamItem`-ruudun.
- `State`, `ApiErr`, `StatusErr`, `Result`: statuskoodi, virhekuljetin, poimijan tila ja tulosalias.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` ja `decode_frame_li`: vastausten ruutujen koodaus ja dekoodaus, joissa `FrameRef` käyttää lähdepuskuria nollakopiointisesti.
- `CallLi` ja `RpcCfg`: pyyntöerä sekä eräiden määrän, pituuden ja alkuperäisen pyynnön rungon enimmäisrajat.
