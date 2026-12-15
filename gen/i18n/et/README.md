[![litsents](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![inglise](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![lihtsustatud hiina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Nullmakrodega skaneerimis- ja koodigeneraator hio API-kihile.

See loeb Rusti lähtekoodi tavakataloogist, lahendab kõik avalikest async-funktsioonidest kättesaadavad võrguvormingu tüübid ning väljastab stabiilse Rusti dispatcheri koos brauseri kodeerimis-/deseenimismoodulitega, mis on baiti tasemel ühilduvad Rusti icode'iga.

## Paigaldamine

```sh
cargo install --path gen
```

## Kasutamine

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parameetrid:

- `<api_dir>`: kataloog, mis sisaldab `mod.rs` või `lib.rs`; iga avalik alamoodul selle all vastab marsruudigrupile.
- `--rs`: väljundkataloog `func.rs`-ile, `mod.rs`-ile ja marsruudipõhistele dispatcherfailidele.
- `--js`: väljundkataloog kodeerimis-/deseenimismoodulitele, konstantidele ja `.d.ts` deklaratsioonidele.
- `--runtime`: imporditeekond frontendi käituskeskkonnale, vaikimisi `./_.js`.
- `--icode-pkg`: paketi nimi või lähtekoodi teekond frontendi icode käituskeskkonnale, vaikimisi `@i18n.site/icode`.
- `--bigint-type`: tüübi aliasid, mille kaardistatakse `u64n` või `i64n` BigInt kodeerimiseks/deseenimiseks; võib esitada korduvalt või komaga eraldatult.

## Skaneerimise konventsioonid

Marsruudid on avalikud alamoodulid kataloogis `api_dir`; iga avalik `async fn` moodulis on liides ja parameetrite järjestus määrab võrguvormingu järjestuse. Marsruudi all olevad sisseehitatud avalikud moodulid jäävad sellesse marsruudigruppi.

Raamistiku parameetrid jäetakse frontendi signatuuridest välja:

- `&Ctx`.
- `SetCookie` ja `SetHeader` — kui mõni neist esineb, märgistatakse liides vastuse päiste kirjutajana.
- `Ext<T>` — eraldatakse päringu kontekstist ja antakse edasi kujul `Ext(Rc<T>)`.
- `StreamTx<T>` — märgistab liidese serveripoolseks voogedastuskutseks; sisendtüüp on `T`.

Kõik ülejäänud parameetrid on ärisisendparameetrid. Funktsioon tagastab `hio_api_core::Result<T>` või `hio_api_core::Result<T, E>`; voogedastusfunktsioonid tagastavad `hio_api_core::Result<()>` või `hio_api_core::Result<(), E>`. Võrgutaseme `Result<T, E>` sisendparameetrid või voogu elemendid peavad selgitama mõlemad tüüpiparameetrid ja kujutatakse kui `core::result::Result`.

Genereeritud artefaktide teed peavad olema ASCII. Pärast ASCII suurtähtede väiketähtedeks teisendamist kontrollitakse teede dubleeritust nii sisseehitatud failide kui ka omavaheliselt; mitte-ASCII teed või konfliktid katkestitakse enne ühegi faili kirjutamist.

## Stabiilne funktsioonide nummerdamine

Enne genereerimist lugatakse eelmine `Func`-enum. Olemasolevad variandid säilitavad oma numbreid; kustutatud variandid jäetakse alles kommentaaride kujul `// Variant = Id,`; uued variandid jätkuvad pärast kõrgeimat ajaloolist numbrit. Numbreid ei määrata kunagi uuesti teistele funktsioonidele, nii et vanad kliendid jäävad canary-täienduste ajal ühilduvaks. Numbrid pärinevad ainult väljundkaustas asuvast failist `func.rs`: kui see puudub, samal ajal kui teised genereeritud failid on endiselt olemas, loetamatud või parseerimatud, ebaõnnestub genereerimine kohe selle asemel, et numbreid ümber määrata; kogu väljundkausta kustutamine on selgesõnaline viis numbrite ümbermääramiseks.

## Sisendparameetrite ümbertamine

Ärisisendite parameetrid dekodeeritakse ühtselt ühesainsas punktis:

- Ärisisendite parameetreid pole: päringu kasuload on tühjad.
- Ainus ärisisend on struktuur: struktuur dekodeeritakse otse.
- Ainus ärisisend on skalar, konteiner, tuple või enum või sisendeid on mitu: genereeritakse peidetud `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str`-viited säilitatakse, mistõttu kannab ümbertamisstruktuur elutsüklit; `&[u8]` salvestatakse vormis `Vec<u8>` ja võetakse uuesti viideks kutse ajal.
- Järgnevad järjestikused `Option<T>` väljad saavad automaatselt `#[icode(default)]`, nii et vanemad kliendid saavad need välja jätta.

Iga marsruut genereerib ka `Service`, mis rakendab `RpcHandler`-it, ning `service()`-konstruktori, mida kasutada koos `Router::put`-iga.

## Tüüpide ulatuvus

Skanner jälgib `mod`, `use` ja `pub use` sõlmi läbi sisendparameetrite, tagastusväärtuste, voogedastuse üksuste ja äriüksuste vigade, hõlmates tööruumi siseseid teesõltuvusi ning genereerib ainult tõeliselt ulatuvaid tüüpe.

- Üldistatud struktuurid ja enumid monomorfiseeritakse nende konkreetsete tüüpiargumentide põhjal.
- `type`-aliasid laiendatakse automaatselt; `--bigint-type` kaudu määratud aliasid ei genereeri faile ja kasutavad otse BigInt-kodeerit.
- Välja tasemel olevad `#[icode(skip)]`, `#[icode(default)]` ja kirjeldatud `#[icode(default = ...)]` sünkroonitakse skeemi; tühjalt `#[icode(default)]` tuletatakse ainult siis, kui `Default::default()` saab staatiliselt reprodutseerida.
- Nii konteineri tasemel kui ka välja tasemel olevad `#[icode(...)]` analüüsitakse rangelt; tundmatud atribuudid ja `default = ...` põhjustavad alati vea.
- Generatsioon ebaõnnestub, näidates lähtefaili ja reanumbrit, kui `Default`-rakendus on käsitsi kirjutatud, enumilt puudub `#[default]` või sellel on mitu, esineb `Result`-väli, vaikimisi väärtus ei ole liiteraal, väli ilma selgesõnalise vaikimisi väärtuseta järgneb vaikimisi väärtusega väljale või kättesaadaval tüübil puuduvad `Encode`/`Decode` tuletused.

## Frontendi artefaktid

Frontendi artefaktid peegeldavad `icode.js`-i:

- Korduvad liitväljendid ekstraheeritakse failidesse `_e.js` ja `_d.js`, märgistatuna `/*#__PURE__*/`-ga; samas nimeruumis olevad identse vöördformaadiga tüübid reeksportivad esimese kodeki otse.
- Iga nimetatud tüüp genereerib failid `<Name>E.js` ja `<Name>D.js`.
- Struktuuri väliindeksid eksportitakse kujul `export const Name = { field: 0 }`; enum-variantide numbrid eksportitakse samamoodi.
- Iga marsruut genereerib faili `<route>.js`, impordib `req` ja `stream` moodulist `--runtime` ning seob funktsiooni numbri, sisendi kodeeri, tulemuse dekodeeri ja vea dekodeeri.
- `ty.d.ts` deklareerib struktuuride nimetupleid, muutmatuid indeksi konstante, enum-ühendusi ja andmekandvaid variante.
- `///` dokumendikommentaarid kantakse edasi JS-ile ja `.d.ts`-ile, muundatuna JSDoc-iks.

## Piirangud

- `HashMap`-il ja `HashSet`-il puudub icode-kodek; kasutage selle asemel `BTreeMap`-i ja `BTreeSet`-i.
- Rekursiivsed tüübid lükatakse tagasi, kuna genereeritud JS-kodek ei suuda tsükleid väljendada.
- `&[u8]` sisendid dekodeeritakse ümbrevas struktuuris `Vec<u8>`-iks ja laenutatakse uuesti kutse ajal, kuna icode-l puudub laenatud baidilõikude dekodeerija.
- `Cow` toetab ainult `str`-i; selgesõnalised elutsüklid lubavad ainult `'_`-i, samas `'static` ja nimetatud elutsüklid lükatakse tagasi; muutlike laenutuste sisendid ei ole toetatud.
- `cfg` ja `cfg_attr` ei saa kasutada API-elementide, struktuuri väljade või enum-variantide piiramiseks; generaator ei suuda käsureal sihtfunktsionaali hinnata ja teatab veast koos lähtekoodi asukohaga.
