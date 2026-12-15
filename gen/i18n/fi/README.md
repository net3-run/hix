[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Englanti](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Yksinkertaistettu kiina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Nollamakroinen skannaus- ja koodigenerointityökalu hio API -pinolle.

Työkalu lukee Rust-lähdekoodia tavanomaisesta hakemistosta, ratkaisee kaikki julkisista asynkroonisista funktioista saavutettavat lankamuototyypit ja tuottaa vakaan Rust-dispatcherin sekä selainen- ja -dekoodausmoduulit, jotka ovat tavuyhteensopivia Rust-icode-koodin kanssa.

## Asennus

```sh
cargo install --path gen
```

## Käyttö

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametrit:

- `<api_dir>`: Hakemisto, joka sisältää `mod.rs`- tai `lib.rs`-tiedoston; jokainen sen alainen julkinen alimoduuli vastaa reittiryhmää.
- `--rs`: Ulostulohakemisto tiedostoille `func.rs`, `mod.rs` ja reittikohtaiset dispatchertiedostot.
- `--js`: Ulostulohakemisto enkoodaus- ja dekoodausmoduuleille, vakioiden ja `.d.ts`-ilmoitusten.
- `--runtime`: Etupään runtime-tukikirjaston tuontopolku, oletusarvo `./_.js`.
- `--icode-pkg`: Etupään icode-runtime-pakettinimi tai lähdepolku, oletusarvo `@i18n.site/icode`.
- `--bigint-type`: Tyypin alrokset, jotka kartetaan `u64n`- tai `i64n`-BigInt-enkoodaukseen ja -dekoodaukseen; voidaan antaa useita kertoja tai pilkulla erotettuna.

## Skannaussäännöt

Reitit ovat julkisia alimoduuleja hakemistossa `api_dir`; jokainen julkinen `async fn` moduulissa on rajapinta, ja parametrien järjestys määrittää lankamuodon järjestyksen. Reitin alle sijoitetut julkiset alimoduulit pysyvät kyseisessä reittiryhmässä.

Framework-parametreja ei sisällytetä etupään rajapintamerkintöihin:

- `&Ctx`.
- `SetCookie` ja `SetHeader` — jos jompikumpi esiintyy, rajapinta merkitään kirjoittavaksi vastauksen otsakkeita.
- `Ext<T>` — poimitaan pyynnön kontekstista ja välitetään muodossa `Ext(Rc<T>)`.
- `StreamTx<T>` — merkitsee rajapinnan palvelinpuoliseksi suoratoistokutsuksi; sisääntulotyyppi on `T`.

Kaikki muut parametrit ovat liiketoiminnan syöteparametreja. Funktio palauttaa arvon `hio_api_core::Result<T>` tai `hio_api_core::Result<T, E>`; suoratoistofunktiot palauttavat arvon `hio_api_core::Result<()>` tai `hio_api_core::Result<(), E>`. Lankatason `Result<T, E>`-syöteparametreissa tai suoratoistoalkioissa on määriteltävä molemmat tyyppiparametrit erikseen, ja ne esitetään muodossa `core::result::Result`.

Generoitujen artefaktien polkujen on oltava ASCII-muodossa. ASCII-kirjainkokomäärän normalisoinnin jälkeen polkuja tarkistetaan päällekkäisyyksien varalta sisäisesti rakennettuja tiedostoja vastaan sekä keskenään; epä-ASCII-polut tai ristiriidat keskeyttävät prosessin ennen minkään tiedoston kirjoittamista.

## Vakaa funktioiden numerointi

Ennen generointia aiempi `Func`-enum luetaan. Olemassa olevat variantit säilyttävät numeronsa; poistetut variantit säilytetään kommentteina muodossa `// Variant = Id,`; uudet variantit jatkavat korkeimman historiallisen numeron jälkeen. Numeroita ei koskaan siirretä muille funktioille, joten vanhat asiakkaat pysyvät yhteensopivina kaniinipäivitysten aikana. Numerot perustuvat ainoastaan tulostusmappin `func.rs`-tiedostoon: jos se puuttuu, vaikka muut generoidut tiedostot ovat edelleen olemassa, luettavissa tai muotoiltavissa, generointi epäonnistuu välittömästi ilman uudelleennumerointia; koko tulostusmappin poisto on eksplisiittinen tapa aloittaa numerointi alusta.

## Syöteparametrien kääriminen

Liiketoiminnan syöteparametrit dekoodataan yhtenäisesti yhdessä kohdassa:

- Ei liiketoiminnan syöteparametreja: pyynnön hyötykuorma on tyhjä.
- Ainoa liiketoiminnan syöte on rakenne: rakenne dekoodataan suoraan.
- Ainoa liiketoiminnan syöte on skalaari, säiliö, tuple tai enum, tai syötteitä on useita: generoidaan piilotettu `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str`-lainaukset säilytetään, joten käärerakenne kantaa elinaikamerkinnän; `&[u8]` tallennetaan muodossa `Vec<u8>` ja lainataan uudelleen kutsuhetkellä.
- Peräkkäiset lopussa olevat `Option<T>`-kentät saavat automaattisesti `#[icode(default)]`-merkinnän, joten vanhemmat asiakkaat voivat jättää ne pois.

Jokaisesta reitistä generoidaan myös `Service`, joka toteuttaa `RpcHandler`-rajapinnan, sekä `service()`-konstruktori käytettäväksi yhdessä `Router::put`-metodin kanssa.

## Tyyppien saavutettavuus

Skanneri seuraa `mod`-, `use`- ja `pub use`-lausekkeita syöteparametrien, paluuarvojen, suoratoistotietueiden ja liiketoimintavirheiden varassa, kattaa työtilan sisäiset polkuriippuvuudet ja generoi ainoastaan todella saavutettavissa olevat tyypit.

- Generiset rakenteet ja enumit monomorfisoidaan niiden konkreettisten tyyppien argumenttien perusteella.
- `type`-aliasit laajennetaan automaattisesti; `--bigint-type`-argumentilla määritellyt aliasit eivät generoi tiedostoja vaan käyttävät BigInt-koodiaa suoraan.
- Kenttäkohtaiset `#[icode(skip)]`, `#[icode(default)]` ja kirjaimelliset `#[icode(default = ...)]`-merkinnät synkronoidaan kaavioon; pelkkä `#[icode(default)]` johdetaan ainoastaan `Default::default()`-asethakkeesta, joka voidaan toistaa staattisesti.
- Sekä säiliökohtaiset että kenttäkohtaiset `#[icode(...)]`-merkinnät tarkistetaan tiukasti; tuntemattomat attribuutit ja `default = ...` tuottavat aina virheen.
- Generointi epäonnistuu lähdekooditiedoston ja rivinumeron ilmoittamisella, kun `Default`-implementaatio on kirjoitettu käsin, enumista puuttuu `#[default]` tai sitä on useita, `Result`-kenttä on läsnä, oletusarvo ei ole kirjallinen, eksplisiittistä oletusarvoa sisältämätön kenttä seuraa oletusarvokenttää, tai saavutettavasta tyypistä puuttuvat `Encode`-/`Decode`-derivaatit.

## Frontend-tuotokset

Frontend-tuotokset peilaavat `icode.js`:ää:

- Toistuvat yhdistetyt lausekkeet poimitaan tiedostoihin `_e.js` ja `_d.js` ja merkitään `/*#__PURE__*/`-kommentilla; samassa nimikkeistössä olevat tyypit, joiden kaapelimuodot ovat identtiset, re-exportaavat ensimmäisen koodekin suoraan.
- Jokainen nimetty tyyppi tuottaa tiedostot `<Name>E.js` ja `<Name>D.js`.
- Struct-kenttien indeksit viedään ulos muodossa `export const Name = { field: 0 }`; enum-varianttien numerot viedään ulos samalla tavalla.
- Jokainen reitti tuottaa tiedoston `<route>.js`, joka importtaa `req`- ja `stream`-moduulit osoitteesta `--runtime` sekä sitoo funktionumeron, syötekoodaajan, tuloksen dekoodaajan ja virheenkoodaajan.
- `ty.d.ts` ilmoittaa struct-nimelliset tuplat, vain lukuun tarkoitetyt indeksivakiot, enum-ylätyypit sekä tietoa kantavat variantit.
- `///`-dokumentointikommentit välittyvät JS- ja `.d.ts`-tiedostoihin ja muunnetaan JSDociksi.

## Rajoitukset

- `HashMap`- ja `HashSet`-tyypeillä ei ole icode-koodekkia; käytä niiden sijaan `BTreeMap`- ja `BTreeSet`-tyyppejä.
- Rekursiiviset tyypit hylätään, koska generoitu JS-koodekki ei pysty ilmaisemaan syklejä.
- `&[u8]`-syötteet dekoodataan wrapper-structissa `Vec<u8>`-tyypiksi ja lainataan uudelleen kutsuhetkellä, koska icode ei tarjoa dekooderia lainatuille tavubittiväliroille.
- `Cow` tukee vain `str`-tyyppiä; eksplisiittiset elinaikamerkinnät sallivat vain `'_'`, kun taas `'static`- ja nimetyt elinaikamerkinnät hylätään; muuttuvia lainaus-syötteitä ei tueta.
- `cfg`- ja `cfg_attr`-attribuutteja ei voida käytää rajatakseen API-kohteita, struct-kenttiä tai enum-varianteja; generaattori ei pysty arvioimaan kohdeominaisuutta komentoriviltä ja ilmoittaa virheen lähdekoodin sijainnin kanssa.
