[![lesen](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Bahasa Inggeris](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Bahasa Cina Ringkas](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Alat pengimbasan tanpa makro dan penjanaan kod untuk timbunan API hio.

Ia membaca kod sumber Rust daripada direktori konvensional, menyelesaikan semua jenis format wayar yang boleh dicapai daripada fungsi async awam, dan mengeluarkan penyalur Rust yang stabil berserta modul pengekodan/nyahkod pelayar yang serasi dari segi bait dengan icode Rust.

## Pemasangan

```sh
cargo install --path gen
```

## Penggunaan

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parameter:

- `<api_dir>`: Direktori yang mengandungi `mod.rs` atau `lib.rs`; setiap sub-modul awam di bawahnya dipetakan kepada satu kumpulan laluan.
- `--rs`: Direktori output untuk `func.rs`, `mod.rs`, dan fail penyalur bagi setiap laluan.
- `--js`: Direktori output untuk modul pengekodan/nyahkod, pemalar, dan pengisytiharan `.d.ts`.
- `--runtime`: Laluan import untuk masa jalan bahagian hadapan, lalai `./_.js`.
- `--icode-pkg`: Nama pakej atau laluan sumber untuk masa jalan icode bahagian hadapan, lalai `@i18n.site/icode`.
- `--bigint-type`: Alias jenis untuk dipetakan kepada pengekodan/nyahkod BigInt `u64n` atau `i64n`; boleh dihantar berulang kali atau dipisahkan dengan koma.

## Konvensyen Pengimbasan

Laluan ialah sub-modul awam di bawah `api_dir`; setiap `async fn` awam dalam sesuatu modul ialah antara muka, dan urutan parameter menentukan urutan format wayar. Modul awam bersarang di bawah sesuatu laluan kekal dalam kumpulan laluan tersebut.

Parameter rangka kerja dikecualikan daripada tandatangan bahagian hadapan:

- `&Ctx`.
- `SetCookie` dan `SetHeader`—jika salah satu daripadanya muncul, antara muka tersebut ditandakan sebagai menulis pengepala respons.
- `Ext<T>`—diekstrak daripada konteks permintaan dan dihantar sebagai `Ext(Rc<T>)`.
- `StreamTx<T>`—menandakan antara muka tersebut sebagai panggilan penstriman sisi pelayan; jenis entri ialah `T`.

Semua parameter lain ialah parameter input perniagaan. Fungsi mengembalikan `hio_api_core::Result<T>` atau `hio_api_core::Result<T, E>`; fungsi penstriman mengembalikan `hio_api_core::Result<()>` atau `hio_api_core::Result<(), E>`. Parameter input atau elemen penstriman `Result<T, E>` pada peringkat wayar mesti menyatakan kedua-dua parameter jenis secara eksplisit dan dipaparkan sebagai `core::result::Result`.

Laluan artifak yang dijana mestilah dalam ASCII. Selepas pelipatan kes ASCII, laluan disemak untuk penduaan berbanding fail terbina dalam dan antara satu sama lain; laluan bukan ASCII atau konflik akan membatalkan proses sebelum sebarang fail ditulis.

## Penomboran fungsi yang stabil

Sebelum penjanaan, enum `Func` sebelumnya dibaca. Varian sedia ada mengekalkan nombornya; varian yang dipadam dikekalkan sebagai komen `// Variant = Id,`; varian baharu diteruskan selepas nombor sejarah tertinggi. Nombor tidak pernah diberikan semula kepada fungsi lain, jadi klien lama kekal serasi semasa naik taraf canary. Nombor hanya diperoleh daripada `func.rs` dalam direktori output: jika fail ini tiada sedangkan fail janaan lain masih ada, tidak boleh dibaca, atau tidak boleh dihurai, penjanaan akan gagal serta-merta dan bukannya menombor semula; memadam keseluruhan direktori output ialah cara yang jelas untuk menombor semula.

## Pembungkusan parameter input

Parameter input perniagaan dinyahkod secara seragam pada satu titik tunggal:

- Tiada parameter input perniagaan: muatan permintaan adalah kosong.
- Satu-satunya input perniagaan ialah struct: struct tersebut dinyahkod secara langsung.
- Satu-satunya input perniagaan ialah skalar, bekas, tupel, atau enum, atau terdapat berbilang input: struct tersembunyi `#[derive(icode::Decode)] struct __<Route><Fn>Args` dijana.
- Pinjaman `&str` dikekalkan, jadi struct pembungkus membawa jangka hayat; `&[u8]` disimpan sebagai `Vec<u8>` dan dipinjam semula semasa panggilan.
- Medan `Option<T>` berturutan di hujung secara automatik mendapat `#[icode(default)]`, supaya klien lama boleh mengabaikannya.

Setiap laluan juga menjana `Service` yang melaksanakan `RpcHandler` dan pembina `service()` untuk digunakan dengan `Router::put`.

## Kebolehcapaian jenis

Pengimbas menjejaki `mod`, `use`, dan `pub use` di sepanjang parameter input, nilai pulangan, entri penstriman, dan ralat perniagaan, meliputi kebergantungan laluan dalam ruang kerja, dan menjana hanya jenis yang benar-benar boleh dicapai.

- Struct dan enum generik dimonomorfikkan berdasarkan argumen jenis konkritnya.
- Alias `type` dikembangkan secara automatik; alias yang ditentukan melalui `--bigint-type` tidak menjana fail dan menggunakan pengekod BigInt secara langsung.
- `#[icode(skip)]`, `#[icode(default)]`, dan literal `#[icode(default = ...)]` pada peringkat medan disegerakkan ke dalam skema; `#[icode(default)]` biasa hanya diterbitkan daripada `Default::default()` yang boleh dihasilkan semula secara statik.
- Kedua-dua `#[icode(...)]` pada peringkat bekas dan peringkat medan dihurai dengan ketat; atribut yang tidak diketahui dan `default = ...` sentiasa menghasilkan ralat.
- Penjanaan gagal dengan maklumat fail sumber dan nombor baris apabila implementasi `Default` ditulis secara manual, enum kekurangan `#[default]` atau mempunyai berbilang, medan `Result` wujud, nilai lalai bukan literal, medan tanpa lalai eksplisit menyusuli medan lalai, atau jenis yang boleh dicapai tiada terbitan `Encode`/`Decode`.

## Artifak bahagian hadapan

Artifak bahagian hadapan mencerminkan `icode.js`:

- Ungkapan majmuk yang berulang diekstrak ke dalam `_e.js` dan `_d.js`, ditandakan dengan `/*#__PURE__*/`; jenis dengan format wayar yang serupa dalam ruang nama yang sama mengeksport semula pengekod pertama secara langsung.
- Setiap jenis bernama menjana `<Name>E.js` dan `<Name>D.js`.
- Indeks medan struktur dieksport sebagai `export const Name = { field: 0 }`; nombor varian enum dieksport dengan cara yang sama.
- Setiap laluan menjana `<route>.js`, mengimport `req` dan `stream` daripada `--runtime`, serta mengikat nombor fungsi, pengekod input, penyahkod hasil, dan penyahkod ralat.
- `ty.d.ts` mengisytiharkan tupel bernama struktur, pemalar indeks baca-sahaja, kesatuan enum, dan varian pembawa muatan.
- Komen dokumentasi `///` dibawa ke JS dan `.d.ts`, ditukar kepada JSDoc.

## Batasan

- `HashMap` dan `HashSet` tiada pengekod icode; gunakan `BTreeMap` dan `BTreeSet` sebagai gantinya.
- Jenis rekursif ditolak kerana pengekod JS yang dijana tidak dapat menyatakan kitaran.
- Input `&[u8]` dinyahkod sebagai `Vec<u8>` dalam struktur pembalut dan dipinjam semula semasa masa panggilan, kerana icode tiada penyahkod untuk hirisan bait yang dipinjam.
- `Cow` hanya menyokong `str`; hayat eksplisit hanya membenarkan `'_`, manakala `'static` dan hayat bernama ditolak; input pinjaman boleh ubah tidak disokong.
- `cfg` dan `cfg_attr` tidak boleh digunakan untuk menyekat item API, medan struktur, atau varian enum; penjana tidak dapat menilai ciri sasaran pada baris perintah dan akan melaporkan ralat dengan lokasi kod sumber.
