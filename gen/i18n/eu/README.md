[![lizentzia](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Ingelesa](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Txineraz sinplifikatua](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API multzoerako makrorik gabeko eskaneatze- eta kode-sorkuntzako tresna bat.

Rust-en iturri-kodea konbentziozko direktorio batekin irakurtzen du, funtzio asinkrono publikotatik iristeko moduko wire-formatuko mota guztiak ebazten ditu, eta Rust-en dispatxadore egonkor bat ateratzen du, baita Rust-en icode-rekin byte-mailan bateragarriak diren arakatzaileetarako kodetze-/deskodetze-moduluak ere.

## Instalazioa

```sh
cargo install --path gen
```

## Erabilera

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametroak:

- `<api_dir>`: `mod.rs` edo `lib.rs` daukan direktorioa; haren azpiko azpimodulu publiko bakoitza bide-talde bati dagokio.
- `--rs`: `func.rs`, `mod.rs` eta bide bakoitzeko dispatxadore-fitxategiak sortzeko helbidea.
- `--js`: Kodetze-/deskodetze-moduluak, konstanteak eta `.d.ts` deklarazioak sortzeko helbidea.
- `--runtime`: Frontend-eko runtimearen inportazio-bidea; lehenetsita, `./_.js`.
- `--icode-pkg`: Frontend-eko icode runtimearen paketearen izena edo iturri-helbidea; lehenetsita, `@i18n.site/icode`.
- `--bigint-type`: `u64n` edo `i64n` BigInt kodetze-/deskodetzeari mapatzeko mota-aliaseak; behin edo hainbat aldiz eman daitezke, konkak bereizita.

## Eskaneatze-arauak

Bideak `api_dir`-ren azpiko azpimodulu publikoak dira; modulu baten barruko `async fn` publiko bakoitza interfaze bat da, eta parametroen ordenak wire-formatuko ordena zehazten du. Bide baten azpiko modulu publiko nestatuak bide-talde horretan geratzen dira.

Markoaren parametroak frontend-eko sinaduretaz kanpo geratzen dira:

- `&Ctx`.
- `SetCookie` eta `SetHeader`—bata edo bestea agertuz gero, interfazea erantzunaren kabeserak idazteko gisa markatzen da.
- `Ext<T>`—eskaeraren testuingurutik ateratzen da eta `Ext(Rc<T>)` gisa pasatzen da.
- `StreamTx<T>`—interfazea zerbitzari-aldeko fluxu-dei gisa markatzen du; sarrera-mota `T` da.

Gainerako parametro guztiak negozio-sarrerakoak dira. Funtzioak `hio_api_core::Result<T>` edo `hio_api_core::Result<T, E>` itzultzen du; fluxu-funtzioek `hio_api_core::Result<()>` edo `hio_api_core::Result<(), E>` itzultzen dute. Wire-mailako `Result<T, E>` sarrera-parametroek edo fluxu-elementuek bi mota-parametroak esplizituki adierazi behar dituzte, eta `core::result::Result` gisa errendatzen dira.

Sortutako artifatuen bideak ASCIIak izan behar dira. ASCIIaren kasu-aldaketa egin ondoren, bideak duplikatuen arabera berrikusten dira fitxategi integratuekin eta elkarren artean; bide ez-ASCIIak edo gatazkak fitxategirik idatzi aurretik eten egiten dute.

## Funtzioen zenbakiztapen egonkorra

Sortu aurretik, aurreko `Func` enum-a irakurtzen da. Badira aldaerek beren zenbakiak mantentzen dituzte; ezabatutako aldaerak `// Variant = Id,` iruzkin gisa gordetzen dira; aldaera berriek historikoko zenbaki handienaren ondoren jarraitzen dute. Zenbakiak ez zaizkie inoiz beste funtzio batzuei berriz esleitzen, beraz bezero zaharrak kanari-eguneratzeetan bateragarri jarraitzen dute. Zenbakiak irteerako direktoriorako `func.rs` fitxategitik soilik datoz: fitxategi hori falta bada, baina sortutako beste fitxategiak oraindik badira, irakurtezinak edo analizaezinak badira, sortzea zuzenean huts egiten du, zenbakiak berriz esleitzeko ordez; irteerako direktorio osoa ezabatzea da zenbakiak berriz esleitzeko modu argia.

## Sarrerako parametroen bildura

Negozio-sarrerako parametroak modu uniformean deskodetzen dira puntu bakarrean:

- Negozio-sarrerako parametrorik ez: eskaeraren karga hutsik dago.
- Negozio-sarrera bakarra struct bat da: struct-a zuzenean deskodetzen da.
- Negozio-sarrera bakarra eskalar, kontainer, tupla edo enum bat bada, edo sarrera anitz bada: ezkutuko `#[derive(icode::Decode)] struct __<Route><Fn>Args` bat sortzen da.
- `&str` maileguak mantentzen dira, beraz, bildura-struct-ak bizitza-aldia darama; `&[u8]` `Vec<u8>` gisa gordetzen da eta deialdiaren unean berriz maileguan hartzen da.
- Amaitzeko jarraian dauden `Option<T>` eremuek automatikoki jasotzen dute `#[icode(default)]`, beraz bezero zaharrek haiek utz ditzakete.

Bide bakoitzak, halaber, `RpcHandler` inplementatzen duen `Service` bat eta `Router::put`-rekin erabiltzeko `service()` sortzaile bat sortzen du.

## Moten iristekortasuna

Eskenatzaileak `mod`, `use` eta `pub use` jarraitzen ditu sarrerako parametroen, itzulerako balioen, streaming-eko sarreraren eta negozio-erroreen bidean, lan-espazioaren bide-mendekotasunak estaliz, eta benetan iristekoak diren motak soilik sortzen ditu.

- Egitura eta enum orokorrak haien mota-argudio konkretuen arabera monomorfizatzen dira.
- `type` aliasak automatikoki zabaltzen dira; `--bigint-type` bidez zehaztutako aliasak ez dute fitxategirik sortzen eta BigInt kodekera zuzenean erabiltzen dute.
- Eremu-mailako `#[icode(skip)]`, `#[icode(default)]` eta `#[icode(default = ...)]` literalek eskemara sinkronizatzen dira; `#[icode(default)]` hutsean, `Default::default()` estatikoki berrsortu daitekeenetik soilik eratortzen da.
- Kontainer-mailako eta eremu-mailako `#[icode(...)]` biak zorrotz analizatzen dira; ezezagunak diren atributuak eta `default = ...` beti sortzen dute erroreak.
- Sorteketa huts egingo du iturburu-fitxategia eta lerro-zenbakia emanez, `Default` implementazioa eskuz idatzi denean, enum batek `#[default]` falta denean edo hainbat dituenean, `Result` eremu bat badago, balio lehenetsia literal bat ez bada, lehenetsitako eremu baten ondoren lehenetsitako eremurik gabeko eremu bat badago, edo iristen den mota batek `Encode`/`Decode` deribatuak falta baditu.

## Frontend artefaktuak

Frontend artefaktuak `icode.js`-aren ispiluak dira:

- Behin eta berriz agertzen diren adierazpen konposatuak `_e.js` eta `_d.js` fitxategietara ateratzen dira, `/*#__PURE__*/` markarekin; namespace berean wire formatu berdinak dituzten motek lehenengo kodekoa zuzenean berr-esportatzen dute.
- Izeneko mota bakoitzak `<Name>E.js` eta `<Name>D.js` sortzen ditu.
- Egitura-eremuen indizeak `export const Name = { field: 0 }` gisa esportatzen dira; enum-varianten zenbakiak ere modu berean esportatzen dira.
- Erreuta bakoitzak `<route>.js` sortzen du, `--runtime`-tik `req` eta `stream` inportatuz, eta funtzio-zenbakia, sarrerako kodetzailea, emaitzako deskodetzailea eta erroreako deskodetzailea lotuz.
- `ty.d.ts`-k egitura-tuple izendatuak, irakurketa-soilik indize-konstanteak, enum unionak eta karga daramaten variantak adierazten ditu.
- `///` dokumentazio-komentarioak JS-era eta `.d.ts`-ra eramaten dira, JSDoc bihurtuta.

## Mugak

- `HashMap` eta `HashSet` motek ez dute icode kodekorik; erabili `BTreeMap` eta `BTreeSet` horren ordez.
- Mota errekurtsiboak baztertzen dira, sortutako JS kodekoak zikloak adierazi ezin baititu.
- `&[u8]` sarrerak `Vec<u8>` gisa deskodetzen dira egitura bildunkoan, eta deialdi-unean berriro maileguratzen dira, icode-k ez baitu mailegatutako byte-bajuen deskodetzailerik.
- `Cow`-k `str` soilik onartzen du; bizi-aldai esplizituek `'_` soilik onartzen dute, eta `'static` eta izendatutako bizi-aldaiak baztertzen dira; mailegu aldatzaileko sarrerak ez daude onartuta.
- `cfg` eta `cfg_attr` ezin dira erabili API elementuak, egitura-eremuak edo enum-variantak baldintzatzeko; sortzaileak ezin du komando-lerroan helburuko ezaugarria ebaluatu, eta iturburu-kodearen kokalekua adierazten duen errorea emango du.
