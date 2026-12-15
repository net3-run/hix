[![lisensi](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Bahasa Inggris](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Bahasa Mandarin Sederhana](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Alat pemindaian dan pembuatan kode tanpa makro untuk tumpukan API hio.

Alat ini membaca kode sumber Rust dari direktori konvensional, menyelesaikan semua tipe format kabel yang dapat diakses dari fungsi async publik, lalu menghasilkan penyalur Rust yang stabil beserta modul enkode/decode peramban yang kompatibel secara byte dengan icode Rust.

## Instalasi

```sh
cargo install --path gen
```

## Penggunaan

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parameter:

- `<api_dir>`: Direktori yang berisi `mod.rs` atau `lib.rs`; setiap sub-modul publik di bawahnya dipetakan ke satu grup rute.
- `--rs`: Direktori keluaran untuk file `func.rs`, `mod.rs`, dan penyalur per rute.
- `--js`: Direktori keluaran untuk modul enkode/decode, konstanta, dan deklarasi `.d.ts`.
- `--runtime`: Jalur impor untuk runtime sisi depan, default `./_.js`.
- `--icode-pkg`: Nama paket atau jalur sumber untuk runtime icode sisi depan, default `@i18n.site/icode`.
- `--bigint-type`: Alias tipe yang akan dipetakan ke enkode/decode BigInt `u64n` atau `i64n`; dapat diberikan berulang kali atau dipisahkan dengan koma.

## Konvensi Pemindaian

Rute adalah sub-modul publik di bawah `api_dir`; setiap `async fn` publik dalam suatu modul merupakan antarmuka, dan urutan parameter menentukan urutan format kabel. Modul publik bersarang di bawah suatu rute tetap berada dalam grup rute tersebut.

Parameter kerangka kerja tidak disertakan dalam tanda tangan sisi depan:

- `&Ctx`.
- `SetCookie` dan `SetHeader`—jika salah satunya muncul, antarmuka ditandai sebagai penulisan header respons.
- `Ext<T>`—diekstrak dari konteks permintaan dan diteruskan sebagai `Ext(Rc<T>)`.
- `StreamTx<T>`—menandai antarmuka sebagai panggilan streaming sisi server; tipe entri adalah `T`.

Semua parameter lainnya adalah parameter masukan bisnis. Fungsi mengembalikan `hio_api_core::Result<T>` atau `hio_api_core::Result<T, E>`; fungsi streaming mengembalikan `hio_api_core::Result<()>` atau `hio_api_core::Result<(), E>`. Parameter masukan atau elemen stream `Result<T, E>` pada tingkat kabel harus secara eksplisit menentukan kedua parameter tipe dan dirender sebagai `core::result::Result`.

Jalur artefak yang dihasilkan harus menggunakan ASCII. Setelah konversi ASCII ke huruf kecil, jalur diperiksa duplikatnya terhadap file bawaan dan satu sama lain; jalur non-ASCII atau konflik akan menghentikan proses sebelum file ditulis.

## Penomoran fungsi yang stabil

Sebelum pembuatan, enum `Func` sebelumnya dibaca. Varian yang sudah ada tetap mempertahankan nomornya; varian yang dihapus dipertahankan sebagai komentar `// Variant = Id,`; varian baru melanjutkan setelah nomor historis tertinggi. Nomor tidak pernah dialokasikan ulang ke fungsi lain, sehingga klien lama tetap kompatibel selama peningkatan canary. Nomor hanya diambil dari `func.rs` di direktori output: jika file tersebut tidak ada sementara file hasil lainnya masih ada, tidak dapat dibaca, atau tidak dapat diurai, proses pembuatan gagal secara langsung alih-alih menomori ulang; menghapus seluruh direktori output adalah cara eksplisit untuk menomori ulang.

## Pembungkusan parameter input

Parameter input bisnis didekode secara seragam di satu titik:

- Tidak ada parameter input bisnis: muatan permintaan kosong.
- Satu-satunya input bisnis adalah sebuah struct: struct tersebut didekode secara langsung.
- Satu-satunya input bisnis adalah skalar, kontainer, tuple, atau enum, atau terdapat beberapa input: sebuah `#[derive(icode::Decode)] struct __<Route><Fn>Args` tersembunyi akan dibuat.
- Peminjaman `&str` dipertahankan, sehingga struct pembungkus membawa lifetime; `&[u8]` disimpan sebagai `Vec<u8>` dan dipinjam kembali saat pemanggilan.
- Bidang `Option<T>` berurutan di akhir secara otomatis mendapatkan `#[icode(default)]`, sehingga klien lama dapat mengabaikannya.

Setiap rute juga menghasilkan `Service` yang mengimplementasikan `RpcHandler` dan konstruktor `service()` untuk digunakan dengan `Router::put`.

## Keterjangkauan tipe

Scanner menelusuri `mod`, `use`, dan `pub use` di sepanjang parameter input, nilai kembalian, entri streaming, dan kesalahan bisnis, mencakup dependensi jalur di dalam workspace, dan hanya menghasilkan tipe yang benar-benar dapat dijangkau.

- Struct dan enum generik dimonomorfisasi berdasarkan argumen tipe konkretnya.
- Alias `type` diperluas secara otomatis; alias yang ditentukan melalui `--bigint-type` tidak menghasilkan file dan langsung menggunakan codec BigInt.
- `#[icode(skip)]`, `#[icode(default)]`, dan literal `#[icode(default = ...)]` tingkat bidang disinkronkan ke dalam skema; `#[icode(default)]` polos hanya diturunkan dari `Default::default()` yang dapat direproduksi secara statis.
- Baik `#[icode(...)]` tingkat kontainer maupun tingkat bidang diurai secara ketat; atribut yang tidak dikenal dan `default = ...` selalu menghasilkan kesalahan.
- Generasi akan gagal dengan menampilkan file sumber dan nomor baris ketika implementasi `Default` ditulis secara manual, sebuah enum tidak memiliki `#[default]` atau memilikinya lebih dari satu, terdapat field `Result`, nilai default bukan literal, field tanpa default eksplisit mengikuti field yang memiliki default, atau tipe yang terjangkau tidak memiliki derive `Encode`/`Decode`.

## Artefak frontend

Artefak frontend mencerminkan `icode.js`:

- Ekspresi majemuk yang berulang diekstraksi ke dalam `_e.js` dan `_d.js`, ditandai dengan `/*#__PURE__*/`; tipe dengan format wire yang identik dalam namespace yang sama mengekspor ulang codec pertama secara langsung.
- Setiap tipe bernama menghasilkan `<Name>E.js` dan `<Name>D.js`.
- Indeks field struct diekspor sebagai `export const Name = { field: 0 }`; nomor varian enum diekspor dengan cara yang sama.
- Setiap rute menghasilkan `<route>.js`, mengimpor `req` dan `stream` dari `--runtime`, serta mengikat nomor fungsi, encoder input, decoder hasil, dan decoder error.
- `ty.d.ts` mendeklarasikan tuple bernama struct, konstanta indeks read-only, union enum, dan varian yang membawa payload.
- Komentar dokumentasi `///` diteruskan ke JS dan `.d.ts`, diubah menjadi JSDoc.

## Keterbatasan

- `HashMap` dan `HashSet` tidak memiliki codec icode; gunakan `BTreeMap` dan `BTreeSet` sebagai gantinya.
- Tipe rekursif ditolak karena codec JS yang dihasilkan tidak dapat mengekspresikan siklus.
- Input `&[u8]` didekode sebagai `Vec<u8>` dalam struct pembungkus, lalu di-pinjam ulang saat pemanggilan, karena icode tidak memiliki decoder untuk irisan byte yang dipinjam.
- `Cow` hanya mendukung `str`; lifetime eksplisit hanya mengizinkan `'_`, sedangkan `'static` dan lifetime bernama ditolak; input pinjam yang dapat diubah tidak didukung.
- `cfg` dan `cfg_attr` tidak dapat digunakan untuk membatasi item API, field struct, atau varian enum; generator tidak dapat mengevaluasi fitur target di baris perintah dan akan melaporkan error beserta lokasi kode sumber.
