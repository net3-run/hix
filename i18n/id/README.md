# hio_api

Kerangka kerja terpadu untuk HTTP (HTTP/1.1, HTTP/2, HTTP/3), caching sertifikat dinamis, dan pemrosesan batch streaming yang dibangun di atas runtime async thread-local hio dan codec biner kolom [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Semua permintaan RPC menggunakan PUT secara seragam; input, output, dan kesalahan bisnis semuanya disandikan dengan icode. Satu permintaan mendukung pemanggilan konkuren yang dimultiplexing dan dorongan streaming sisi server, serta enum inkremental dan modul pemanggilan sisi browser yang dihasilkan secara otomatis melalui pemindaian berbasis konvensi murni tanpa makro.

## Tujuan Desain

- Server multi-protokol terpadu: HTTP/1.1 disediakan secara default, sementara TLS, HTTP/2 (QUIC yang sepenuhnya dikembangkan sendiri), dan HTTP/3 diaktifkan sesuai permintaan melalui fitur, menyediakan abstraksi routing dan respons streaming yang konsisten.
- Arsitektur thread-local bebas kunci: Mewarisi model event-loop eksklusif per-core hio; jalur kritis tidak menggunakan kunci lintas-core, operasi atomik, atau kotak dispatch dinamis, dan rantai middleware dimonomorfisasi saat kompilasi.
- Pemrosesan batch terkelompok dan streaming yang dimultiplexing: Mendukung pemasangan middleware independen pada rute. Panggilan konkuren ke rute yang sama dipadatkan ke dalam satu PUT; server mengeksekusinya secara konkuren dan menulis kembali sesuai urutan penyelesaian melalui streaming dengan pembatas frame eksplisit, serta mendukung dorongan sisi server yang berkelanjutan untuk satu panggilan.
- Mekanisme penghalang write-head: generator kode memindai tanda tangan antarmuka saat kompilasi untuk SetCookie atau SetHeader dan menghasilkan RpcHandler::writes_head. Server menunda pembersihan header respons hingga semua panggilan write-head selesai, kemudian menggabungkan header dan melanjutkan output streaming.
- Cache sertifikat dinamis single-core bebas kunci: dimuat sesuai permintaan oleh SNI dan menggabungkan permintaan konkuren, mendukung berbagi wildcard dan callback kedaluwarsa. Instans cache yang sama mengeluarkan konfigurasi server TCP dan QUIC secara terpisah berdasarkan ALPN.
- Generasi kode berbasis konvensi murni, tanpa makro: Menggunakan parsing sintaks Rust untuk memindai direktori konvensi dan fungsi async publik, memelihara enumerasi fungsi secara inkremental dengan ID yang tidak pernah digunakan kembali dan dispatcher, serta menghasilkan modul JS yang dapat di-tree-shake sesuai permintaan dan deklarasi tipe lengkap yang selaras dengan [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Penjadwalan otomatis mulus dan pengulangan CAPTCHA: Runtime peramban secara otomatis mengelompokkan mikro-tugas per rute; panggilan streaming sisi server dikirim secara independen dan mendukung pembatalan. Ketika kode status CAPTCHA terpicu, pop-up tidak digabungkan—masing-masing panggilan diulang secara individual dengan kredensial yang dikembalikan melalui header permintaan.
- Restart tanpa gangguan dan penutupan yang mulus: Mengintegrasikan sinyal ShutdownFlag untuk proses draining, serta menyediakan alur restart panas tanpa kehilangan paket di Linux dengan koordinasi systemd, mencakup migrasi TCP dan perutean QUIC tingkat kernel berdasarkan pengodean DCID.

## Tata Letak Modul

Ruang kerja ini hanya berisi rangkaian RPC tingkat atas:

- core (hio_api_core): Kernel pemrosesan batch streaming berbasis icode, yang mendefinisikan pembingkaian respons eksplisit, kode status State, konteks permintaan Ctx dan akses properti, caching ekstraktor per batch, penghalang write-head RpcHandler::writes_head, serta StreamTx.
- cookie (hio_api_cookie): Middleware Cookie Perangkat dan ekstraktor DeviceId; satu i Cookie membawa pengidentifikasi berpanjang tetap dan tanggal penerbitan.
- captcha (hio_api_captcha): Ekstraktor kredensial pengulangan Captcha, yang mendekode base64url tanpa padding dalam header c.
- gen (hio_api_gen / hio-api-gen): Alat CLI pemindaian sintaks dan pembuatan kode Rust yang mengurai argumen melalui clap_args dan menghasilkan enum Func yang stabil secara inkremental, penyalur sisi server, modul codec frontend, serta deklarasi tipe.
- js: Runtime sisi peramban _.js, yang menyediakan antrean batch auto-coalescing berbasis mikro-tugas, penguraian frame streaming, pengulangan captcha independen, serta hook kode status.

## Ergonomi Backend

### Definisi Antarmuka Berbasis Konvensi Murni, Tanpa Makro

Mengikuti konvensi direktori [hpc](https://github.com/i18n-site/hpc), submodul publik di bawah direktori root dipindai dan sesuai dengan grup rute; fungsi async publik dalam suatu submodul diekspos langsung sebagai antarmuka tanpa memerlukan anotasi makro prosedural pada fungsi bisnis.

Sebagai contoh, pemetaan direktorinya adalah sebagai berikut:

- pub mod pub_api di api/mod.rs diekspos sebagai modul perutean gen::pub_api
- pub async fn signin di api/auth.rs diekspos sebagai antarmuka di bawah grup tersebut.

Parameter secara otomatis diklasifikasikan berdasarkan tipe selama penguraian sintaks:

- Primitif dan handle kerangka kerja, termasuk &Ctx, SetCookie, SetHeader, dan StreamTx, tidak disertakan dalam daftar parameter frontend.
- Ekstraktor dideklarasikan secara seragam melalui Ext, misalnya Ext(user): Ext<AuthUser>; tipe bisnis menggunakan jalur lengkap, misalnya Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, yang diekstraksi secara otomatis oleh konteks sisi server.
- Semua parameter yang tersisa dipetakan ke argumen panggilan front-end sesuai urutan deklarasi, dengan seluruh payload dikirim sebagai icode.

Contoh fungsi bisnis:

```rust
use hio_api_core::{Ext, Result, SetCookie, State, StreamTx};
use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct User {
  pub id: u64,
  pub name: String,
}

#[derive(Encode, Decode)]
pub enum SigninErr {
  BadPassword,
  Locked,
}

// Panggilan unary: abaikan parameter generik kedua jika tipe kesalahan khusus tidak diperlukan.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Ekstraktor khusus dan kesalahan bisnis bertipe kuat.
pub async fn profile(
  user: Ext<AuthUser>,
  ip: Ext<hio_srv_mw::Ip>,
) -> Result<User, SigninErr> {
  let _ = ip;
  Ok(User {
    id: user.id,
    name: user.name,
  })
}

// Antarmuka write-head: ditandai sebagai true pada writes_head yang dihasilkan ketika tanda tangan menyertakan SetCookie atau SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Mengembalikan kode status CAPTCHA dengan payload tantangan opsional.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Kesalahan bisnis secara otomatis dikonversi menjadi bingkai kesalahan bertipe kuat melalui ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Penolakan streaming sisi server: terus-menerus mengeluarkan entri melalui StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Saat klien terputus, send mengembalikan kesalahan; segera keluar dan lepaskan tugas hulu.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstraktor dan Caching Intra-Batch

Panggilan konkuren dalam batch yang sama berbagi konteks permintaan Ctx. Setelah ekstraktor khusus mengimplementasikan Extract, ia disimpan dalam cache berdasarkan TypeId di konteks lokal thread dalam batch tersebut, sehingga mencegah sub-panggilan konkuren yang berulang melakukan kueri status login atau basis data secara berlebihan.

```rust
use hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // Batalkan sub-panggilan saat ini secara langsung dengan kode status framework.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Penghalang Tulis-Header dan Eksekusi Konkuren

Header respons HTTP harus dikirim sebelum potongan badan pertama; jika tidak, server tidak dapat lagi mengeluarkan Set-Cookie.

Generator kode menghasilkan RpcHandler::writes_head(&self, func_id: u32) -> bool berdasarkan tanda tangan fungsi bisnis; server beralih mode output tergantung pada apakah batch berisi panggilan write-head:

- Untuk batch normal tanpa antarmuka write-head, middleware terluar langsung mengosongkan header respons HTTP setelah menuliskannya; sub-panggilan dieksekusi secara konkuren dan menulis kembali frame sesuai urutan penyelesaian.
- Saat batch berisi antarmuka write-head, semua sub-panggilan tetap diluncurkan secara konkuren, tetapi pengosongan header respons HTTP ditunda hingga setiap panggilan write-head selesai; frame dari panggilan normal yang selesai lebih awal disimpan dalam buffer memori. Saat panggilan write-head terakhir selesai atau keluar lebih awal, header respons digabungkan dan langsung dikirim, buffer dikosongkan, dan output streaming langsung dilanjutkan.

### Perutean, Middleware, dan Startup

Perutean menggunakan perakitan generik berbasis rantai, mendukung koeksistensi rute HTTP biasa dan rute pemrosesan batch yang dikelompokkan; semua rute dan middleware dimonomorfisasi pada saat kompilasi tanpa overhead dispatch dinamis. Lapisan dibungkus dari dalam ke luar sesuai urutan registrasi; lapisan yang terdaftar belakangan berada di sisi luar dan menerima permintaan terlebih dahulu.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Grup publik: pasang middleware Cookie pengidentifikasi perangkat
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Grup autentikasi: opsional lampirkan middleware independen sebelum digabungkan ke rute utama
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Rute HTTP biasa.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Middleware luar bersama.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Cookie perangkat lintas asal memerlukan credential untuk diaktifkan secara eksplisit
        .with_credential(true)
        // Header percobaan ulang captcha memerlukan allowlisting eksplisit
        .allow_header(CAPTCHA_HEADER),
    )
    .layer(BodyLimit::new(1024 * 1024))
    .layer(TraceLog::new());

  Server::bind("0.0.0.0:443")?
    .with_tls(tls_cfg)
    .with_ctrl_c()
    .serve(app)
    .await
}
```

hio_srv::Server yang mendasarinya menyediakan titik masuk eksplisit bagi pengemudi, yaitu Server::on(core, addr) dan Server::with_listener(listener); ketika fitur h3 diaktifkan, with_alt_svc dan serve_h3(app, h3_cfg) memungkinkan penyajian HTTP/1.1, HTTP/2, dan HTTP/3 pada port yang sama secara bersamaan, berbagi routing, middleware, dan flag shutdown yang sama.

### Middleware dan Utilitas Permintaan

Diadaptasi dari [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) dan [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) menjadi middleware thread-lokal dan extractor. Device Cookies disediakan oleh `hio_api_cookie`, middleware HTTP serbaguna oleh `hio_srv_mw`, dan credential captcha oleh `hio_api_captcha`:

- CookieI: menggunakan satu cookie i yang nilainya berupa pengenal perangkat enam belas byte ditambah tanggal terbit empat karakter tetap; jika tidak ada atau tidak berformat, byte acak dihasilkan dan dikirimkan dengan encoding base64url, dengan atribut HttpOnly, Secure, Path=/, Partitioned, serta kedaluwarsa maksimum empat ratus hari.
- Perpanjangan otomatis: ketika tanggal terbit melampaui interval perpanjangan bawaan ~12 hari atau jatuh di masa depan, i yang sama diterbitkan ulang dengan tanggal terbit yang diperbarui; tidak ada header respons yang ditulis untuk permintaan dalam interval tersebut. Proxy edge menggunakan 22 karakter pertama sebagai kunci routing yang stabil.
- Kebijakan domain: secara bawaan menggunakan CookieDomain::AUTO_TLD, yang mengekstrak label public-suffix di akhir dari Host permintaan (dapat disesuaikan melalui with_tld_level); CookieDomain::fixed untuk domain tetap yang ditentukan dan CookieDomain::HOST_ONLY untuk membatasi cakupan ke Host saat ini juga didukung.
- RealIp: header proxy tidak dipercaya secara bawaan; setelah memanggil .trusted(), alamat asli klien diselesaikan dengan urutan prioritas CF-Connecting-IP, X-Real-IP, X-Forwarded-For, dan kembali ke alamat koneksi peer jika tidak ada header yang cocok atau kepercayaan tidak diaktifkan.
- CaptchaToken: membaca credential captcha base64url dari header percobaan ulang c dan menyuntikkannya ke dalam konteks untuk verifikasi API.
- Cors: mendukung CorsOrigin::Any, CorsOrigin::Echo, dan CorsOrigin::Fixed; secara otomatis mencegat permintaan OPTIONS preflight dan mengembalikan 204; secara default hanya content-type yang diizinkan, dan header captcha ditambahkan melalui allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: memvalidasi batas panjang byte badan permintaan pada tahap middleware dan mengembalikan 413 Payload Too Large ketika melebihi batas.
- TraceLog: ketika target log Info yang sesuai diaktifkan, merekam metode, jalur, kode status, alamat peer, dan durasi mikrodetik dari setiap permintaan.

## Protokol Wire dan Kode Status

### Pembingkaian Permintaan dan Respons

Metode permintaan ditetapkan ke PUT; badan adalah satu CallLi yang disandikan icode:

- id_li: daftar nomor urutan panggilan; nomor urutan unik dalam batch yang sama.
- func_li: Daftar nomor urut enum fungsi
- arg_li: Daftar payload byte yang disandikan icode untuk argumen yang sesuai

Respons mengembalikan HTTP 200, menggunakan pembingkaian berbasis panjang yang eksplisit dalam HTTP/1.1 Transfer-Encoding: chunked atau aliran DATA dari HTTP/2 dan HTTP/3; parsing tidak bergantung pada batas segmentasi lapisan transport:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Dalam batch yang sama, call_id yang berbeda ditulis kembali dalam urutan penyelesaian aktual; titik akhir streaming sisi server mengeluarkan beberapa frame StreamItem berturut-turut untuk call_id yang sama, diikuti oleh frame StreamEnd atau error. Ketika call_id adalah 0, ini menunjukkan kesalahan pembingkaian tingkat batch seperti kegagalan dekode, overflow hitungan, atau batas ukuran terlampaui.

### Definisi Kode Status

Representasi dasar menggunakan u8 untuk status panggilan individual; kerangka kerja mencadangkan semantik berikut:

- Ok: Panggilan unary berhasil; payload adalah byte icode dari nilai kembali
- StreamItem: Item data streaming tunggal; payload adalah byte icode dari tipe item
- StreamEnd: Streaming selesai secara normal; payload kosong
- Err: Kesalahan lapisan bisnis dikembalikan; payload adalah byte icode dari tipe kesalahan endpoint
- Captcha: Verifikasi manusia diperlukan; payload opsional berisi data tantangan captcha
- NeedSignin: Tidak masuk atau sesi telah kedaluwarsa
- NoPermission: Izin tidak mencukupi
- RateLimit: Batas kecepatan terpicu
- MissFunc: Nomor urut fungsi tidak ditemukan atau telah dinonaktifkan
- ArgsInvalid: Kegagalan mendekode badan permintaan, argumen input, atau header permintaan captcha.
- BatchLimit: Jumlah panggilan atau ukuran payload per batch melebihi batas
- Internal: Kesalahan server internal yang tidak terduga
- MiddlewareErr: Middleware menolak atau gagal dieksekusi

### Mekanisme Coba Ulang Captcha

Saat beberapa sub-panggilan konkuren memicu Captcha secara bersamaan, frontend tidak menggabungkan prompt captcha; sebaliknya, frontend secara independen memanggil fungsi captcha asinkron yang telah terdaftar pengguna untuk setiap call_id, lalu mengirimkan kembali satu permintaan PUT yang membawa kredensial base64url dalam header permintaan HTTP `c` langsung ke server.

## Pembuatan Kode dan Evolusi Inkremental

### Pemindaian dan Argumen CLI

Alat CLI mengurai argumen melalui clap_args dan memindai modul serta fungsi publik di bawah direktori sumber yang ditentukan:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Argumen posisi: jalur ke direktori sumber API Rust (yang berisi mod.rs atau lib.rs).
- --rs: Direktori keluaran untuk enum Rust, pengikat rute, dan dispatcher yang dibuat
- --js: Direktori keluaran untuk codec frontend, fungsi endpoint, dan deklarasi tipe yang dibuat
- --runtime: Jalur impor untuk runtime frontend dalam kode yang dibuat; defaultnya ./_.js
- --icode-pkg: nama paket impor untuk runtime dasar icode dalam kode yang dibuat; defaultnya @i18n.site/icode.
- --bigint-type: memetakan alias tipe yang ditentukan ke codec BigInt (u64n atau i64n); mendukung nilai yang dipisahkan koma atau flag yang diulang.

### Pembuatan Enum Stabil Inkremental dan Struktur Argumen

Setiap pemindaian pertama-tama membaca file yang telah dibuat sebelumnya dan menyelaraskan penomoran berdasarkan nama lengkap fungsi; fungsi baru menerima nomor sekuensial berikutnya, fungsi yang dihapus tetap mempertahankan nomornya sebagai penanda komentar yang tidak akan pernah digunakan kembali, dan fungsi yang dipulihkan dengan nama yang sama akan terus menggunakan nomor aslinya, sehingga memastikan kompatibilitas protokol antar versi selama rilis abu-abu dan restart mendadak:

```rust
// JANGAN DIUBAH , DIBUAT OLEH hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Untuk argumen fungsi bisnis (tidak termasuk parameter kerangka kerja), aturan berikut diterapkan secara otomatis:

- Nol argumen bisnis: kirimkan payload kosong secara langsung; tidak ada struktur yang dibuat.
- Satu argumen bisnis yang sudah berupa struktur khusus: gunakan kembali struktur tersebut secara langsung.
- Parameter input skalar, kontainer, atau enum tunggal, serta fungsi multi-parameter, secara otomatis menyintesis struktur input tersembunyi dalam file yang dibuat untuk membawa anotasi trailing metadata icode, sehingga memudahkan penambahan parameter opsional di bagian akhir nanti tanpa merusak kompatibilitas dengan klien lama.
- Jika sebuah fungsi bisnis menerima argumen sebagai &str atau &[u8], struktur argumen yang dihasilkan secara otomatis membawa parameter lifetime dan meminjam dari buffer permintaan dengan dekode tanpa salinan; parameter Option berurutan di akhir secara otomatis dianotasi dengan penanda nilai default icode.

### Pelacakan dan Validasi Keterjangkauan Tipe

Scanner dimulai dari tipe antarmuka akar yang diekspos oleh setiap rute, lalu menelusuri ke bawah melalui argumen, nilai kembalian, item StreamTx, dan kesalahan bisnis untuk melacak struktur kustom, enum, serta alias tipe yang dirujuk di seluruh modul dan workspace:

- Hanya tipe yang benar-benar dapat dijangkau dari antarmuka yang akan dihasilkan; struktur data internal yang bersifat privat tidak diekspos ke frontend.
- Struktur generik dimonormorfisasi berdasarkan argumen tipe antarmuka; alias tipe diselesaikan secara transparan.
- Atribut skip dan default const di tingkat field disinkronkan; jika nilai default mengandung ekspresi kompleks yang tidak dapat dievaluasi secara statis, kesalahan saat pemindaian akan dilaporkan.
- Untuk tipe integer yang memerlukan presisi enam puluh empat bit penuh, --bigint-type memetakan alias yang ditentukan ke codec BigInt guna menghindari kehilangan presisi akibat float presisi ganda di browser.
- Jika tipe kustom yang dapat dijangkau tidak memiliki derive icode Encode atau Decode, fase pemindaian akan melaporkan kesalahan beserta jalur file yang tepat.

### Struktur Artefak JS dan Penerusan Komentar

Mengikuti gaya kompilasi statis dari [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), pembuatan kode frontend diimplementasikan dalam Rust murni tanpa dependensi pada runtime host Node atau Bun:

- Struktur dan tuple mempertahankan representasi array-posisional yang ringkas; saat kompilasi, kombinator native yang digunakan berulang kali diekstraksi ke dalam _e.js dan _d.js yang dibagikan; tipe dengan signatur wire yang sama secara otomatis diekspor ulang untuk penggunaan kembali, sehingga memungkinkan bundler melakukan tree-shaking sesuai kebutuhan.
- Sebuah objek konstanta indeks field dihasilkan selaras dengan setiap struktur, mendukung dekonstruksi array maupun akses field berbasis nama melalui konstanta indeks, tanpa overhead pembungkusan objek.
- Enum tanpa payload menghasilkan objek konstanta integer bernama; enum yang membawa payload menghasilkan union tuple terdiferensiasi; enum dan struktur kesalahan bisnis secara otomatis diikat ke decoder kesalahan dari panggilan yang bersangkutan.
- Setiap file antarmuka mengimpor primitif pemanggilan dasar dari ./_.js, secara otomatis mengikat ID fungsi, encoder input, decoder output, dan decoder kesalahan.
- Ini juga secara sinkron menghasilkan file deklarasi .d.ts yang lengkap, menggunakan tuple bernama TypeScript untuk mempertahankan semua nama field, tipe konstanta indeks field, dan definisi varian enum.
- Mengekstrak komentar dokumentasi dari sumber Rust dan secara otomatis meneruskannya ke fungsi, parameter, struct, field, serta varian enum dalam file .js dan .d.ts yang dihasilkan.

## Ergonomi frontend

### Konfigurasi runtime

Runtime frontend ./_.js mengekspor State, StatusError, dan hook konfigurasi lingkungan berikut:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Atur alamat basis API atau awalan rute
setBase('/api')

// Opsional: sesuaikan batas batch (default: hingga 64 item dan 256 KiB per batch).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Daftarkan logika pop-up CAPTCHA asinkron; setiap pemicu akan memanggilnya secara terpisah tanpa digabungkan
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Daftarkan hook kode status global; nilai kembalian dapat digunakan untuk berhenti berlangganan.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Panggilan bisnis dan pengelompokan otomatis

Fungsi frontend yang dihasilkan berperilaku identik dengan fungsi asinkron biasa; runtime mempertahankan antrean tertunda per rute dan mendukung pengiriman sinyal serta header melalui parameter opsional di akhir:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Panggilan ke rute yang sama dalam event loop yang sama akan otomatis digabungkan menjadi satu PUT melalui microtask
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Field dapat diakses melalui dekonstruksi atau konstanta indeks struct, tanpa objek pembungkus tambahan
const [uid, name] = user
console.log(uid, name, user[User.name])

// Kesalahan bisnis yang bertipe kuat akan otomatis didekodekan lalu dilempar
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Kata sandi salah')
  }
}

