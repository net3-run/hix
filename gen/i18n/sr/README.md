[![licenca](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engleski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Pojednostavljeni kineski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Alat za skeniranje bez makronaredbi i generisanje koda za hio API stek.

Čita Rust izvorni kod iz konvencionalnog direktorijuma, rešava sve tipove žičanog formata dostupne iz javnih asinhronih funkcija i generiše stabilan Rust dispečer zajedno sa modulima za enkodovanje/dekodiranje u pregledaču koji su bajt-kompatibilni sa Rust icode-om.

## Instalacija

```sh
cargo install --path gen
```

## Korišćenje

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametri:

- `<api_dir>`: Direktorijum koji sadrži `mod.rs` ili `lib.rs`; svaki javni podmodul u njemu mapira se na grupu ruta.
- `--rs`: Izlazni direktorijum za datoteke `func.rs`, `mod.rs` i dispečerske datoteke po ruti.
- `--js`: Izlazni direktorijum za module za enkodovanje/dekodiranje, konstante i `.d.ts` deklaracije.
- `--runtime`: Putanja za uvoz frontend runtime-a, podrazumevano `./_.js`.
- `--icode-pkg`: Naziv paketa ili putanja do izvora frontend icode runtime-a, podrazumevano `@i18n.site/icode`.
- `--bigint-type`: Aliasi tipova za mapiranje na `u64n` ili `i64n` za BigInt enkodovanje/dekodiranje; može se navesti više puta ili razdvojeno zarezom.

## Konvencije skeniranja

Rute su javni podmoduli unutar `api_dir`; svaka javna `async fn` unutar modula predstavlja interfejs, a redosled parametara određuje redosled u žičanom formatu. Ugnježdeni javni moduli ispod rute ostaju u toj grupi ruta.

Parametri frameworka se izuzimaju iz frontend signatura:

- `&Ctx`.
- `SetCookie` i `SetHeader` — ako se pojavi bilo koji od njih, interfejs se označava kao pisanje zaglavlja odgovora.
- `Ext<T>` — izdvaja se iz konteksta zahteva i prosleđuje kao `Ext(Rc<T>)`.
- `StreamTx<T>` — označava interfejs kao strimovani poziv na strani servera; ulazni tip je `T`.

Svi ostali parametri su poslovni ulazni parametri. Funkcija vraća `hio_api_core::Result<T>` ili `hio_api_core::Result<T, E>`; strimovane funkcije vraćaju `hio_api_core::Result<()>` ili `hio_api_core::Result<(), E>`. Ulazni parametri `Result<T, E>` na nivou žice ili elementi strima moraju eksplicitno navesti oba tipa i prikazuju se kao `core::result::Result`.

Патеке генерисаних артефаката морају бити у ASCII кодирању. Након ASCII схватања великих и малих слова, патеке се проверавају на дупликате у односу на уграђене датотеке и једна на другу; не-ASCII патеке или сукоби прекидају поступак пре него што се било које датотеке запишу.

## Стабилно нумерисање функција

Пре генерисања, чита се претходни `Func` enum. Постојеће варијанте задржавају своје бројеве; обрисане варијанте оставају се као коментари `// Variant = Id,`; нове варијанте настављају након највишег историјског броја. Бројеви се никада не предељују другим функцијама, тако да стари клијенти остају компатибилни током канарских надоградњи. Бројеви се узимају искључиво из `func.rs` у излазном директоријуму: ако та датотека недостаје док су друге генерисане датотеке и даље присутне, нечитљиве или немогуће парсирати, генерисање одмах пропада уместо да се поново броје; брисање целог излазног директоријума јесте експлицитан начин за поновно нумерисање.

## Омотавање улазних параметара

Пословни улазни параметри се декодирају униформно на једном месту:

- Нема пословних улазних параметара: оптерећење захтева је празно.
- Једини пословни улаз је структура: структура се декодира директно.
- Ако је једини пословни улаз скалар, контејнер, кортеж или enum, или ако постоји више улаза, генерише се скривена `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- Позајмице `&str` се чувају, па омотавајућа структура носи животни век; `&[u8]` се чува као `Vec<u8>` и поново позајмљује у тренутку позива.
- Завршна узастопна поља типа `Option<T>` аутоматски добијају `#[icode(default)]`, па стари клијенти могу да их изоставе.

Свака рута такође генерише `Service` који реализује `RpcHandler` и конструктор `service()` за употребу са `Router::put`.

## Достизност типова

Скенер прати `mod`, `use` и `pub use` дуж улазних параметара, повратних вредности, ставки стрима и пословних грешака, обухватајући зависности путања унутар радног простора, и генерише само заиста доступне типове.

- Генеричке структуре и enum-ови се мономорфизују на основу својих конкретних типских аргумената.
- Алијаси `type` се аутоматски проширују; алијаси наведени преко `--bigint-type` не генеришу датотеке и директно користе BigInt кодек.
- Атрибути на нивоу поља `#[icode(skip)]`, `#[icode(default)]` и литерални `#[icode(default = ...)]` синхронизују се у схему; голи `#[icode(default)]` изводи се само из `Default::default()` који се може статички репродуковати.
- И `#[icode(...)]` на нивоу контејнера и на нивоу поља строго се парсирају; непознати атрибути и `default = ...` увек изазивају грешке.
- Генерација не успева и извештава о изворној датотеци и броју линије када је `Default` имплементација ручно написана, када енам не садржи `#[default]` или их има више, када постоји `Result` поље, када подразумевана вредност није литерал, када поље без експлицитног подразумеваног долази после поља са подразумеваним, или када достижан тип нема `Encode`/`Decode` дериве.

## Фронтенд артефакти

Фронтенд артефакти огледају `icode.js`:

- Понављајући се сложени израза се издвајају у `_e.js` и `_d.js`, означени са `/*#__PURE__*/`; типови са идентичним форматима жице у истој области назива директно ре-експортирају први кодек.
- Сваки именовани тип генерише `<Name>E.js` и `<Name>D.js`.
- Индекси поља структуре се експортирају као `export const Name = { field: 0 }`; бројеви варијанти енама се експортирају на исти начин.
- Свака рута генерише `<route>.js`, увозећи `req` и `stream` из `--runtime`, и везујући број функције, кодер улаза, декодер резултата и декодер грешке.
- `ty.d.ts` декларише именоване карте структуре, константе индекса само за читање, уније енама и варијанте са оптерећењем.
- `///` коментари документације се преносе у JS и `.d.ts`, претворени у JSDoc.

## Ограничења

- `HashMap` и `HashSet` немају icode кодек; уместо њих користите `BTreeMap` и `BTreeSet`.
- Рекурзивни типови се одбацују јер генерисани JS кодек не може да изрази циклусе.
- Улази `&[u8]` се декодирају као `Vec<u8>` у обављачкој структури и поново позајмљују у тренутку позива, јер icode нема декодер позајмљених бајтних сегмената.
- `Cow` подржава само `str`; експлицитни животни трају дозвољавају само `'_`, док се `'static` и именовани животни трају одбацују; улази са променљивим позајмљивањем нису подржани.
- `cfg` и `cfg_attr` не могу се користити за контролисање ставки API-ја, поља структура или варијанти енама; генератор не може да процени циљну функцију на линији наредби и пријавиће грешку са локацијом изворног кода.
