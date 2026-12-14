[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglų kalba](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Paprastoji kinų kalba](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API technologijų krūvos be makro skenavimo ir kodo generavimo įrankis.

Jis skaito Rust šaltinį numatytaisiais katalogais, analizuoja visus viešoms asinchroninėms funkcijoms pasiekiamus virto formato tipus ir generuoja stabilų Rust skirstytuvą bei naršyklės kodavimo ir dekodavimo modulius, baitų lygmeniu atitinkančius Rust icode.

## Įdiegimas

```sh
cargo install --path gen
```

## Naudojimas

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametrai:

- `<api_dir>`: katalogas, kuriame yra `mod.rs` arba `lib.rs`; kiekvienas jame esantis viešas submodulis atitinka maršrutų grupę.
- `--rs`: išvesties `func.rs`, `mod.rs` ir kiekvieno maršruto skirstytuvo katalogai.
- `--js`: išvesties kodavimo ir dekodavimo modulių, konstantų bei `.d.ts` deklaracijų katalogas.
- `--runtime`: priekinės dalies paleidimo aplinkos importo kelias, pagal nutylėjimą `./_.js`.
- `--icode-pkg`: priekinės dalies icode paleidimo aplinkos paketo pavadinimas arba šaltinio kodo kelias, pagal nutylėjimą `@i18n.site/icode`.
- `--bigint-type`: tipų aliasai, kuriuos reikia susieti su `u64n` arba `i64n` BigInt kodavimu ir dekodavimu; galima nurodyti kelis kartus arba atskirti kableliais.

## Skenavimo taisyklės

Maršrutai yra vieši submoduliai kataloge `api_dir`; kiekvienas modulyje esantis viešas `async fn` yra sąsaja, o parametrų eilė atitinka virto formato eilę. Maršrute esantys įterpti vieši moduliai vis tiek priskiriami tam pačiai maršrutų grupei.

Karkaso parametrai nepatenka į priekinės dalies signatūrą:

- `&Ctx`.
- `SetCookie` ir `SetHeader` – atsiradus bet kuriam iš jų, sąsaja pažymima kaip rašanti į atsakymo antraštes.
- `Ext<T>` – ištraukiama iš užklausos konteksto ir perduodama kaip `Ext(Rc<T>)`.
- `StreamTx<T>` – pažymi sąsają kaip serverio srautinį kvietimą, kurio elementų tipas yra `T`.

Kiti parametrai yra verslo įvesties parametrai. Funkcija grąžina `hio_api_core::Result<T>` arba `hio_api_core::Result<T, E>`, o srautinė funkcija – `hio_api_core::Result<()>` arba `hio_api_core::Result<(), E>`. Virto lygio `Result<T, E>` įvesties parametrai arba srauto elementai turi aiškiai nurodyti abu tipų parametrus ir būti atvaizduojami kaip `core::result::Result`.

Generuojamų rezultatų keliai turi būti ASCII. Suligžius kelius pagal ASCII didžiąsias ir mažąsias raides, jie lyginami su integruotais failais ir tarpusavyje; ne-ASCII keliai arba konfliktai sustabdo generavimą prieš bet kurio failo išvedimą.

## Stabilus funkcijų numeravimas

Prieš generuojant skaitomas ankstesnis `Func` enumeracija. Esamos atmainos išlaiko savo numerius, o ištrintos atmainos paliekamos su `// Variant = Id,` komentaru; naujos atmainos numeriuojamos po didžiausio istorinio numerio. Numeriai neperduodami kitoms funkcijoms, todėl per laipsnišką atnaujinimą seni klientai išlieka suderinami. Numeriai gaunami tik iš išvesties katalogo esančio `func.rs`: jei jo nėra, o kiti generuoti failai vis dar egzistuoja, yra neskaitomi arba neįskaitomi, generavimas iškart nepavyksta, o ne pradedamas naujas numeravimas; norint aiškiai perrūšiuoti numerius, reikia ištrinti visą išvesties katalogą.

## Įvesties parametrų apvyniojimas

Visi verslo įvesties parametrai dekoduojami vienoje vietoje:

- Jei verslo įvesties parametrų nėra, užklausos naudingasis krūvis yra tuščias.
- Jei vienintelis verslo įvesties parametras yra struktūra, ji dekoduojama tiesiogiai.
- Jei vienintelis verslo įvesties parametras yra skaliaras, konteineris, tuplis arba enumeracija, arba jei įvesties parametrų yra keli, generuojamas paslėptas `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` išlaikomas kaip nuoroda, todėl apvyniojimo struktūrai priskiriamas gyvenimo ciklas; `&[u8]` saugomas kaip `Vec<u8>`, o kvietimo metu iš jo imama nuoroda.
- Pabaigoje esantys iš eilės `Option<T>` automatiškai pažymimi su `#[icode(default)]`, todėl seni klientai juos gali praleisti.

Kiekvienam maršrutui taip pat generuojamas `Service`, implementuojantis `RpcHandler`, ir `service()` konstruktorius, skirtas naudoti su `Router::put`.

## Tipų pasiekiamumas

Skeniruotuvas seka `mod`, `use` ir `pub use` per įvesties parametrus, grąžinamas reikšmes, srauto elementus ir verslo klaidas, apima visą darbo srities kelio priklausomybes ir generuoja tik iš tiesų pasiekiamus tipus.

- Generinės struktūros ir enumeracijos monomorfizuojamos pagal konkrečius argumentus.
- `type` aliasai automatiškai išskleidžiami; `--bigint-type` nurodyti aliasai failų negeneruoja ir naudoja BigInt kodavimą bei dekodavimą tiesiogiai.
- Laukų atributai `#[icode(skip)]`, `#[icode(default)]` ir literalas `#[icode(default = ...)]` sinchroniškai įtraukiami į schemą; atskiras `#[icode(default)]` grindžiamas tik statiniu būdu atkuriamu `Default::default()`.
- Konteinerio ir laukų lygio `#[icode(...)]` atributai griežtai tikrinami; nežinomi atributai ir `default = ...` visada sukelia klaidą.
- Generavimas nepavyksta ir nurodomas šaltinio failas bei eilutė, jei: rankiniu būdu parašytas `Default`, enumeracijai trūksta `#[default]` arba jų yra keli, `Result` laukas, numatytoji reikšmė nėra literalas, po numatytuoju lauku yra nenumatytas laukas, arba pasiekiamam tipui trūksta `Encode` ar `Decode` išvesties.

## Priekinės dalies rezultatai

Priekinės dalies rezultatai atitinka `icode.js`:

- Pakartotinės sudėtinės išraiškos išskiriamos į `_e.js` ir `_d.js` ir pažymimos `/*#__PURE__*/`; tame pačiame erdvės pavadinime tipai su vienodu virto formatu tiesiogiai perkeliama iš pirmojo kodavimo ir dekodavimo modulio.
- Kiekvienam pavadintam tipui generuojami `<Name>E.js` ir `<Name>D.js>`.
- Struktūros laukų indeksai eksportuojami kaip `export const Name = { field: 0 }`; enumeracijos atmainų numeriai taip pat eksportuojami.
- Kiekvienam maršrutui generuojamas `<route>.js`, importuojantis `req` ir `stream` iš `--runtime` ir susiejantis funkcijos numerį, įvesties parametrų koduoklį, rezultatų dekoduoklį bei klaidų dekoduoklį.
- `ty.d.ts` deklaruoja struktūrų pavadintus tuple, tik skaitymo indeksų konstantas, enumeracijos junginius ir variantus su naudinguoju krūviu.
- `///` komentarai perduodami į JS ir `.d.ts`, konvertuojami į JSDoc.

## Apribojimai

- `HashMap` ir `HashSet` neturi icode kodavimo ir dekodavimo, todėl naudokite `BTreeMap` ir `BTreeSet`.
- Rekursyvūs tipai bus atmesti, nes sugeneruotas JS kodavimas ir dekodavimas negali išreikšti ciklų.
- Įvesties parametras `&[u8]` supakuotoje struktūroje dekoduojamas kaip `Vec<u8>`, o kviečiant jis perimamas kaip nuoroda, nes icode neturi skolinamų baitų skilties dekoderio.
- `Cow` palaiko tik `str`; aiškiai nurodyti gyvavimo ciklai gali būti tik `'_`, o `'static` ir vardinti gyvavimo ciklai bus atmesti; kintamosios nuorodos įvesties parametrai nepalaikomi.
- `cfg` ir `cfg_attr` negali valdyti API elementų, struktūrų laukų ir enumeracijų variantų; generatorius negali komandų eilutėje įvertinti tikslo funkcijos ir praneš apie klaidą nurodydamas šaltinio kodo vietą.