// Streaming sisi server yang mendorong data akan mengembalikan AsyncIterable dan mendukung pembatalan aktif melalui AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Aturan pengelompokan dan pengiriman langsung:

- Panggilan unari pada rute yang sama akan dimasukkan ke antrean, dan microtask dijadwalkan pada item pertama untuk mengosongkan antrean secara massal; ketika jumlah item antrean atau jumlah byte yang disandikan mencapai batas, batch akan langsung dikirim.
- Panggilan ulang yang membawa header captcha c, payload berukuran besar yang melebihi ambang batas byte untuk satu batch, serta panggilan streaming sisi server secara otomatis melewati antrean batch dan mengirimkan permintaan PUT independen, sehingga pembatalan permintaan streaming dari frontend tidak secara tidak sengaja memotong panggilan singkat dalam batch yang sama.

## Cache Sertifikat Dinamis

Untuk skenario TLS dan QUIC multi-domain, menyediakan kontrak pemuatan sertifikat dan cache bebas-kunci single-core:

- Adaptasi penyimpanan yang terpisah: hio_cert_trait::CertLoader tidak memerlukan batasan Send, sehingga lapisan bawah dapat langsung menyimpan pool koneksi thread-local; load menerima SNI opsional (mengembalikan CertScope::Default saat SNI tidak ada) dan mendukung scope Exact serta Wildcard.
- Penggabungan dan pengosongan konkuren: hio_cert::CertStore dibagikan melalui Rc per-core; pemuatan dingin konkuren untuk domain yang sama digabungkan menjadi satu pengambilan upstream dengan kontrol timeout; mendukung kebijakan pengosongan S3-FIFO dan LRU, caching negatif untuk hasil kosong dan kesalahan, serta pembersihan berkala di latar belakang.
- Penghapusan yang aman terhadap kedaluwarsa: saat sertifikat yang telah kedaluwarsa terdeteksi, ExpiredCert yang berisi sidik jari SHA-256 dari sertifikat daun diteruskan ke CertLoader::remove, sehingga mencegah penghapusan tidak sengaja terhadap sertifikat yang baru diterbitkan saat terjadi pembaruan secara konkuren.
- Penggunaan kembali lintas protokol: CertStore yang sama menghasilkan dan menyimpan konfigurasi server TCP dan QUIC melalui resolve_tcp dan resolve_quic sesuai dengan daftar ALPN yang dikonfigurasi, serta mengimplementasikan antarmuka SniResolve untuk integrasi langsung dengan proses jabat tangan TLS.

