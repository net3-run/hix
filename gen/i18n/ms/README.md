[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Cina Sederhana](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Alat imbasan tanpa makro dan penjanaan kod untuk tumpukan teknologi API hio.

Alat ini membaca kod sumber Rust dalam direktori yang ditetapkan, menghurai semua jenis format baris yang boleh dicapai oleh fungsi asinkron yang didedahkan, dan menghasilkan pengagih Rust yang stabil serta modul pengekodan dan penyahkodan pelayar yang selaras dengan tahap bait icode Rust.

## Pemasangan

```sh
cargo install --path gen
```

## Penggunaan

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parameter:

- `<api_dir>`: Direktori yang mengandungi `mod.rs` atau `lib.rs`; setiap submodul yang didedahkan di bawahnya sepadan dengan satu kumpulan laluan.
- `--rs`: Direktori output untuk `func.rs`, `mod.rs` dan pengagih laluan.
- `--js`: Direktori output untuk modul pengekodan dan penyahkodan, pemalar, serta pengisytiharan `.d.ts`.
- `--runtime`: Laluan import untuk masa jalan bahagian hadapan, lalai `./_.js`.
- `--icode-pkg`: Nama pakej atau laluan kod sumber untuk masa jalan icode bahagian hadapan, lalai `@i18n.site/icode`.
- `--bigint-type`: Alias jenis yang perlu dipetakan kepada pengekodan dan penyahkodan BigInt `u64n` atau `i64n`; boleh dimasukkan berulang kali atau dipisahkan dengan koma.

## Konvensyen Imbasan

Laluan ialah submodul yang didedahkan di bawah `api_dir`; setiap `async fn` yang didedahkan dalam modul tersebut ialah satu antara muka, dan urutan parameter menentukan urutan format baris. Modul yang didedahkan yang bersarang di bawah laluan masih termasuk dalam kumpulan laluan tersebut.

Parameter rangka kerja tidak akan dimasukkan ke dalam tandatangan bahagian hadapan:

- `&Ctx`.
- `SetCookie` dan `SetHeader`; kemunculan mana-mana satu daripadanya menandakan antara muka tersebut untuk menulis pengepala respons.
- `Ext<T>`; selepas diekstrak daripada konteks permintaan, ia dihantar sebagai `Ext(Rc<T>)`.
- `StreamTx<T>`; menandakan antara muka sebagai panggilan penstriman bahagian pelayan, dengan jenis entri `T`.

Parameter lain semuanya ialah parameter masuk perniagaan. Fungsi mengembalikan `hio_api_core::Result<T>` atau `hio_api_core::Result<T, E>`; fungsi penstriman mengembalikan `hio_api_core::Result<()>` atau `hio_api_core::Result<(), E>`. Parameter masuk `Result<T, E>` pada tahap baris atau elemen penstriman mesti menyatakan kedua-dua parameter jenis dan dipaparkan sebagai `core::result::Result`.

Laluan hasil penjanaan mestilah dalam ASCII. Selepas laluan dilipat mengikut huruf besar/kecil ASCII, ia disemak untuk pertindihan dengan fail terbina dalam dan antara satu sama lain; laluan bukan ASCII atau konflik akan menyebabkan proses dihentikan sebelum sebarang fail ditulis.

## Penomboran Fungsi yang Stabil

Sebelum penjanaan, enum `Func` daripada kali sebelumnya akan dibaca. Variasi yang sedia ada mengekalkan nombornya; variasi yang telah dipadamkan dikekalkan dengan komen `// Variant = Id,`, manakala variasi baharu disambung dari nombor maksimum dalam sejarah. Nombor tidak akan diperuntukkan semula kepada fungsi lain, dan klien lama masih serasi semasa penaiktarafan kelabu. Nombor hanya diperoleh daripada `func.rs` dalam direktori output: jika fail tersebut hilang manakala fail penjanaan lain masih ada, tidak boleh dibaca atau tidak boleh dihurai, penjanaan akan gagal serta-merta dan bukannya menombor semula; hanya dengan memadamkan keseluruhan direktori output nombor akan dijana semula secara eksplisit.

## Pembungkusan Parameter Masuk

Semua parameter masuk perniagaan dinyahkod di satu tempat:

- Tiada parameter masuk perniagaan: muatan permintaan adalah kosong.
- Satu-satunya parameter masuk perniagaan ialah struktur: struktur tersebut dinyahkod secara terus.
- Satu-satunya parameter masuk perniagaan ialah skalar, bekas, tupel atau enum, atau terdapat beberapa parameter masuk: struktur tersembunyi `#[derive(icode::Decode)] struct __<Route><Fn>Args` dijana.
- `&str` mengekalkan pinjaman, jadi struktur pembungkus turut mempunyai jangka hayat; `&[u8]` disimpan sebagai `Vec<u8>` dan dipinjam semula semasa panggilan.
- `Option<T>` yang berterusan di hujung secara automatik dilampirkan dengan `#[icode(default)]`, membolehkan klien lama mengabaikannya.

Setiap laluan juga menjana `Service` yang melaksanakan `RpcHandler` serta pembina `service()` untuk digunakan oleh `Router::put`.

## Kebolehcapaian Jenis

Pengimbas menjejaki `mod`, `use` dan `pub use` melalui parameter masuk, nilai pulangan, entri penstriman dan ralat perniagaan, meliputi kebergantungan laluan dalam ruang kerja yang berkenaan, dan hanya menjana jenis yang benar-benar boleh dicapai.

- Struktur dan enum generik distatikan mengikut argumen konkrit.
- Alias `type` dikembangkan secara automatik; alias yang ditentukan oleh `--bigint-type` tidak menjana fail dan menggunakan pengekodan serta penyahkodan BigInt secara terus.
- `#[icode(skip)]`, `#[icode(default)]` dan literal `#[icode(default = ...)]` pada medan diselaraskan ke dalam skema; `#[icode(default)]` yang terdedah hanya diterbitkan berdasarkan `Default::default()` yang boleh dihasilkan semula secara statik.
- `#[icode(...)]` pada peringkat bekas dan medan dihurai dengan ketat; atribut yang tidak diketahui atau `default = ...` akan menyebabkan ralat.
- Penulisan `Default` secara manual, enum yang tiada atau mempunyai beberapa `#[default]`, medan `Result`, nilai lalai yang bukan literal, medan selepas medan lalai yang tidak ditanda lalai, atau jenis boleh capai yang tidak mempunyai terbitan `Encode` atau `Decode` akan menyebabkan penjanaan gagal, dengan fail sumber dan nombor baris dinyatakan.

## Hasil Bahagian Hadapan

Hasil bahagian hadapan diselaraskan dengan `icode.js`:

- Ekspresi kompaun yang berulang diekstrak ke dalam `_e.js` dan `_d.js`, ditandakan dengan `/*#__PURE__*/`; jenis dengan format baris yang sama dalam ruang nama yang sama akan mengeksport semula pengekod dan penyahkod pertama secara terus.
- Setiap jenis bernama menjana `<Name>E.js` dan `<Name>D.js`.
- Indeks medan struktur dieksport sebagai `export const Name = { field: 0 }`; nombor variasi enum juga dieksport dengan cara yang sama.
- Setiap laluan menjana `<route>.js`, mengimport `req` dan `stream` daripada `--runtime`, serta mengikat nombor fungsi, pengekod parameter masuk, penyahkod hasil dan penyahkod ralat.
- Pernyataan `ty.d.ts` mentakrifkan tupel bernama struktur, pemalar indeks baca-sahaja, kesatuan enum dan variasi dengan muatan.
- Komen `///` dipindahkan ke JS dan `.d.ts`, dan ditukar kepada JSDoc.

## Batasan

- `HashMap` dan `HashSet` tidak mempunyai pengekodan/penyahkodan icode, sila tukar kepada `BTreeMap` dan `BTreeSet`.
- Jenis rekursif akan ditolak kerana pengekodan/penyahkodan JS yang dijana tidak dapat mewakili gelung.
- Parameter masuk `&[u8]` dinyahkod sebagai `Vec<u8>` dalam struktur pembungkusan, kemudian dipinjam semula semasa panggilan, kerana icode tidak mempunyai penyahkod untuk pinjam hirisan bait.
- `Cow` hanya menyokong `str`; hayat eksplisit hanya membenarkan `'_`, manakala `'static` dan hayat bernama akan ditolak; parameter masuk pinjam boleh ubah tidak disokong.
- `cfg` dan `cfg_attr` tidak boleh mengawal selia item API, medan struktur, dan varian enum; penjana tidak dapat menilai feature sasaran pada baris perintah, dan akan melaporkan ralat berserta lokasi kod sumber.
