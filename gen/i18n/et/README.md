[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglise](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Lihtsustatud hiina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API tehnoloogiastaki nullmakrodega skaneerimise ja koodi genereerimise tööriist.

Loeb kokkulepitud kataloogidest Rusti lähtekoodi, analüüsib kõigi avalike asünkroonsete funktsioonide kaudu saavutatavaid jooneformaaditüüpe ning väljastab stabiilse Rusti hajutaja ja brauseri kodeeri-d kodeerimismooduli, mis on Rusti icode'iga baittasandi täpsusega ühilduv.

## Paigaldamine

```sh
cargo install --path gen
```

## Kasutamine

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parameetrid:

- `<api_dir>`: kataloog, mis sisaldab `mod.rs` või `lib.rs`; iga avalik alamoodul selle all vastab ühele marsruudigrupile.
- `--rs`: väljundkataloogid `func.rs`-ile, `mod.rs`-ile ja igale marsruudi hajutajale.
- `--js`: väljundkataloogid kodeerimis-dekodeerimismoodulitele, konstantidele ja `.d.ts` deklareerimistele.
- `--runtime`: esmavastase käitumise ajakoha importpolü, vaikimisi `./_.js`.
- `--icode-pkg`: esmavastase icode käitumise ajakoha pakkinimi või lähtekoodi polü, vaikimisi `@i18n.site/icode`.
- `--bigint-type`: tüübialiased, mille tuleb kaardistada `u64n` või `i64n` BigInt kodeerimisele-dekodeerimisele; neid saab korrata või eraldada komadega.

## Skaneerimise kokkulepped

Marsruudid on `api_dir` all avalikud alamoodulid; iga avalik `async fn` moodulis on liides ja parameetrite järjestus vastab jooneformaadi järjestusele. Marsruudi all paiknevad avalikud alamoodulid kuuluvad endiselt samasse marsruudigruppi.

Raamistiku parameetrid ei sisaldu esmavastase allkirjas:

- `&Ctx`.
- `SetCookie` ja `SetHeader` – kui esineb mõlemast ükskõik milline, märgistatakse liides vastuse päiste kirjutamiseks.
- `Ext<T>` – ekstraheeritakse päringu kontekstist ja edastatakse kujul `Ext(Rc<T>)`.
- `StreamTx<T>` – märgistab liidese serveripoolseks voogedastuskutseks, mille üksuse tüüp on `T`.

Ülejäänud parameetrid on kõik äripõhised sisendparameetrid. Funktsioon tagastab `hio_api_core::Result<T>` või `hio_api_core::Result<T, E>`; voogedastusfunktsioon tagastab `hio_api_core::Result<()>` või `hio_api_core::Result<(), E>`. Joone tasandi `Result<T, E>` sisendparameetrid või voogu üksused peavad mõlemad tüüpargumendid selgelt esitama ja neid tuleb kujundada kui `core::result::Result`.

Genereeritud tulemiste polü peab olema ASCII. Pärast polüde ASCII-sõltumatu suurtähtede-väiketähtede teisendamist kontrollitakse neid sisseehitatud failide ja omavaheliste dubleeringute suhtes; mit-ASCII polü või konfliktid peatavad protsessi enne ühegi faili kirjutamist.

## Stabiilne funktsioonide nummerdamine

Enne genereerimist loetakse eelmise seansi `Func`-enumeraator. Olemasolevate variantide numbrid säilitatakse, kustutatud variandid jäetakse kommentaariga `// Variant = Id,` alles ning uued variandid saavad järjekindlalt numbrid pärast ajalooliselt suurimat numbrit. Numbreid ei määrata uuesti teistele funktsioonidele; halli skaala uuenduse ajal jäävad vanad kliendid endiselt ühilduvaks. Numbrid pärinevad ainult väljundkataloogi failist `func.rs`: kui see puudub, kuid teised genereeritud failid on endiselt olemas, loetamatud või analüüsimatud, ebaõnnestub genereerimine otse, selle asemel et numbreid uuesti määrata; kogu väljundkataloogi kustutamine on selge numberdamise taaskäivitamine.

## Sisendparameetrite pakendamine

Äripõhised sisendparameetrid dekodeeritakse ühes kohas:

- Äripõhised sisendparameetrid puuduvad: päringu kasuload on tühi.
- Ainus äripõhine sisendparameeter on struktuur: dekodeeritakse see struktuur otse.
- Ainus äripõhine sisendparameeter on skalaar, konteiner, tuple või enumeraator või sisendparameetreid on mitu: genereeritakse varjatud `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` säilitab viite, mistõttu pakendav struktuur kannab elutsüklit; `&[u8]` salvestatakse `Vec<u8>`-na ja viidatakse sellele alles kutse ajal.
- Viimastes positsioonides järjestikused `Option<T>` saavad automaatselt `#[icode(default)]`, nii et vanad kliendid võivad need välja jätta.

Iga marsruudi jaoks genereeritakse ka `Service`, mis rakendab `RpcHandler`-it, ning `service()` konstruktor, mida kasutatakse `Router::put`-is.

## Tüüpide saavutatavus

Skanner jälgib sisendparameetrite, tagastusväärtuste, voogedastuse üksuste ja ärivigade kaudu `mod`-, `use`- ja `pub use`-sõltuvusi, hõlmates töölaua polü sõltuvusi ning genereerib ainult tõepoolest saavutatavad tüübid.

- Generiilsed struktuurid ja enumeraatorid monostatiseeritakse konkreetsete tüüpargumentide järgi.
- `type`-aliased laienevad automaatselt; `--bigint-type`-iga määratud aliased ei genereeri faile, vaid kasutavad otse BigInt kodeerimist-dekodeerimist.
- Väljadele rakendatavad `#[icode(skip)]`, `#[icode(default)]` ja kirjelduslik `#[icode(default = ...)]` kantakse üle skeemi; üksildane `#[icode(default)]` tuletatakse ainult staatiliselt reprodutseeritava `Default::default()` põhjal.
- Nii konteineri tasandi kui ka välja tasandi `#[icode(...)]` analüüsitakse rangelt; tundmatud atribuudid ja `default = ...` põhjustavad vea.
- Käsitsi kirjutatud `Default`, puuduv või mitu `#[default]` enumeraatoris, `Result`-väljad, vaikimisi väärtus, mis pole kirjelduslik, märkimata vaikimisi väärtusega väljad pärast vaikimisi väärtusega välju või saavutatavad tüübid, millel puuduvad `Encode` või `Decode` delegeerimised – need põhjustavad genereerimise ebaõnnestumise koos allikafaili ja reanumbri näitamisega.

## Esmavastase tulemised

Esmavastase tulemised vastavad `icode.js`-ile:

- Korduvad keerukad väljendid tõmmatakse failidesse `_e.js` ja `_d.js` ning märgistatakse `/*#__PURE__*/`; sama nimiruumis ja sama jooneformaadiga tüübid eksportivad otse esimese kodeerimis-dekodeerimismooduli.
- Iga nimetatud tüübi jaoks genereeritakse `<Name>E.js` ja `<Name>D.js`.
- Struktuuriväljade indeksid eksportitakse kujul `export const Name = { field: 0 }`; samamoodi eksportitakse enumeraatori variantide numbrid.
- Iga marsruudi jaoks genereeritakse `<route>.js`, mis impordib `--runtime`-ist `req` ja `stream` ning seob funktsiooni numbri, sisendparameetrite kodeerija, tulemuse dekodeerija ja vea dekodeerija.
- `ty.d.ts` deklareerib struktuurid, nimetatud tuple'd, ainult lugemisega indekskonstandid, enumeraatorite liitliigid ja andmetega variandid.
- `///` kommentaarid kantakse läbi JS-ile ja `.d.ts`-ile, muundudes JSDoc-iks.

## Piirangud

- `HashMap` ja `HashSet` ei toeta icode kodeerimist ega dekodeerimist, seega kasutage asemel `BTreeMap` ja `BTreeSet`.
- Rekursiivsed tüübid lükatakse tagasi, sest genereeritud JS kodeerimine ja dekodeerimine ei suuda tsükleid väljendada.
- `&[u8]` sisendparameeter dekodeeritakse ümbritsevas struktuuris `Vec<u8>`-na ja laenatakse alles väljakutsel, kuna icode-l puudub baitide lõike laenamise dekooder.
- `Cow` toetab ainult `str`-i; eksploitsiitsed elutsüklid lubavad ainult `'_`-i, `'static` ja nimetatud elutsüklid lükatakse tagasi; muutuvate laenude sisendparameetrid ei ole toetatud.
- `cfg` ja `cfg_attr` ei saa juhtida API-elemente, struktuurivälju ega liitliikme variante; generaator ei suuda käsureal sihifunktsiooni hinnata ning teatab veast koos lähtekoodi asukohaga.
