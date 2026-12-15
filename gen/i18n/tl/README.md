[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Isang zero-macro na tool para sa pag-scan at pagbuo ng code para sa hio API stack.

Nagbabasa ito ng Rust source code mula sa isang karaniwang direktoryo, tinutukoy ang lahat ng wire-format type na maaaring maabot mula sa mga pampublikong async function, at naglalabas ng isang matatag na Rust dispatcher kasama ang mga browser encode/decode module na byte-compatible sa Rust icode.

## Pag-install

```sh
cargo install --path gen
```

## Paggamit

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Mga parameter:

- `<api_dir>`: Ang direktoryo na naglalaman ng `mod.rs` o `lib.rs`; ang bawat pampublikong sub-module sa ilalim nito ay tumutugma sa isang route group.
- `--rs`: Direktoryo para sa output ng `func.rs`, `mod.rs`, at mga file ng dispatcher para sa bawat route.
- `--js`: Direktoryo para sa output ng mga encode/decode module, mga constant, at mga `.d.ts` declaration.
- `--runtime`: Import path para sa frontend runtime, default `./_.js`.
- `--icode-pkg`: Pangalan ng package o source path para sa frontend icode runtime, default `@i18n.site/icode`.
- `--bigint-type`: Mga type alias na itatalaga sa `u64n` o `i64n` para sa BigInt encode/decode; maaaring ilagay nang paulit-ulit o paghiwalayin ng kuwit.

## Mga Kumbensyon sa Pag-scan

Ang mga route ay mga pampublikong sub-module sa ilalim ng `api_dir`; ang bawat pampublikong `async fn` sa loob ng isang module ay isang interface, at ang pagkakasunod-sunod ng mga parameter ang tumutukoy sa pagkakasunod-sunod ng wire-format. Ang mga nested na pampublikong module sa ilalim ng isang route ay nananatili sa route group na iyon.

Ang mga framework parameter ay hindi isinasama sa mga frontend signature:

- `&Ctx`.
- `SetCookie` at `SetHeader`—kung lumitaw ang alinman sa mga ito, ang interface ay minamarkahan bilang nagsusulat ng response headers.
- `Ext<T>`—kinukuha mula sa request context at ipinapasa bilang `Ext(Rc<T>)`.
- `StreamTx<T>`—minamarkahan ang interface bilang isang server-side streaming call; ang entry type ay `T`.

Ang lahat ng iba pang parameter ay mga business input parameter. Ang function ay nagbabalik ng `hio_api_core::Result<T>` o `hio_api_core::Result<T, E>`; ang mga streaming function ay nagbabalik ng `hio_api_core::Result<()>` o `hio_api_core::Result<(), E>`. Ang mga wire-level na `Result<T, E>` input parameter o stream element ay dapat na hayagang magtukoy sa parehong type parameter at ipinapakita bilang `core::result::Result`.

Ang mga path ng mga nabuong artifact ay dapat ASCII. Pagkatapos ng ASCII case folding, sinusuri ang mga path para sa mga duplicate laban sa mga built-in na file at sa isa't isa; ang mga non-ASCII na path o conflict ay ititigil bago pa man maisulat ang anumang file.

## Matatag na pagnumera ng function

Bago ang pagbuo, binabasa ang nakaraang `Func` enum. Pinapanatili ng mga umiiral na variant ang kanilang mga numero; ang mga binura na variant ay pinapanatili bilang mga komentong `// Variant = Id,`; ang mga bagong variant ay nagpapatuloy pagkatapos ng pinakamataas na historikal na numero. Hindi muling itatalaga ang mga numero sa ibang function, kaya mananatiling compatible ang mga lumang client sa panahon ng mga canary upgrade. Ang mga numero ay kinukuha lamang mula sa `func.rs` sa output directory: kung wala ito habang mayroon pang ibang nabuong file, hindi mabasa, o hindi ma-parse, agad na mabibigo ang pagbuo sa halip na mag-renumber; ang pagbura sa buong output directory ang tahasang paraan para mag-renumber.

## Pag-wrap sa mga input parameter

Ang mga business input parameter ay pare-parehong dine-decode sa iisang punto:

- Walang business input parameter: walang laman ang request payload.
- Ang nag-iisang business input ay isang struct: direktang dine-decode ang struct.
- Ang nag-iisang business input ay isang scalar, container, tuple, o enum, o mayroong maraming input: isang nakatagong `#[derive(icode::Decode)] struct __<Route><Fn>Args` ang bubuuin.
- Pinapanatili ang mga `&str` borrow, kaya may lifetime ang wrapper struct; ang `&[u8]` ay iniimbak bilang `Vec<u8>` at muling nire-borrow sa oras ng pagtawag.
- Ang mga magkakasunod na `Option<T>` field sa dulo ay awtomatikong nakakakuha ng `#[icode(default)]`, kaya maaaring hindi na isama ng mga mas lumang client ang mga ito.

Ang bawat route ay bumubuo rin ng isang `Service` na nagpapatupad ng `RpcHandler` at isang `service()` constructor para magamit sa `Router::put`.

## Pag-abot ng type

Sinusubaybayan ng scanner ang `mod`, `use`, at `pub use` kasama ang mga input parameter, return value, streaming entry, at business error, saklaw ang mga path dependency sa loob ng workspace, at bumubuo lamang ng mga tunay na maabot na type.

- Ang mga generic na struct at enum ay minomonomorphize batay sa kanilang mga konkretong type argument.
- Ang mga `type` alias ay awtomatikong pinalalawak; ang mga alias na tinukoy sa pamamagitan ng `--bigint-type` ay hindi bumubuo ng mga file at direktang gumagamit ng BigInt codec.
- Ang mga `#[icode(skip)]`, `#[icode(default)]`, at literal na `#[icode(default = ...)]` sa antas ng field ay isinasabay sa schema; ang isang simpleng `#[icode(default)]` ay kinukuha lamang mula sa isang `Default::default()` na maaaring i-reproduce nang statically.
- Ang parehong `#[icode(...)]` sa antas ng container at field ay mahigpit na sinusuri; ang mga hindi kilalang attribute at `default = ...` ay palaging nagdudulot ng error.
- Nabibigo ang pagbuo kasama ang source file at line number kapag manu-manong isinulat ang isang `Default` impl, kulang ng `#[default]` ang isang enum o mayroon itong marami, mayroong `Result` field, hindi literal ang default value, sumusunod ang isang field na walang malinaw na default sa isang default field, o kulang ng `Encode`/`Decode` derives ang isang maabot na type.

## Mga frontend artifact

Ang mga frontend artifact ay sumasalamin sa `icode.js`:

- Ang mga paulit-ulit na compound expression ay inilalabas sa `_e.js` at `_d.js`, at minamarkahan ng `/*#__PURE__*/`; ang mga type na may magkaparehong wire format sa loob ng parehong namespace ay direktang nagre-re-export ng unang codec.
- Ang bawat may-pangalang type ay bumubuo ng `<Name>E.js` at `<Name>D.js`.
- Ang mga index ng field ng struct ay ini-export bilang `export const Name = { field: 0 }`; ang mga numero ng variant ng enum ay ini-export din sa katulad na paraan.
- Ang bawat route ay bumubuo ng `<route>.js`, na nag-i-import ng `req` at `stream` mula sa `--runtime`, at nagba-bind ng numero ng function, input encoder, result decoder, at error decoder.
- Idinedeklara ng `ty.d.ts` ang mga may-pangalang tuple ng struct, mga read-only index constant, mga enum union, at mga variant na may dalang payload.
- Ang mga `///` doc comment ay naililipat sa JS at `.d.ts`, at kinokonberte sa JSDoc.

## Mga limitasyon

- Walang icode codec ang `HashMap` at `HashSet`; gamitin ang `BTreeMap` at `BTreeSet` sa halip.
- Hindi tinatanggap ang mga recursive type dahil hindi kayang ipahayag ng nabuong JS codec ang mga cycle.
- Ang mga `&[u8]` input ay dina-decode bilang `Vec<u8>` sa wrapper struct at muling nire-borrow sa oras ng tawag, dahil walang decoder ang icode para sa mga borrowed byte slice.
- Sinusuportahan lamang ng `Cow` ang `str`; para sa mga malinaw na lifetime, `'_` lamang ang pinapayagan, habang tinatanggihan ang `'static` at mga may-pangalang lifetime; hindi sinusuportahan ang mga mutable borrow input.
- Hindi maaaring gamitin ang `cfg` at `cfg_attr` para i-gate ang mga API item, field ng struct, o variant ng enum; hindi kayang suriin ng generator ang target feature sa command line at mag-uulat ito ng error kasama ang lokasyon ng source code.
