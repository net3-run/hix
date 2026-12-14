[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Ingelesa](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Txinera sinplifikatua](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API teknik-stackeko makraik gabeko eskaneatze eta kode-erantzeketa tresna.

Konbentsiozko direktorioetako iturri-kode Rust irakurten ditu, funtzio asinkrono publikoetatik iragar daitekeen wire-formatuko mota guztiak aztertzen ditu, Rust banatzaile egonkorrak eta Rust icode-rekin byte-mailako batetako nabigatzaile kode/deskode modulua irortzen du.

## Instalazioa

```sh
cargo install --path gen
```

## Erabilera

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametroak:

- `<api_dir>`: `mod.rs` edo `lib.rs` duen direktorioa; azpi-modulu publiko bakoitza bide-talde bat da.
- `--rs`: irteerako `func.rs`, `mod.rs` eta bide-banatzaile bakoitzeko direktorioak.
- `--js`: irteerako kode/deskode modulua, konstanteak eta `.d.ts` deklarazioen direktorioa.
- `--runtime`: aurrealde runtime-en inportazio-bidea, lehenetsia `./_.js`.
- `--icode-pkg`: aurrealde icode runtime-en pakete-izena edo iturri-bidea, lehenetsia `@i18n.site/icode`.
- `--bigint-type`: `u64n` edo `i64n` BigInt kode/deskode-ra mapatu beharreko mota-izenberdeak; berriz pasa daitezke edo konen bereizita.

## Eskaneatze konbentzioak

Bideak `api_dir`-eko azpi-modulu publikoak dira; moduluko `async fn` publiko bakoitza interfaze bat da, parametroen ordena wire-formatu ordena izanik. Bide baten azpiko modulu publiku murriztuak bide-talde berean geratzen dira.

Framework-en parametroek aurrealde sinatzaletan ez dute sartzen:

- `&Ctx`.
- `SetCookie` edo `SetHeader`; edozein agertzen bada, interfazea erantzun-buruak idazteko markatzen da.
- `Ext<T>`, eskaera-harremanetik ateratuta `Ext(Rc<T>)` gisa pasatzen da.
- `StreamTx<T>`, interfazea zerbitzari-side streaming deitza gisa markatzen du, sarrera-mota `T`.

Gainerako parametroak guztiak negozio-sarrera parametroak dira. Funtzioak `hio_api_core::Result<T>` edo `hio_api_core::Result<T, E>` itzultzen du; streaming funtzioak `hio_api_core::Result<()>` edo `hio_api_core::Result<(), E>` itzultzen du. Wire-mailako `Result<T, E>` sarrera edo streaming elementuak bi mota-parametroak adierazi behar ditu, eta `core::result::Result` gisa erakusten da.

Erortutako produktuen bideak ASCII izan behar dira. Bideak ASCII letra-handi-txiki batzean, barne fitxak eta elkarrekiko bikoizketa egiaztatzen da; ASCII ez den bidea edo inposizioa fitxarik idatzi aurretik geldiarazten da.

## Funtzio-zenbaki egonkorrak

Erantzeten aurretik aurreko `Func` enumera irakurten da. Aurreko aldaerezen zenbakiak mantentzen dira, ezabatutako aldaerak `// Variant = Id,` izenaz mantentzen dira, eta aldaer berriak historiko maximoaren ondoren jarraitzen dute. Zenbakiak ez dira funtzio berrietan berriz esleitzen; gris-igoera garaian behera-klientek oraindik bat datoz. Zenbakiak irteera direktorioko `func.rs`-tik baino ez dira: falta bada eta beste erortutako fitxak daude, irakurgaiak ez badira edo ezin bada aztertu, erantzeta zuzenean huts egingo du berriz-zenbakatu beharrean; irteera direktorio osoa ezabatzea da berriz-zenbakatze esplizitua.

## Sarrera-parametroen ingurua

Negozio sarrera parametroak leku bakarrean deskodetzen dira:

- Sarrera parametroik ez: eskaera-paketa hutsa da.
- Sarrera parametro bakarra egitura bat denean: egitura hori deskodetu zuzenean.
- Sarrera parametro bakarra eskalarra, ontzia, metak edo enumera bada, edo sarrera parametro anitz badira: ezkutuko `#[derive(icode::Decode)] struct __<Route><Fn>Args` sortu.
- `&str` maletua mantentzen da, ingurua-egiturak bizitartea darama; `&[u8]` `Vec<u8>` gisa gordetzen da, deitzean berriro maletua.
- Amaieran jarraian dauden `Option<T>`-ri automatikoki `#[icode(default)]` erantsiten zaio; bezero zaharrek utzi dezakete.

Bide bakoitzak `RpcHandler` inplementatzen duen `Service` eta `Router::put`-erako `service()` sortzailea ere sortzen du.

## Moten iragarritasuna

Eskanerak sarrera, itzulketa, streaming sarrera eta negozio-akats bideak jarraitzen ditu `mod`, `use` eta `pub use` bidez, lan-gunearen bide-eraginak estaltzen ditu, eta benetan iragar daitezkeen motak baino ez ditu sortzen.

- Jeneriko egitura eta enumerek erreal arguduen arabera monostatizatzen dira.
- `type` izenberdeak automatikoki zabaldu egiten dira; `--bigint-type`-k adierazitako izenberdeek fitxarik sortzen ez dute, zuzenean BigInt kode/deskode erabiltzen dute.
- Eremuen `#[icode(skip)]`, `#[icode(default)]` eta letraletako `#[icode(default = ...)]` eskemara sinkronizatzen dira; zuri `#[icode(default)]`-ak `Default::default()` estatiko-kopiatu ahal denaren arabera duzturatzen du.
- Ontzi-mailako eta eremu-mailako `#[icode(...)]` guztiak zorrotz aztertzen dira; ezezagun atributuak eta `default = ...`-ak beti akatsa eragiten dute.
- Eskritu `Default`, enumera `#[default]` falta edo anitz, `Result` eremuak, lehenetsia letra ez bada, lehenetsi eremuen ondoren lehenetsi gabeko eremua dago, edo iragar dezakeen motak `Encode`, `Decode` herentziarik ez badituzte, erantzeta huts egingo du eta iturri-fitxa eta lerro-zenbakia emango du.

## Aurrealde produktuak

Aurrealde produktuek `icode.js`-rekin bat datoz:

- Errepika konposatutako adierazpenak `_e.js` eta `_d.js`-ra kendu egiten dira, `/*#__PURE__*/` markoarekin; izendatutako izen-esparru berean wire-formatu berera duten motak zuzenean lehen kode/deskode erresleitzen dira.
- Mot izendatutako bakoitzak `<Name>E.js` eta `<Name>D.js` sortzen ditu.
- Egitura eremuen indeizea `export const Name = { field: 0 }` gisa esportatzen da; enumera aldaeren zenbakiak ere esportatzen dira.
- Bide bakoitzak `<route>.js` sortzen du, `--runtime`-tik `req` eta `stream` inportatuz, funtzio-zenbakia, sarrera kodeatzailea, emaitza deskodeatzailea eta akats deskodeatzailea lotuz.
- `ty.d.ts`-k egitura izendatutako metak, irakurketa-deibitu indeize konstantea, enumera elkartea eta karga-dun aldaerak deklaratu.
- `///` izenak JS eta `.d.ts`-ra pasatzen dira, JSDoc bihuruta.

## Murrizketak

- `HashMap` eta `HashSet` ez dute icode kodetza/deskodetza; `BTreeMap` eta `BTreeSet` erabili ordez.
- Mota errekursiboak errefusatu egingo dira, sortutako JS kodetza/deskodetzak ezin baititu zikloak adierazi.
- `&[u8]` sarrera-argumentuak baxkura-egituratan `Vec<u8>` gisa deskodetzen dira, eta deitzean maileguan hartzen dira, icode-k ez baitu byte-zati maileguko deskodetzailea.
- `Cow`-k `str` besterik ez du onartzen; bizitzaldi esplizituak soilik `'_` onartzen du, `'static` eta izendatutako bizitzaldiak errefusatu egingo dira; mailegu aldagarriko sarrera-argumentuak ez dira onartzen.
- `cfg` eta `cfg_attr` ezin dute API elementuak, egiturako campuak eta zenbakitzaileko aldagaiek kontrolatu; sortzaileak ezin du komando-lerrian helburuaren ezaugarriak ebaluatu, iturri-kodearen kokapenarekin errorea emango du.
