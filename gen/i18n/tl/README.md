[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Ingles](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Simpleng Tsino](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Isang zero-macro scanning at code-generation tool para sa hio API tech stack.

Binabasa nito ang Rust source code sa napagkasunduang direktoryo, sinusuri ang lahat ng line-format type na maabot mula sa mga pampublikong async function, at naglalabas ng matatag na Rust dispatcher pati na rin ng browser encode/decode module na byte-level na tumutugma sa Rust icode.

## Pag-install

```sh
cargo install --path gen
```

## Paggamit

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Mga parameter:

- `<api_dir>`: direktoryong naglalaman ng `mod.rs` o `lib.rs`; ang bawat pampublikong sub-module sa ilalim nito ay tumutugma sa isang routing group.
- `--rs`: ang `func.rs`, `mod.rs`, at mga direktoryo ng bawat route dispatcher na ilalabas.
- `--js`: ang encode/decode module, mga constant, at direktoryo ng `.d.ts` declaration na ilalabas.
- `--runtime`: import path para sa frontend runtime; default ay `./_.js`.
- `--icode-pkg`: pangalan ng package o source path para sa frontend icode runtime; default ay `@i18n.site/icode`.
- `--bigint-type`: mga type alias na kailangang i-map sa `u64n` o `i64n` BigInt encode/decode; maaaring paulit-ulit o paghiwalayin gamit ang comma.

## Mga konbensyon sa pag-scan

Ang mga route ay mga pampublikong sub-module sa ilalim ng `api_dir`; ang bawat pampublikong `async fn` sa loob ng isang module ay isang interface, at ang pagkakasunod ng mga parameter ay siya ring pagkakasunod ng line format. Ang mga nested na pampublikong module sa ilalim ng isang route ay napapabilang pa rin sa parehong routing group.

Ang mga framework parameter ay hindi pumapasok sa frontend signature:

- `&Ctx`.
- `SetCookie` at `SetHeader`; kapag lumitaw ang alinman, minamarkahan ang interface bilang nagsusulat ng response header.
- `Ext<T>`, na kinukuha mula sa request context at ipinapasa bilang `Ext(Rc<T>)`.
- `StreamTx<T>`, na minamarkahan ang interface bilang server-side streaming call na may `T` bilang type ng bawat entry.

Ang lahat ng ibang parameter ay business input parameter. Ang function ay nagbabalik ng `hio_api_core::Result<T>` o `hio_api_core::Result<T, E>`; ang streaming function ay nagbabalik ng `hio_api_core::Result<()>` o `hio_api_core::Result<(), E>`. Ang mga line-level na `Result<T, E>` input parameter o stream element ay dapat malinaw na may dalawang type parameter at nire-render bilang `core::result::Result`.

Ang path ng mga generated output ay dapat nasa ASCII. Pagkatapos i-fold ang case ng path gamit ang ASCII, sinusuri ito para sa mga duplicate sa mga built-in na file at sa isa't isa; ang non-ASCII path o anumang conflict ay magpapatigil bago isulat ang anumang file.

## Matatag na pagpupunta ng function

Bago mag-generate, binabasa nito ang nakaraang `Func` enum. Pinapanatili ang numero ng mga umiiral na variant; ang mga tinanggal na variant ay pinapanatili sa pamamagitan ng comment na `// Variant = Id,`, habang ang mga bagong variant ay nagsisimula pagkatapos ng pinakamataas na numero sa kasaysayan. Hindi ililipat ang numero sa ibang function, kaya mananatiling compatible ang mga lumang client sa panahon ng gray-scale upgrade. Ang numero ay kinukuha lamang mula sa `func.rs` sa output directory: kung wala ito habang mayroon pa ring ibang generated file na nababasa o naa-parse, direktang mabibigo ang generation sa halip na muling i-number; ang pagtanggal sa buong output directory ang tanging paraan para hayagang muling i-number.

## Pag-wrap ng input parameter

Ang mga business input parameter ay dinedecode sa iisang lugar:

- Kung walang business input parameter: walang laman ang request payload.
- Kung ang tanging business input parameter ay isang struct: direkta itong dinedecode.
- Kung ang tanging business input parameter ay isang scalar, container, tuple, o enum, o kung mayroong maraming input parameter: bubuo ng isang nakatagong `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- Pinapanatili ang borrowing para sa `&str`, kaya may lifetime ang wrapping struct; ang `&[u8]` ay iniimbak bilang `Vec<u8>` at kinukuha lamang sa oras ng tawag.
- Ang magkakasunod na `Option<T>` sa dulo ay awtomatikong dinadagdagan ng `#[icode(default)]`; maaaring laktawan ng mga lumang client.

Bawat route ay nagpapatupad din ng `Service` na nagpapatupad ng `RpcHandler` at ng `service()` constructor na magagamit sa `Router::put`.

## Pag-abot ng mga type

Sinusubaybayan ng scanner ang `mod`, `use`, at `pub use` sa pamamagitan ng mga input parameter, return value, stream entry, at business error, na sakop ang mga path dependency sa workspace, at bumubuo lamang ng mga type na tunay na abot-kaya.

- Ang mga generic na struct at enum ay isinasailalim sa monomorphization batay sa mga concrete na argument.
- Ang mga `type` alias ay awtomatikong pinalalawak; ang mga alias na tinukoy ng `--bigint-type` ay hindi nagpapatupad ng file, sa halip ay direktang gumagamit ng BigInt para sa encoding at decoding.
- Ang `#[icode(skip)]`, `#[icode(default)]`, at literal na `#[icode(default = ...)]` sa mga field ay sinasabay sa schema; ang walang kasamang value na `#[icode(default)]` ay hinahango lamang batay sa `Default::default()` na maaaring i-reproduce nang static.
- Ang `#[icode(...)]` sa antas ng container at field ay mahigpit na sinusuri; ang mga hindi kilalang attribute at `default = ...` ay palaging nagdudulot ng error.
- Kapag may manu-manong isinulat na `Default`, ang enum ay kulang o may maraming `#[default]`, may `Result` field, ang default value ay hindi literal, may mga field pagkatapos ng default field na hindi minarkahan ng default, o ang mga abot-kayang type ay kulang ng `Encode` at `Decode` derivation, mabibigo ang pagbuo at ipapakita ang source file at line number.

## Mga output para sa frontend

Ang mga output para sa frontend ay nakabatay sa `icode.js`:

- Ang mga paulit-ulit na compound expression ay inililipat sa `_e.js` at `_d.js`, at minamarkahan ng `/*#__PURE__*/`; ang mga type na may parehong wire format sa parehong namespace ay direktang nagre-re-export ng unang encoder at decoder.
- Bawat may pangalang type ay nagpapatupad ng `<Name>E.js` at `<Name>D.js>`.
- Ang mga field index ng struct ay inilalabas bilang `export const Name = { field: 0 }`; ang mga variant number ng enum ay inilalabas din.
- Bawat route ay nagpapatupad ng `<route>.js`, na nag-i-import ng `req` at `stream` mula sa `--runtime`, at nagbubuklod ng function number, input encoder, result decoder, at error decoder.
- Idinedeklara ng `ty.d.ts` ang mga named tuple ng struct, mga read-only index constant, enum union, at mga variant na may payload.
- Ang mga `///` comment ay naipapasa sa JS at `.d.ts`, at kinokonberte sa JSDoc.

## Mga limitasyon

- Ang `HashMap` at `HashSet` ay walang icode encoding at decoding; gamitin na ang `BTreeMap` at `BTreeSet`.
- Hindi tatanggapin ang mga recursive type dahil hindi kayang ipahayag ng nabuong JS encoding at decoding ang mga loop.
- Ang `&[u8]` na input parameter ay ide-decode bilang `Vec<u8>` sa loob ng wrapper struct, at hihiramin na lang ito sa oras ng tawag dahil walang decoder sa icode para sa paghiram ng byte slice.
- Sinusuportahan lamang ng `Cow` ang `str`; para sa mga hayagang lifetime, `'_` lamang ang pinapayagan, at hindi tatanggapin ang `'static` at mga pinangalang lifetime; hindi rin sinusuportahan ang mga mutable borrow na input parameter.
- Hindi magagamit ang `cfg` at `cfg_attr` upang i-gate ang mga API item, field ng struct, o variant ng enum; hindi kayang i-evaluate ng generator ang target feature mula sa command line, kaya mag-uulat ito ng error na kasama ang lokasyon ng source code.
