# hio_api_core

Rakennettu hion yksi-ydinajonaikaa ja icode-projektin [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) -suoratoisto-erä-RPC-ydinmoduulia käyttäen, [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) -projektin päälle.

Yksi PUT-pyyntö sisältää erän icode-koodattuja kutsuja. Palvelin suorittaa kaikki alikutsut samanaikaisesti yhteyden vastaanottaneella ydintä ja kirjoittaa tulokset eksplisiittisesti rajattuun vastausvirtaan suoritusjärjestyksessä; yksittäiset kutsut voivat myös työntää tietojatkuvasti. Jos erä sisältää kutsuja, jotka kirjoittavat vastausotsikoita, otsikot pidetään odottamassa, kunnes viimeinen otsikoita kirjoittava kutsu on valmis, ja lähetetään sitten yhdessä.

## Keskeiset ominaisuudet

- Pyyntörunksu on `CallLi`; rinnakkaiset luettelot sisältävät vastaavasti kutsun järjestysnumeron, funktion tunnista ja icode-koodatut syöteargumentit; dekoodauksen aikana tarkistetaan, että niiden pituudet vastaavat toisiaan, kutsujen järjestysnumerot ovat nollasta poikkeavia ja ainutlaatuisia sekä erän kappalemäärä ja tavukatto noudatetaan; rajaa ylittävä pyyntöruumis hylätään ennen kuin sarakemuotoinen dekoodaus allokeri muistia.
- Vastausvirta käyttää eksplisiittistä kehyksintä HTTP:n lohkoitua runkoa: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; kutsujen järjestysnumerot alkavat arvosta 1, ja 0 on varattu erätason protokollavirheille; käsittely ei riipu kuljetuskerroksen pakettirajoista; muuttujapituiset kokonaisluvut käyttävät kompaktia LEB128-koodausta, ja epäminimaaliset koodaukset, jotka ylittävät kokonaisluvun leveyden tai käyttävät ylimääräisiä tavuja, hylätään protokollavirheinä.
- Kehyksen käsittely lainaa vastauspuskurin suoraan kopioimatta sisältöjä, jolloin kutsujat voivat lukea kehyksiä saapumisjärjestyksessä. Dekoodausvirheen sattuessa kutsujan osoitinta ei siirretä eteenpäin.
- Statuskoodit kattavat onnistumisen, suoratoiston aloituksen, suoratoiston päättymisen, liiketoimintavirheen, vahvistuskoodin, autentikoinnin puuttumisen, luvan puuttumisen, taajuusrajoituksen, funktion puuttumisen, virheellisen syötteen, erän rajan ylittämisen, sisäisen virheen ja välitysohjelmistovirheen.
- Virhemalli erottaa framework-tilakoodit vahvasti tyypitetyistä liiketoimintavirheistä. Liiketoimintavirheet voidaan muuntaa automaattisesti `?`-operaattorilla; tilakoodit voidaan palauttaa sellaisenaan tai niihin voidaan liittää koodattu sisältö. Poimijoiden palauttamat tilakoodit voidaan myös muuntaa minkä tahansa liiketoimintavirheen tyypiksi.
- Samanaikaiset alipyyntöjä samassa erässä jakavat pyyntökontekstin. Ominaiset poimijat tallennetaan tyypin mukaan: kun useat alipyyntöjä poimivat samaa tyyppiä samanaikaisesti, `from_ctx` suoritetaan vain kerran ja loput odottavat tuloksen uudelleenkäyttöä. Epäonnistumiset jaetaan samalla tavalla; jos poimintatehtävä peruutetaan, odottajat saavat virheen sen sijaan, että ne jäisivät loputtomasti odottamaan.
- `Ctx::attr` paljastaa middleware-ohjelmiston asentamat pyyntöattribuutit, jolloin ulkoiset `Extract`-toteutukset voivat lukea niitä ilman, että ydin olisi tietoinen liiketoimintakentistä. Laitteen evästeet, varmennuskoodit ja luotettavat asiakkaan IP-osoitteet tarjoavat [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) ja [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) vastaavasti.
- Otsikoiden kirjoittamisen raja merkitään käännösaikalla signatuurilla: jos erässä ei ole otsikoiden kirjoittavia kutsuja, vastausotsikot lähetetään välittömästi. Jos niitä on, kaikki alipyyntöjä suoritetaan ensin samanaikaisesti, tavallisten kutsujen tulotekstit pidetään, ja kun viimeinen otsikoiden kirjoittava kutsu päättyy, otsikot yhdistetään ja vapautetaan yhdellä kertaa. Raja ratkaistaan kutsun lähettäjän `Drop`-metodin kautta, joten otsikot vapautuvat edelleen vaikka otsikoiden kirjoittava kutsu aiheuttaisi paniikin tai se peruutettaisiin.
- Kutsu suljetaan sen lopputekstin jälkeen; myöhemmät toistavat lähetykset jätetään huomiotta.
- Palvelimen virtausrajapinta lähettää jatkuvasti merkintöjä `StreamTx`-välineen kautta; kun asiakas katkaisee yhteyden ja sulkee alustavan kanavan, lähetys palauttaa virheen välittömästi, jolloin liiketoimintatehtävä voi poistua.
- Kaikki tila käyttää `Rc`, `Cell` ja `RefCell`; ydintä ylittäviä lukkoja, atomisia operaatioita tai laatatettuja futureja ei ole lisätty.

## Käyttö

Alla oleva esimerkki vastaa tiedostoa `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Esittelee jakajan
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

// Poimii kirjautuneen käyttäjän kerran erässä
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

// Esittelee liiketoimintavirheitä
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

// Palauttaa UTF-8-parametrin takaisin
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

`Extract::from_ctx` palauttaa kirjaston `Result`-tyypin; `Ctx::extract` palauttaa `StatusErr`-tyypin. Molemmat muunnokset mahdollistavat liiketoimintafunktion käyttävän `?`-operaattoria virheiden välittämiseen suoraan, riippumatta siitä, palauttaako funktio `Result<T>` vai `Result<T, BizErr>`.

## Rajapinnat

- `RpcHandler`: `writes_head` ja `call`; generoitu koodi toteuttaa hajautuksen jokaiselle funktioryhmälle.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; toteuttaa `Handler`-rajapinnan ja voidaan asentaa suoraan `Router::put`-metodiin, johon voidaan pinota lisämiddleware-kerrokset päälle.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` ja `Ext`: mukautettujen poimijoiden sopimus ja kääretyyppi liiketoimintafunktioille.
- `SetHeader`: lisää vastausotsikoita ja korvaa tilakoodin. `SetCookie`: lisää evästeen.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, joka lähettää `StreamItem`-kehyksen.
- `State`, `ApiErr`, `StatusErr`, `Result`: tilakoodit, virhekuljettajat, poimijan tila ja tulosaliasit.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` ja `decode_frame_li`: vastauskehyksen koodaus ja dekoodaus, jossa `FrameRef` lainaa lähdepuskurin nollakopiointina.
- `CallLi` ja `RpcCfg`: pyyntöerä, jossa on rajoitukset kutsujen määrälle, pituudelle ja alkuperäisen pyyntökehon koolelle.
