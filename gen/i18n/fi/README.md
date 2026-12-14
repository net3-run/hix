[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Yksinkertaistettu kiina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Macroittoman skannauksen ja koodigeneroinnin työkalu hio API -teknologiaketjulle.

Lukee sovitun hakemiston Rust-lähdetiedot, purkaa kaikki julkaisten asynkronisten funktioiden kautta saavutettavat wire-muotojen tyypit, tuottaa vakaita Rust-dispatchereita sekä selaimelle tarkoitettuja koodaus-/dekoodausmoduuleja, jotka ovat tavutasolla yhteensopivia Rustin icoden kanssa.

## Asennus

```sh
cargo install --path gen
```

## Käyttö

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametrit:

- `<api_dir>`: hakemisto, jossa on `mod.rs`- tai `lib.rs`-tiedosto; jokainen julkinen alimoduuli vastaa yhtä reititusryhmää.
- `--rs`: tulostettavat `func.rs`- ja `mod.rs`-tiedostot sekä reititusdispatcherien hakemistot.
- `--js`: hakemisto, johon tulostetaan koodaus-/dekoodausmoduulit, vakiot ja `.d.ts`-deklaaraatiot.
- `--runtime`: etupään runtimein tuontipolku, oletuksena `./_.js`.
- `--icode-pkg`: etupään icode-runtimein pakettinimi tai lähdekoodipolku, oletuksena `@i18n.site/icode`.
- `--bigint-type`: tyyppialiasit, jotka on kartotettava `u64n`- tai `i64n`-BigInt-koodaukseen; voidaan antaa toistuvasti tai pilkulla erotteltuna.

## Skannauksen periaatteet

Reitit ovat `api_dir`:n julkisia alimoduuleja. Moduulin jokainen julkinen `async fn` on rajapinta, ja parametrien järjestys on wire-muodon järjestys. Reitteen alle sijoitetut julkaiset moduulit kuuluvat edelleen samaan reititusryhmään.

Rahkeistoparametrit eivät sisälly etupään allekirjoitukseen:

- `&Ctx`.
- `SetCookie` ja `SetHeader`: jos kumpikaan esiintyy, rajapinta merkitään vastausten otsakkeita kirjoittavaksi.
- `Ext<T>`: otetaan pyynnön kontekstista ja välitetään muodossa `Ext(Rc<T>)`.
- `StreamTx<T>`: merkitsee rajapinnan palvelimenpuoleiseksi virtaavaksi kutsuksi, jonka elementtien tyyppi on `T`.

Jäljellä olevat parametrit ovat liiketoimintasyötteitä. Funktiot palauttavat `hio_api_core::Result<T>` tai `hio_api_core::Result<T, E>`; virtaavat funktiot palauttavat `hio_api_core::Result<()>` tai `hio_api_core::Result<(), E>`. Wire-tason `Result<T, E>`-syötteet ja virtauksen elementit vaativat molemmat tyyppiparametrit ja renderöidään muodossa `core::result::Result`.

Generoitujen tulosteiden polut pitävät olla ASCII-muotoisia. Polut normalisoidaan ASCII-kirjainkokojen mukaan ja tarkistetaan kaksinkertaisilla sekä sisäisten tiedostojen että keskenään; ei-ASCII-polut tai ristiriidat keskeyttävät generoinnin ennen minkään tiedoston kirjoittamista.

## Vakaat funktioiden numerointi

Generoinnin alussa luetaan edellisen kerran tuotettu `Func`-lajike. Olemassa olevat variantit säilyttävät numeronsa, poistetut variantit jäävät kommentiksi `// Variant = Id,`, ja uudet variantit numeroidaan jatkuvasti viimeisimmän historiallisen numeron jälkeen. Numeroita ei siirretä muille funktioille, joten canary-vaivauksen aikana vanhat asiakkaat pysyvät yhteensopivina. Numerot perustuvat vain tuloshakemiston `func.rs`-tiedostoon: jos tämä puuttuu vaikka muut generoidut tiedostot ovat olemassa, tai tiedosto ei ole luettavissa eikä jäsennettävissä, generointi epäonnistuu eikä numerointia uudelleenajeta. Koko tuloshakemiston poistaminen on ainoa tapa käynnistää eksplisiittinen uudelleennumerointi.

## Syöteparametrien kääsely

Liiketoimintasyötetiedot dekoodataan yhdestä paikasta:

- Ilman liiketoimintasyötteitä: pyynnön kuorma on tyhjä.
- Ainoa liiketoimintasyöte on rakenne: rakenne dekoodataan suoraan.
- Ainoa liiketoimintasyöte on skaalari, säiliö, tuplanellys tai lajike, tai syötteitä on useampia: generoidaan piilokääsely `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` säilyttää lainan, joten kääselyrakenne saa elinajan; `&[u8]` tallennetaan `Vec<u8>`-muodossa ja lainataan vasta kutsun hetkellä.
- Jatkon peräkkäiset `Option<T>`-kentät saavat automaattisesti `#[icode(default)]`-attribuutin, joten vanhemmat asiakkaat voivat jättää ne pois.

Jokaiselle reitille generoidaan myös `RpcHandler`-rajapintaa toteuttava `Service` sekä `Router::put`-metodiin tarkoitettu `service()`-konstruktori.

## Tyyppien saavutettavuus

Skannari seuraa syöteparametreja, palautusarvoja, virtauksen elementtejä ja liiketoimintavirheitä pitkin `mod`-, `use`- ja `pub use`-lausoja, kattaa työpään polkuriippuvuudet ja generoi vain todella saavutettavat tyypit.

- Generiiset rakenteet ja lajikkeet monoteisoidaan konkreettisten argumenttien mukaan.
- `type`-aliasit puretaan automaattisesti; `--bigint-type`-lipulla määritellyt aliasit eivät generoi tiedostoja, vaan käyttävät suoraan BigInt-koodausta/-dekoodausta.
- Kenttien `#[icode(skip)]`, `#[icode(default)]` ja kirjaimelliset `#[icode(default = ...)]` synkronoidaan skeemaan; paljas `#[icode(default)]` johtaa vain staattisesti toistettavan `Default::default()` perusteella.
- Säiliötason ja kentätason `#[icode(...)]`-attribuutit jäsennetään tiukasti; tuntemattomat attribuutit ja `default = ...` aiheuttavat aina virheen.
- Manuaalinen `Default`, lajikkeesta puuttuva tai useampi `#[default]`, `Result`-kenttä, oletusarvo ei ole kirjain, oletuskentän jälkeen on merkitsemätön kenttä, tai saavutettavasta tyypistä puuttuu `Encode` tai `Decode` -derivoinnilla, generointi epäonnistuu ja ilmoittaa alkuperäisen tiedoston ja rivin numeron.

## Etupään tulosteet

Etupään tulosteet vastaavat `icode.js`-määritelmää:

- Toistuvat monimutkaiset lausekkeet faktoroitu `_e.js`- ja `_d.js`-tiedostoihin, `/*#__PURE__*/`-merkinnällä; saman nimiavaruuden wire-muodoltaan samankaltaiset tyypit re-exportataan ensimmäisen kooderin kautta.
- Jokaiselle nimetylle tyypille generoidaan `<Name>E.js` ja `<Name>D.js`.
- Rakenteiden kenttäindeksit eksportoidaan muodossa `export const Name = { field: 0 }`; lajikkeiden varianttien numerot eksportoidaan samoin.
- Jokaiselle reitille generoidaan `<route>.js`, joka tuoo `--runtime`-polusta `req`in ja `stream`in sekä sitoo funktion numeron, syötekooderin, tuloksen dekooderin ja virheen dekooderin.
- `ty.d.ts` deklaroii rakenteiden nimetyt tuplanellysset, vain luettavat indeksovakiot, lajikkeiden unionit ja kuormavariantit.
- `///`-kommentit siirretään läpi JS- ja `.d.ts`-tiedostoihin, muuntuen JSDociksi.

## Rajoitukset

- `HashMap`- ja `HashSet`-tyypeillä ei ole icode-koodaus- ja purkautustukea, joten käytä niiden sijaan `BTreeMap`- ja `BTreeSet`-tyyppiä.
- Rekursiiviset tyypit hylätään, koska generoidussa JS-koodauksessa ja purkautuksessa ei voi ilmaista syklejä.
- `&[u8]`-syöttöparametri purkautuu paketoitujen struktuurien sisällä `Vec<u8>`-tyyppinä ja lainataan vasta kutsuhetkellä, koska icode:llä ei ole lainatun tavunviilukkeen purkautinta.
- `Cow` tukee ainoastaan `str`-tyyppiä; eksplisiittisistä elinajoista sallitaan vain `'_`, `'static` ja nimetyt elinajat hylätään; muuttuvia lainattuja syöttöparametreja ei tueta.
- `cfg` ja `cfg_attr` eivät voi portata API-kohteita, struktuurien kenttiä eikä enum-variantteja; generaattori ei pysty arvoittamaan kohde-featureta komentoriviltä, vaan virhe ilmoitetaan lähdekoodin sijainnin kanssa.
