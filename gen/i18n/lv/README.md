[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angļu](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Vienkāršā ķīniešu](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API tehnoloģiju steka rīks skenēšanai bez makro un koda ģenerēšanai.

Tas nolasa Rust izcelsmes kodu no konvencijas noteiktās direktorijas, analizē visus sasniedzamos lineāro formātu tipus, kurus deklarē publiskās asinhronās funkcijas, un ģenerē stabilu Rust izplatītāju, kā arī pārlūkprogrammas kodēšanas un dekodēšanas moduļus, kas ir saderīgi ar Rust icode baitu līmenī.

## Instalēšana

```sh
cargo install --path gen
```

## Izmantošana

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametri:

- `<api_dir>`: direktorija, kurā atrodas `mod.rs` vai `lib.rs`; katra tajā esošā publiskā apakšmoduļa atbilst noteiktam maršruta grupējumam.
- `--rs`: ģenerētie faili `func.rs`, `mod.rs` un katra maršruta izplatītāja direktorijas.
- `--js`: ģenerēto kodēšanas un dekodēšanas moduļu, konstantu un `.d.ts` deklarāciju direktorija.
- `--runtime`: priekšgala izpildlaika importēšanas ceļš; noklusējuma vērtība ir `./_.js`.
- `--icode-pkg`: priekšgala icode izpildlaika pakotnes nosaukums vai izcelsmes koda ceļš; noklusējuma vērtība ir `@i18n.site/icode`.
- `--bigint-type`: tipa aliasi, kas jāmapē uz `u64n` vai `i64n` BigInt kodēšanu un dekodēšanu; tos var norādīt vairākas reizes vai atdalīt ar komatiem.

## Skenēšanas konvencija

Maršruti ir publiskie apakšmoduļi direktorijā `api_dir`; katra publiskā `async fn` moduļa iekšpusē ir saskarne, un parametru secība atbilst lineārā formāta secībai. Arī maršruta iekšienē ievietotie publiski moduļi joprojām tiek pieskaitīti šai maršruta grupai.

Rāmjas parametri netiek iekļauti priekšgala signatūrā:

- `&Ctx`.
- `SetCookie` un `SetHeader`; ja parādās jebkurš no tiem, saskarne tiek atzīmēta kā tāda, kas raksta atbildes galvenes.
- `Ext<T>`; pēc izņemšanas no pieprasījuma konteksta tiek pārraidīts kā `Ext(Rc<T>)`.
- `StreamTx<T>`; saskarne tiek atzīmēta kā servera pusē noticoša plūsmas izsaukums, un elementu tips ir `T`.

Pārējie parametri ir lietišķie ieejas parametri. Funkcija atgriež `hio_api_core::Result<T>` vai `hio_api_core::Result<T, E>`, bet plūsmas funkcija atgriež `hio_api_core::Result<()>` vai `hio_api_core::Result<(), E>`. Lineārā līmeņa `Result<T, E>` ieejas parametram vai plūsmas elementam obligāti jānorāda abi tipa parametri, un tie jāattēlo kā `core::result::Result`.

Ģenerēto produktu ceļiem jābūt ASCII. Ceļi pēc ASCII reģistra salikšanas tiek pārbaudīti pret iebūvētajiem failiem un savstarpēji; ne-ASCII ceļi vai konflikti izraisa darbības pārtraukšanu pirms jebkura faila izrakstīšanas.

## Stabilo funkciju numuri

Pirms ģenerēšanas tiek nolasīts iepriekšējais `Func` enumerāts. Esošo variantu numuri tiek saglabāti, bet dzēsto variantu numuri tiek atstāti komentārā `// Variant = Id,`; jauniem variantiem numuri tiek piešķirti pēc vēsturiski lielākā numura. Numuri netiek pārdalīti citām funkcijām, tāpēc pelēkās zonas jaunināšanas laikā vecie klienti joprojām ir saderīgi. Numuri tiek ņemti tikai no izvades direktorijas esošā `func.rs`; ja tas trūkst, bet citi ģenerētie faili joprojām pastāv, ir nolasāmi vai saprotami, ģenerēšana nekavējoties neizdodas, nevis tiek piešķirti jauni numuri. Skaidra pārskaļošana notiek tikai, izdzēšot visu izvades direktoriju.

## Ieejas parametru ietīšana

Visi lietišķie ieejas parametri tiek dekodēti vienā vietā:

- Ja lietišķo ieejas parametru nav, pieprasījuma slodze ir tukša.
- Ja vienīgais lietišķais ieejas parametrs ir struktūra, tā tiek dekodēta tieši.
- Ja vienīgais lietišķais ieejas parametrs ir skālis, konteiners, kuple vai enumerāts, vai arī ir vairāki ieejas parametri, tiek ģenerēta slēpta struktūra `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` tiek saglabāts kā aizņēmums, tāpēc ietverošā struktūra iegūst dzīves ciklu; `&[u8]` tiek glabāts kā `Vec<u8>`, bet izsaukuma laikā no tā tiek ņemts aizņēmums.
- Pēdējiem pēc kārtas nākošajiem `Option<T>` automātiski tiek pievienots `#[icode(default)]`, lai vecie klienti tos varētu izlaist.

Katram maršrutam tiek ģenerēts arī `Service`, kas īsteno `RpcHandler`, un `service()` konstruktors, ko var izmantot kopā ar `Router::put`.

## Tipu sasniedzamība

Skenētājs izseko `mod`, `use` un `pub use` pa ieejas parametriem, atgriežamajām vērtībām, plūsmas elementiem un lietišķajām kļūdām, ietverot visas apjozošās darba telpas ceļu atkarības, un ģenerē tikai patiešām sasniedzamos tipus.

- Ģeneriskās struktūras un enumerāti tiek monomorfizēti atbilstoši konkrētajiem argumentiem.
- `type` aliasi tiek automātiski izvērsti; ar `--bigint-type` norādītie aliasi failus neģenerē, bet izmanto BigInt kodēšanu un dekodēšanu tieši.
- Lauciņiem norādītie `#[icode(skip)]`, `#[icode(default)]` un literalie `#[icode(default = ...)]` tiek sinhronizēti shemā; atsevišķs `#[icode(default)]` tiek interpretēts tikai kā statiski reproducējams `Default::default()`.
- Konteinera līmeņa un lauciņu līmeņa `#[icode(...)]` tiek stingri parsēti; nezināmi atribūti un `default = ...` vienmēr izraisa kļūdu.
- Ja ir rakstīts manuāls `Default`, enumerātam trūkst vai ir vairāki `#[default]`, `Result` lauciņam, noklusējuma vērtība nav literalis, pēc noklusējuma lauciņa seko vēl kāds nenozīmēts lauciņš, vai sasniedzamajam tipam trūkst `Encode` vai `Decode` izveduma, ģenerēšana neizdodas, norādot avota failu un rindas numuru.

## Priekšgala produkti

Priekšgala produkti atbilst `icode.js`:

- Atkārtoti sarežģīti izteikumi tiek izdalīti failos `_e.js` un `_d.js` un atzīmēti ar `/*#__PURE__*/`; vienā telpā esoši tipi ar identisku lineāro formātu tieši pārraida pirmo kodētāju un dekodētāju.
- Katram nosauktam tipam tiek ģenerēti `<Name>E.js` un `<Name>D.js>`.
- Struktūras lauciņu indeksi tiek eksportēti kā `export const Name = { field: 0 }`; enumerāta variantu numuri tiek eksportēti līdzīgi.
- Katram maršrutam tiek ģenerēts `<route>.js`, kas no `--runtime` importē `req` un `stream` un piesaista funkcijas numuru, ieejas parametru kodētāju, rezultāta dekodētāju un kļūdas dekodētāju.
- `ty.d.ts` deklarē struktūras nosauktas kuple, tikai lasāmus indeksu konstantus, enumerātu apvienojumus un variantus ar slodzi.
- `///` komentāri tiek pārraidīti uz JS un `.d.ts`, pārvēršoties par JSDoc.

## Ierobežojumi

- `HashMap` un `HashSet` neatbalsta icode kodēšanu un dekodēšanu; lūdzu, izmantojiet `BTreeMap` un `BTreeSet`.
- Rekursīvi tipi tiks noraidīti, jo ģenerētais JS kodētājs un dekodētājs nespēj izteikt cikliskumu.
- Ieejas parametrs `&[u8]` iepakotajā struktūrā tiek dekodēts kā `Vec<u8>`, un izsaukuma laikā no tā tiek veidota aizŅēmšana, jo icode neparedz dekodētāju aizņemtām baitu šķēlēm.
- `Cow` atbalsta tikai `str`; skaidri norādīti dzīves cikli drīkst būt tikai `'_` — `'static` un nosaukti dzīves cikli tiks noraidīti; maināmas aizŅemšanas ieejas parametri netiek atbalstīti.
- `cfg` un `cfg_attr` nevar kontrolēt API vienumu, struktūras lauku un enumerācijas variantu pieejamību; ģenerators nevar komandrindā izvērtēt mērķa funkciju un parādīs kļūdu kopā ar avotkoda atrašanās vietu.