## Penutupan yang mulus dan restart tanpa gangguan

### Sinyal penutupan dan pengurasan koneksi

Server memantau sinyal interupsi dan terminasi melalui hio_signal::ShutdownFlag (Server::with_shutdown_flag atau antarmuka Server::with_ctrl_c):

- Setelah menerima sinyal, segera hentikan penerimaan koneksi baru, bangunkan dan tutup koneksi jangka panjang yang tidak aktif; secara bersamaan kirimkan bingkai GOAWAY ke koneksi HTTP/2 dan HTTP/3 yang aktif untuk memberitahu klien agar bermigrasi.
- Tunggu hingga permintaan yang sedang berjalan dan stream aktif selesai secara alami dalam jendela drain_timeout, kemudian ambil kembali koneksi yang tersisa secara mulus dan akhiri proses jika timeout tercapai.

### Restart Panas Linux dan Integrasi systemd

Dengan menargetkan arsitektur event-loop independen per-core di Linux, hio_restart dan hio_quic_dcid bekerja sama untuk mencapai restart panas tanpa kehilangan paket:

- Pembagian lalu lintas tingkat kernel dan migrasi TCP: setiap inti worker mendengarkan port melalui SO_REUSEPORT; pada Linux, KernelRouter membuat peta bersama dan melampirkan BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Setelah instans baru siap, generasi active_gen dialihkan untuk mengarahkan koneksi baru ke proses baru, sementara net.ipv4.tcp_migrate_req memigrasikan koneksi handshake yang belum diambil oleh accept.
- Perutean QUIC berbasis DCID: server QUIC menyandikan versi magic, nomor generasi, dan ID inti worker ke dalam pengidentifikasi koneksi tujuan DcidRoute. Selama jendela peningkatan, program eBPF mengarahkan paket handshake berkepala panjang ke generasi baru dan paket data berkepala pendek yang membawa generasi lama kembali ke inti yang sesuai dari proses lama, yang bekerja sama dengan mengeluarkan HTTP/3 GOAWAY untuk memandu migrasi klien.
- Alur koordinasi systemd: unit layanan menggunakan mode Type=notify; SdNotify melaporkan status Ready, Reloading, dan Stopping ke systemd, serta menyerahkan deskriptor file peta BPF melalui soket domain Unix sebelum memberi tahu instans lama untuk menguras koneksi.
- Fallback mesin pengembangan dan lingkungan terbatas: pada macOS atau di lingkungan yang tidak memiliki hak istimewa CAP_BPF / CAP_NET_ADMIN, sistem secara otomatis beralih ke penyerahan deskriptor file mendengarkan melalui SCM_RIGHTS soket domain Unix (handoff_listener) dan menyelesaikan pengurasan koneksi bersama dengan GOAWAY.

## Membangun Ruang Kerja Ini

Crates bergantung pada runtime melalui persyaratan `path` di samping `version` registry, sehingga checkout [hio](https://atomgit.com/net3/hio) harus berada di samping repositori ini. `cargo publish` menghapus path dan mempertahankan persyaratan versi, sehingga tata letak lokal tidak mengubah rilis.
