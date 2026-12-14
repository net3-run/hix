[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inggris](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Tionghoa Sederhana](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Alat pemindaian tanpa makro dan pembangkit kode untuk tumpukan teknologi API hio.

Alat ini membaca kode sumber Rust di direktori yang telah ditentukan, menganalisis semua tipe format lini yang dapat dijangkau dari fungsi asinkron publik, lalu menghasilkan dispatcher Rust yang stabil serta modul enkode-dekode peramban yang konsisten di level byte dengan icode Rust.

## Instalasi

```sh
cargo install --path gen
```

## Penggunaan

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parameter:

- `<api_dir>`: Direktori yang berisi `mod.rs` atau `lib.rs`; setiap submodul publik di bawahnya berkorespondensi dengan satu grup rute.
- `--rs`: Direktori output untuk `func.rs`, `mod.rs`, dan masing-masing dispatcher rute.
- `--js`: Direktori modul dekode/encode, konstanta, dan deklarasi `.d.ts` yang dihasilkan.
- `--runtime`: Path impor runtime frontend, default `./_.js`.
- `--icode-pkg`: Nama paket atau path kode sumber runtime icode frontend, default `@i18n.site/icode`.
- `--bigint-type`: Alias tipe yang perlu dipetakan ke dekode/encode BigInt `u64n` atau `i64n`, dapat dimasukkan berulang kali atau dipisahkan dengan koma.

## Konvensi Pemindaian

Rute adalah submodul publik di bawah `api_dir`. Setiap `async fn` publik di dalam modul merupakan satu antarmuka, dan urutan parameternya sama dengan urutan format lini. Modul publik yang bersarang di bawah suatu rute tetap termasuk dalam grup rute tersebut.

Parameter framework tidak masuk ke tanda tangan frontend:

- `&Ctx`.
- `SetCookie` dan `SetHeader`, jika salah satu muncul, antarmuka ditandai sebagai penulisan header respons.
- `Ext<T>`, diekstrak dari konteks permintaan lalu diteruskan sebagai `Ext(Rc<T>)`.
- `StreamTx<T>`, menandai antarmuka sebagai pemanggilan streaming sisi server, dengan tipe entri `T`.

Parameter lainnya adalah parameter masuk bisnis. Fungsi mengembalikan `hio_api_core::Result<T>` atau `hio_api_core::Result<T, E>`, sedangkan fungsi streaming mengembalikan `hio_api_core::Result<()>` atau `hio_api_core::Result<(), E>`. Parameter masuk `Result<T, E>` atau elemen streaming tingkat lini harus menyatakan kedua parameter tipe dan dirender sebagai `core::result::Result`.

Path produk yang dihasilkan harus ASCII. Setelah path dilipat berdasarkan huruf besar-kecil ASCII, path diperiksa duplikatnya dengan file bawaan dan satu sama lain; path non-ASCII atau konflik akan menghentikan proses sebelum file apa pun ditulis.

## Penomoran Fungsi yang Stabil

Sebelum pembuatan, enumerasi `Func` dari proses sebelumnya akan dibaca. Varian yang sudah ada tetap mempertahankan nomornya, varian yang dihapus dipertahankan dengan komentar `// Variant = Id,`, dan varian baru melanjutkan penomoran dari nomor maksimum historis. Nomor tidak akan dialokasikan ulang ke fungsi lain, sehingga klien lama tetap kompatibel selama peningkatan bertahap. Penomoran hanya berasal dari `func.rs` di direktori output: jika file tersebut hilang sementara file hasil lainnya masih ada, tidak dapat dibaca, atau tidak dapat diurai, proses pembuatan akan langsung gagal alih-alih menomori ulang; menghapus seluruh direktori output adalah cara eksplisit untuk menomori ulang.

## Pengemasan Parameter Masuk

Parameter masuk bisnis didekode secara terpusat di satu tempat:

- Tidak ada parameter masuk bisnis: payload permintaan kosong.
- Satu-satunya parameter masuk bisnis adalah struct: dekode struct tersebut secara langsung.
- Satu-satunya parameter masuk bisnis adalah skalar, kontainer, tuple, atau enumerasi, atau terdapat beberapa parameter masuk: buat `#[derive(icode::Decode)] struct __<Route><Fn>Args` tersembunyi.
- `&str` mempertahankan pinjamannya, sehingga struct pembungkus menyertakan lifetime; `&[u8]` disimpan sebagai `Vec<u8>` dan dipinjam saat pemanggilan.
- `Option<T>` yang berurutan di akhir secara otomatis diberi `#[icode(default)]`, sehingga klien lama dapat mengabaikannya.

Setiap rute juga menghasilkan `Service` yang mengimplementasikan `RpcHandler` serta konstruktor `service()` untuk digunakan oleh `Router::put`.

## Keterjangkauan Tipe

Scanner menelusuri `mod`, `use`, dan `pub use` melalui parameter masuk, nilai kembali, entri streaming, dan kesalahan bisnis, mencakup dependensi path di seluruh workspace, dan hanya menghasilkan tipe yang benar-benar dapat dijangkau.

- Struct dan enumerasi generik distatiskan berdasarkan argumen konkret.
- Alias `type` dikembangkan secara otomatis; alias yang ditentukan dengan `--bigint-type` tidak menghasilkan file, melainkan langsung menggunakan dekode/encode BigInt.
- `#[icode(skip)]`, `#[icode(default)]`, dan literal `#[icode(default = ...)]` pada field akan disinkronkan ke schema; `#[icode(default)]` polos hanya diturunkan berdasarkan `Default::default()` yang dapat direproduksi secara statis.
- `#[icode(...)]` tingkat kontainer dan field diurai secara ketat; atribut yang tidak dikenal dan `default = ...` semuanya akan menghasilkan kesalahan.
- Jika `Default` ditulis tangan, enumerasi kurang atau memiliki beberapa `#[default]`, terdapat field `Result`, nilai default bukan literal, terdapat field tanpa penanda default setelah field default, atau tipe yang dapat dijangkau tidak memiliki turunan `Encode` atau `Decode`, proses pembuatan akan gagal dan menampilkan file sumber serta nomor barisnya.

## Produk Frontend

Produk frontend menargetkan `icode.js`:

- Ekspresi majemuk yang berulang diekstraksi ke `_e.js` dan `_d.js`, ditandai dengan `/*#__PURE__*/`; tipe dengan format lini yang sama dalam namespace yang sama akan langsung mengekspor ulang dekode/encode pertama.
- Setiap tipe bernama menghasilkan `<Name>E.js` dan `<Name>D.js`.
- Indeks field struct diekspor sebagai `export const Name = { field: 0 }`; nomor varian enumerasi juga diekspor dengan cara yang sama.
- Setiap rute menghasilkan `<route>.js`, mengimpor `req` dan `stream` dari `--runtime`, serta mengikat nomor fungsi, pengode parameter masuk, dekode hasil, dan dekode kesalahan.
- `ty.d.ts` mendeklarasikan tuple bernama struct, konstanta indeks baca-saja, union enumerasi, dan varian dengan payload.
- Komentar `///` diteruskan ke JS dan `.d.ts`, lalu diubah menjadi JSDoc.

## Batasan

- `HashMap` dan `HashSet` tidak memiliki kodek icode, silakan gunakan `BTreeMap` dan `BTreeSet` sebagai gantinya.
- Tipe rekursif akan ditolak karena kodek JS yang dihasilkan tidak dapat mengekspresikan siklus.
- Parameter masuk `&[u8]` dalam struktur pembungkus didekodekan sebagai `Vec<u8>`, lalu dipinjam saat pemanggilan, karena icode tidak memiliki decoder untuk slice byte yang dipinjam.
- `Cow` hanya mendukung `str`; lifetime eksplisit hanya mengizinkan `'_`, sedangkan `'static` dan lifetime bernama akan ditolak; parameter masuk pinjaman mutabel tidak didukung.
- `cfg` dan `cfg_attr` tidak dapat mengontrol item API, bidang struktur, dan varian enum; generator tidak dapat mengevaluasi feature target di baris perintah, sehingga akan menghasilkan error dengan lokasi kode sumber.
