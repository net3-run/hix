[![licencija](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglų](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Supaprastintoji kinų](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Nulinio makro skenavimo ir kodo generavimo įrankis hio API stakui.

Jis skaito Rust šaltinio kodą iš standartinio katalogo, nustato visus iš viešų asinchroninių funkcijų pasiekiamus laidinio formato tipus ir išveda stabilų Rust dispečterį kartu su naršyklės kodavimo/dekodavimo moduliais, kurie yra baitų suderinami su Rust icode.

## Diegimas

```sh
cargo install --path gen
```

## Naudojimas

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametrai:

- `<api_dir>`: katalogas, kuriame yra `mod.rs` arba `lib.rs`; kiekvienas po juo esantis viešas submodulis atitinka maršruto grupę.
- `--rs`: išvesties katalogas `func.rs`, `mod.rs` ir kiekvieno maršruto dispečterio failams.
- `--js`: išvesties katalogas kodavimo/dekodavimo moduliams, konstantoms ir `.d.ts` deklaracijoms.
- `--runtime`: priekinės dalies vykdomosios programos importavimo kelias, numatytoji `./_.js`.
- `--icode-pkg`: priekinės dalies icode vykdomosios programos paketo pavadinimas arba šaltinio kelias, numatytoji `@i18n.site/icode`.
- `--bigint-type`: tipo pseudonimai, skirti sujungti su `u64n` arba `i64n` BigInt kodavimu/dekodavimu; gali būti perduodami kartotinai arba atskirti kableliu.

## Skenavimo konvencijos

Maršrutai yra vieši submoduliai po `api_dir`; kiekviena vieša `async fn` modulyje yra sąsaja, o parametrų tvarka apibrėžia laidinio formato tvarką. Įterpti vieši moduliai po maršrutu lieka toje maršruto grupėje.

Karkaso parametrai neįtraukiami į priekinės dalies signatūras:

- `&Ctx`.
- `SetCookie` ir `SetHeader` — jei pasitaiko bent vienas iš jų, sąsaja žymima kaip rašanti atsakymo antraštes.
- `Ext<T>` — ištraukiama iš užklausos konteksto ir perduodama kaip `Ext(Rc<T>)`.
- `StreamTx<T>` — žymi sąsają kaip serverio pusės srauto skambutį; įėjimo tipas yra `T`.

Visi kiti parametrai yra verslo įvesties parametrai. Funkcija grąžina `hio_api_core::Result<T>` arba `hio_api_core::Result<T, E>`; srauto funkcijos grąžina `hio_api_core::Result<()>` arba `hio_api_core::Result<(), E>`. Laidinio lygio `Result<T, E>` įvesties parametrai arba srauto elementai turi aiškiai nurodyti abu tipų parametrus ir atvaizduojami kaip `core::result::Result`.

Generuojamų artefaktų keliai turi būti ASCII. Atlikus ASCII didžiųjų ir mažųjų raidžių lyginimą, keliai tikrinami dėl dublikatų, palyginti su integruotais failais ir tarpusavyje; ne-ASCII keliai arba konfliktai nutraukia procesą dar prieš rašant bet kokius failus.

## Stabilus funkcijų numeravimas

Prieš generavimą perskaitomas ankstesnis `Func` enumeracija. Esami variantai išlaiko savo numerius; ištrinti variantai išsaugomi kaip `// Variant = Id,` komentarai; nauji variantai tęsiami po didžiausio istorinio numerio. Numeriai niekada neperduodami kitoms funkcijoms, todėl seni klientai išlieka suderinami per kanarinius atnaujinimus. Numeriai gaunami tik iš `func.rs` išvesties kataloge: jei jo nėra, o kiti generuoti failai vis dar egzistuoja, yra neskaitomi arba neįskaitomi, generavimas iš karto nepavyksta, o ne atliekamas naujas numeravimas; visiškas išvesties katalogo ištrynimas yra aiškus būdas atlikti naują numeravimą.

## Įvesties parametrų apvyniojimas

Verslo įvesties parametrai vienodai dekoduojami vienoje vietoje:

- Nėra verslo įvesties parametrų: užklausos naudingoji apkrova yra tuščia.
- Vienintelis verslo įvesties elementas yra struktūra: struktūra dekoduojama tiesiogiai.
- Vienintelis verslo įvesties elementas yra skaliaras, konteineris, tupelis arba enumeracija, arba yra keli įvesties elementai: generuojama paslėpta `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` nuorodos išsaugomos, todėl apvyniojimo struktūra turi gyvavimo trukmę; `&[u8]` saugomas kaip `Vec<u8>` ir vėl nurodomas kvietimo metu.
- Pabaigoje einantys nuoseklūs `Option<T>` laukai automatiškai gauna `#[icode(default)]`, todėl senesni klientai gali juos praleisti.

Kiekvienas maršrutas taip pat generuoja `Service`, įgyvendinantį `RpcHandler`, ir `service()` konstruktorių, skirtą naudoti su `Router::put`.

## Tipų pasiekiamumas

Skeneris seka `mod`, `use` ir `pub use` kartu su įvesties parametrais, grąžinamomis reikšmėmis, srauto įrašais ir verslo klaidomis, apima kelio priklausomybes darbo erdvėje ir generuoja tik tikrai pasiekiamus tipus.

- Generinės struktūros ir enumeracijos monomorfizuojamos pagal jų konkrečius tipo argumentus.
- `type` aliasai automatiškai išplečiami; aliasai, nurodyti per `--bigint-type`, negeneruoja failų ir tiesiogiai naudoja BigInt kodavimą.
- Lauko lygio `#[icode(skip)]`, `#[icode(default)]` ir tiesioginis `#[icode(default = ...)]` sinchronizuojami su schema; paprastas `#[icode(default)]` išvedamas tik iš `Default::default()`, kurį galima statiškai atkurti.
- Tiek konteinerio lygio, tiek lauko lygio `#[icode(...)]` griežtai tikrinami; nežinomi atributai ir `default = ...` visada sukelia klaidas.
- Generavimas nepavyksta, nurodant pradinio failo ir eilutės numerį, kai `Default` įgyvendinimas parašytas rankiniu būdu, enumeracijai trūksta `#[default]` atributo arba jis turi kelis tokius, yra `Result` laukas, numatytoji reikšmė nėra literolas, laukas be aiškiai nurodytos numatytosios reikšmės seka po lauko su numatytąja reikšme arba pasiekiamam tipui trūksta `Encode`/`Decode` išvedimų.

## Frontend artefaktai

Frontend artefaktai atspindi `icode.js`:

- Pasikartojančios sudėtinės išraiškos išskiriamos į `_e.js` ir `_d.js` bei pažymimos `/*#__PURE__*/`; tipai, turintys identiškus tinklo formatus tame pačiame namespace, tiesiogiai reeksportuoja pirmąjį koduoklį.
- Kiekvienas pavadintas tipas sugeneruoja `<Name>E.js` ir `<Name>D.js`.
- Struktūros laukų indeksai eksportuojami kaip `export const Name = { field: 0 }`; enumeracijos variantų numeriai eksportuojami analogiškai.
- Kiekvienas maršrutas sugeneruoja `<route>.js`, importuodamas `req` ir `stream` iš `--runtime` bei susiejantis funkcijos numerį, įvesties koduoklį, rezultato dekoduoklį ir klaidų dekoduoklį.
- `ty.d.ts` deklaruoja struktūrai priskirtus vadinamuosius tuple tipus, tik skaitymo indeksų konstantas, enumeracijos unijinius tipus ir duomenis nešančius variantus.
- `///` dokumentavimo komentarai perduodami į JS ir `.d.ts`, konvertuojami į JSDoc.

## Apribojimai

- `HashMap` ir `HashSet` neturi icode koduoklio; vietoj jų naudokite `BTreeMap` ir `BTreeSet`.
- Rekursiniai tipai atmetami, nes sugeneruotas JS koduoklis negali išreikšti ciklų.
- `&[u8]` įvestys apvalkalo struktūroje dekoduojamos kaip `Vec<u8>` ir pakartotinai perimamos kvietimo metu, nes icode neturi dekoduoklio pasiskolintiems baitų segmentams.
- `Cow` palaiko tik `str`; aiškiai nurodyti gyvenimo ciklai leidžia tik `'_`, o `'static` ir pavadinimus turintys gyvenimo ciklai atmetami; kintamosios paskolos įvestys nepalaikomos.
- `cfg` ir `cfg_attr` negali būti naudojami API elementams, struktūros laukams ar enumeracijos variantams valdyti; generatorius komandinėje eilutėje negali įvertinti tikslinės funkcijos ir praneš apie klaidą nurodydamas pradinio kodo vietą.
