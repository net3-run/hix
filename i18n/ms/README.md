# hio_api

Satu rangka kerja bersepadu untuk HTTP (HTTP/1.1, HTTP/2, HTTP/3), penimbalan sijil dinamik, dan pemprosesan kelompok penstriman yang dibina berasaskan masa jalan async setempat-bebenang hio dan pengekod binari berkolom [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Semua permintaan RPC secara seragam menggunakan PUT; input, output, dan ralat perniagaan semuanya diekodkan dengan icode. Satu permintaan menyokong seruan serentak yang dimultipleks serta tolakan penstriman di bahagian pelayan, manakala enum berperingkat dan modul panggilan bahagian pelayar dijana secara automatik melalui pengimbasan berasaskan konvensyen tulen tanpa makro.

## Matlamat Reka Bentuk

- Pelayan berbilang protokol yang bersepadu: HTTP/1.1 disediakan secara lalai, manakala TLS, HTTP/2 (QUIC buatan dalaman sepenuhnya), dan HTTP/3 diaktifkan mengikut permintaan melalui ciri-ciri, lalu mendedahkan abstraksi penghalaan dan respons penstriman yang konsisten.
- Seni bina bebas-kunci setempat-bebenang: Mewarisi model gelung acara eksklusif setiap teras hio; laluan kritikal tidak memperkenalkan kunci rentas teras, operasi atomik, atau pembungkusan penghantaran dinamik, dan rantaian perisian tengah dimonomorfikkan semasa masa kompilasi.
- Pemprosesan kelompok berkumpulan dan penstriman yang dimultipleks: Menyokong pemasangan perisian tengah bebas pada laluan. Seruan serentak ke laluan yang sama dikumpulkan ke dalam satu PUT; pelayan melaksanakannya secara serentak dan menulis semula mengikut urutan penyelesaian melalui penstriman bersempadan bingkai yang eksplisit, di samping menyokong tolakan berterusan di bahagian pelayan untuk satu seruan.
- Mekanisme halangan kepala-tulisan: Penjana kod mengimbas tandatangan antara muka semasa masa kompilasi untuk SetCookie atau SetHeader dan menjana RpcHandler::writes_head. Pelayan menangguhkan pembilasan pengepala respons sehingga semua panggilan kepala-tulisan selesai, kemudian menggabungkan pengepala tersebut dan menyambung semula output penstriman.
- Penimbal sijil dinamik bebas-kunci teras tunggal: Memuatkan sijil mengikut permintaan melalui SNI dan menggabungkan permintaan serentak, serta menyokong perkongsian tanda palang dan panggilan balik tamat tempoh. Instans penimbal yang sama mengeluarkan konfigurasi pelayan TCP dan QUIC secara berasingan berdasarkan ALPN.
- Penjanaan kod berasaskan konvensyen tulen tanpa makro: Menggunakan penghuraian sintaks Rust untuk mengimbas direktori konvensyen dan fungsi async awam, sambil mengekalkan penyenaraian fungsi secara berperingkat dengan ID yang tidak pernah diguna semula serta penghantar, dan menjana modul JS yang boleh dipangkas mengikut permintaan serta pengisytiharan jenis penuh yang selaras dengan [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Penyusunan kelompok automatik yang lancar dan cubaan semula CAPTCHA: Masa jalan pelayar menyusun kelompok mikro tugasan secara automatik mengikut laluan; panggilan penstriman di bahagian pelayan dihantar secara berasingan dan menyokong pembatalan. Apabila kod status CAPTCHA dicetuskan, tetingkap timbul tidak digabungkan—setiap panggilan dicuba semula secara individu dengan kredential dikembalikan melalui pengepala permintaan.
- Permulaan semula tanpa gangguan dan penutupan terkawal: Mengintegrasikan isyarat ShutdownFlag untuk penutupan beransur-ansur, dan menyediakan aliran permulaan semula panas tanpa kehilangan paket pada Linux dengan penyelarasan systemd, merangkumi penghijrahan TCP dan penghalaan QUIC peringkat kernel berdasarkan pengekodan DCID.

## Susun Atur Modul

Ruang kerja ini hanya mengandungi suite RPC peringkat atasan:

- core (hio_api_core): Teras pemprosesan kelompok penstriman berasaskan icode, yang mentakrifkan pembingkaian respons secara eksplisit, kod status State, konteks permintaan Ctx dan akses sifat, cache pengekstrak bagi setiap kelompok, halangan kepala-tulisan RpcHandler::writes_head, dan StreamTx.
- cookie (hio_api_cookie): Perisian tengah Kuki Peranti dan pengekstrak DeviceId; satu i Cookie membawa pengecam panjang tetap dan tarikh pengeluaran.
- captcha (hio_api_captcha): Pengekstrak kredential cubaan semula Captcha, menyahkod base64url tanpa padding dalam pengepala c.
- gen (hio_api_gen / hio-api-gen): Alat CLI pengimbasan sintaks Rust dan penjanaan kod yang menghurai argumen melalui clap_args dan menghasilkan enum Func yang stabil secara beransur-ansur, penghantar di bahagian pelayan, modul pengekod hadapan, dan pengisytiharan jenis.
- js: masa jalan bahagian pelayar _.js, menyediakan baris gilir kelompok penyatuan automatik berasaskan mikro tugasan, penghuraian bingkai penstriman, cubaan semula captcha secara berasingan, dan cangkuk kod status.

## Keergonomikan Bahagian Belakang

### Konvensyen Tulen, Definisi Antara Muka Tanpa Makro

Mengikut konvensyen direktori [hpc](https://github.com/i18n-site/hpc), submodul awam di bawah akar diimbas dan sepadan dengan kumpulan laluan; fungsi async awam dalam submodul didedahkan secara langsung sebagai antara muka tanpa memerlukan anotasi makro prosedur pada fungsi perniagaan.

Sebagai contoh, pemetaan direktori adalah seperti berikut:

- pub mod pub_api dalam api/mod.rs didedahkan sebagai modul penghalaan gen::pub_api
- pub async fn signin dalam api/auth.rs didedahkan sebagai antara muka di bawah kumpulan tersebut.

Parameter dikelaskan secara automatik mengikut jenis semasa penghuraian sintaks:

- Primitif dan pemegang rangka kerja, termasuk &Ctx, SetCookie, SetHeader, dan StreamTx, tidak disertakan dalam senarai parameter hadapan.
- Pengekstrak dinyatakan secara seragam melalui Ext, contohnya Ext(user): Ext<AuthUser>; jenis perniagaan menggunakan laluan penuh, contohnya Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, diekstrak secara automatik oleh konteks sisi pelayan.
- Semua parameter yang tinggal dipetakan kepada argumen panggilan hadapan mengikut urutan pengisytiharan, dengan seluruh muatan dihantar sebagai icode.

Contoh fungsi perniagaan:

```rust
use hio_api_core::{Ext, Result, SetCookie, State, StreamTx};
use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub
  pub id: u64,
  pub name: String,
}

#[derive(Encode, Decode)]
pub enum SigninErr {
  BadPassword,
  Locked,
}

// Panggilan unari: abaikan parameter generik kedua apabila tiada jenis ralat tersuai diperlukan.
pub async fn info(id: u64) -> Hasil<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Pengekstrak tersuai dan ralat perniagaan bertipe kuat.
pub async fn profile(
  pengguna: Ext<AuthUser>,
  ip: Ext<hio_srv_mw::Ip>,
) -> Hasil<User, SigninErr> {
  let _ = ip;
  Ok(User {
    id: user.id,
    name: user.name,
  })
}

// Antara muka tulis-kepala: ditanda sebagai benar dalam tulis-kepala yang dijana apabila tandatangan merangkumi SetCookie atau SetHeader
pub async fn signin(
  peranti: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  kuki: SetCookie,
  emel: String,
  kata laluan: String,
) -> Hasil<User, SigninErr> {
  let _ = peranti;
  jika token.as_ref().is_none() {
    // Mengembalikan kod status CAPTCHA dengan muatan cabaran pilihan.
    kembali Ralat(State::Captcha.with(&gen_challenge().await?));
  }
  jika panjang kata laluan < 6 {
    // Ralat perniagaan ditukar secara automatik kepada bingkai ralat bertipe kuat melalui ?.
    Ralat(SigninErr::BadPassword)?;
  }
  kuki.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Tuntutan penstriman sisi pelayan: menghantar entri secara berterusan melalui StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  gesaan: String,
) -> Hasil<()> {
  untuk token dalam run_infer(&gesaan) {
    // Apabila klien terputus, hantar mengembalikan ralat; keluar serta-merta dan lepaskan tugas hulu.
    jika tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Pengekstrak dan Penyimpanan Cache dalam Kelompok

Panggilan serentak dalam kelompok yang sama berkongsi konteks permintaan Ctx. Apabila pengekstrak tersuai melaksanakan Extract, ia disimpan dalam cache oleh TypeId dalam konteks tempatan bebenang dalam kelompok tersebut, mengelakkan beberapa sub-panggilan serentak daripada membuat pertanyaan berulang tentang keadaan log masuk atau pangkalan data.

```rust
gunakan hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

implementasi Extract untuk AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Hasil<Self> {
    let peranti = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // Batalkan panggilan sub semasa secara terus dengan kod status rangka kerja.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Halangan Tulis-Pengepala dan Pelaksanaan Serentak

Pengepala respons HTTP mesti dihantar sebelum cebisan badan pertama; jika tidak, pelayan tidak lagi boleh mengeluarkan Set-Cookie.

Pena penjana kod menghasilkan RpcHandler::writes_head(&self, func_id: u32) -> bool berdasarkan tandatangan fungsi perniagaan; pelayan menukar mod output bergantung pada sama ada kelompok mengandungi panggilan tulis-pengepala:

- Untuk kelompok biasa tanpa antara muka tulis-pengepala, perisian tengah terluar mengosongkan pengepala respons HTTP sejurus selepas menulisnya; panggilan sub dilaksanakan secara serentak dan menulis semula bingkai mengikut urutan penyelesaian.
- Apabila kelompok mengandungi antara muka tulis-pengepala, semua panggilan sub masih dilancarkan secara serentak, tetapi pengosongan pengepala respons HTTP ditangguhkan sehingga setiap panggilan tulis-pengepala selesai; bingkai daripada panggilan biasa yang selesai lebih awal disimpan dalam penimbal memori. Apabila panggilan tulis-pengepala terakhir selesai atau keluar lebih awal, pengepala respons digabungkan dan dihantar serta-merta, penimbal dikosongkan, dan output penstriman langsung disambung semula.

### Penghalaan, Perisian Tengah, dan Permulaan

Penghalaan menggunakan pemasangan generik berasaskan rantai, menyokong kewujudan bersama laluan HTTP biasa dan laluan pemprosesan kelompok; semua laluan dan perisian tengah dimonomorfik pada masa kompilasi tanpa overhed penghantaran dinamik. Lapisan dibalut dari dalam ke luar mengikut urutan pendaftaran; lapisan yang didaftarkan kemudian berada di bahagian luar dan menerima permintaan terlebih dahulu.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Kumpulan awam: pasang perisian tengah Cookie pengecam peranti
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Kumpulan pengesahan: lampirkan perisian tengah bebas secara pilihan sebelum digabungkan ke dalam laluan utama
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Laluan HTTP biasa.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Perisian tengah luaran kongsi.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Kuki peranti rentas asal memerlukan kredential diaktifkan secara eksplisit
        .with_credential(true)
        // Pengepala cubaan semula captcha memerlukan penyenaraian kebenaran eksplisit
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

Server hio_srv:: yang menjadi asasnya menyediakan titik masuk eksplisit pemacu Server::on(core, addr) dan Server::with_listener(listener); apabila ciri h3 diaktifkan, with_alt_svc dan serve_h3(app, h3_cfg) membolehkan penyampaian HTTP/1.1, HTTP/2, dan HTTP/3 pada port yang sama secara serentak, dengan berkongsi penghalaan, perisian tengah, dan penanda penutupan yang sama.

### Perisian Tengah dan Utiliti Permintaan

Diperhalusi daripada [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) dan [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) menjadi perisian tengah dan pengekstrak setempat bebenang. Kuki Peranti disediakan oleh `hio_api_cookie`, perisian tengah HTTP tujuan umum oleh `hio_srv_mw`, dan kredential captcha oleh `hio_api_captcha`:

- CookieI: menggunakan satu kuki i yang nilainya ialah pengecam peranti enam belas bait ditambah tarikh pengeluaran empat aksara tetap; apabila tiada atau tidak betul, bait rawak dijana dan dihantar dalam pengekodan base64url, dengan atribut HttpOnly, Secure, Path=/, Partitioned, dan tempoh luput maksimum empat ratus hari.
- Pembaharuan automatik: apabila tarikh pengeluaran melebihi selang pembaharuan lalai ~12 hari atau jatuh pada masa hadapan, i yang sama dikeluarkan semula dengan tarikh pengeluaran yang dikemas kini; tiada pengepala respons ditulis untuk permintaan dalam selang tersebut. Proksi pinggir menggunakan 22 aksara pertama sebagai kunci penghalaan yang stabil.
- Dasar domain: lalai kepada CookieDomain::AUTO_TLD, yang mengekstrak label akhir sufiks awam daripada Hos permintaan (boleh dilaraskan melalui with_tld_level); CookieDomain::fixed untuk domain tetap yang ditentukan dan CookieDomain::HOST_ONLY untuk mengehadkan skop kepada Hos semasa juga disokong.
- RealIp: pengepala proksi tidak dipercayai secara lalai; selepas memanggil .trusted(), alamat sebenar klien diselesaikan mengikut urutan keutamaan CF-Connecting-IP, X-Real-IP, X-Forwarded-For, dan kembali kepada alamat sambungan rakan sebaya apabila tiada pengepala yang sepadan atau kepercayaan tidak diaktifkan.
- CaptchaToken: membaca kredential captcha base64url daripada pengepala cubaan semula c dan menyuntikannya ke dalam konteks untuk pengesahan API.
- Cors: menyokong CorsOrigin::Any, CorsOrigin::Echo, dan CorsOrigin::Fixed; secara automatik memintas permintaan prapenerbangan OPTIONS dan mengembalikan 204; secara lalai hanya content-type dibenarkan, dan pengepala captcha ditambah melalui allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: mengesahkan had panjang bait badan permintaan pada peringkat middleware dan mengembalikan 413 Payload Too Large apabila had tersebut dilampaui.
- TraceLog: apabila sasaran log Info yang sepadan diaktifkan, ia merekodkan kaedah, laluan, kod status, alamat rakan, dan tempoh mikrosaat bagi setiap permintaan.

## Protokol Wayar dan Kod Status

### Pembingkaian Permintaan dan Respons

Kaedah permintaan ditetapkan kepada PUT; badannya ialah satu CallLi yang dikodkan icode:

- id_li: senarai nombor jujukan panggilan; nombor jujukan adalah unik dalam kelompok yang sama.
- func_li: Senarai ordinal enum fungsi
- arg_li: Senarai muatan bait yang dikodkan icode untuk argumen yang sepadan

Respons mengembalikan HTTP 200, menggunakan pembingkaian berasaskan panjang yang eksplisit dalam HTTP/1.1 Transfer-Encoding: chunked atau aliran DATA HTTP/2 dan HTTP/3; penghuraian tidak bergantung pada sempadan segmentasi lapisan pengangkutan:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Dalam kelompok yang sama, call_id yang berbeza ditulis semula mengikut urutan penyelesaian sebenar; titik akhir penstriman sisi pelayan mengeluarkan beberapa bingkai StreamItem berturut-turut untuk call_id yang sama, diikuti oleh bingkai StreamEnd atau ralat. Apabila call_id ialah 0, ia menandakan ralat pembingkaian peringkat kelompok seperti kegagalan penyahkodan, limpahan kiraan, atau had saiz yang dilampaui.

### Definisi Kod Status

Perwakilan asasnya menggunakan u8 untuk status panggilan individu; rangka kerja ini menempah semantik berikut:

- Ok: Panggilan unari berjaya; muatannya ialah bait icode bagi nilai pulangan
- StreamItem: Satu item data penstriman; muatannya ialah bait icode bagi jenis item tersebut
- StreamEnd: Penstriman selesai seperti biasa; muatannya kosong
- Err: Ralat lapisan perniagaan dikembalikan; muatannya ialah bait icode bagi jenis ralat titik akhir
- Captcha: Pengesahan manusia diperlukan; muatannya ialah data cabaran captcha yang pilihan
- NeedSignin: Belum log masuk atau sesi telah tamat tempoh
- NoPermission: Kebenaran tidak mencukupi
- RateLimit: Had kadar telah dicetuskan
- MissFunc: Ordinal fungsi tidak ditemui atau telah dinyahaktifkan
- ArgsInvalid: kegagalan untuk menyahkod badan permintaan, argumen input, atau pengepala permintaan captcha.
- BatchLimit: Bilangan panggilan atau saiz muatan bagi setiap kelompok telah melebihi had
- Internal: Ralat pelayan dalaman yang tidak dijangka
- MiddlewareErr: Middleware menolak atau gagal dilaksanakan

### Mekanisme Cubaan Semula Captcha

Apabila beberapa sub-panggilan serentak mencetuskan Captcha pada masa yang sama, bahagian hadapan tidak menggabungkan gesaan captcha; sebaliknya, ia memanggil fungsi captcha asinkron yang didaftarkan pengguna secara berasingan untuk setiap call_id, kemudian menghantar semula satu permintaan PUT yang membawa kredensial base64url dalam pengepala permintaan HTTP `c` terus ke pelayan.

## Penjanaan Kod dan Evolusi Berperingkat

### Pengimbasan dan Argumen CLI

Alat CLI menghurai argumen melalui clap_args dan mengimbas modul serta fungsi awam di bawah direktori sumber yang ditentukan:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Argumen kedudukan: laluan ke direktori sumber API Rust (mengandungi mod.rs atau lib.rs).
- --rs: Direktori output untuk enum, ikatan laluan, dan penghantar yang dijana dalam Rust
- --js: Direktori output untuk pengekod bahagian hadapan, fungsi titik akhir, dan pengisytiharan jenis yang dijana
- --runtime: Laluan import untuk masa jalan bahagian hadapan dalam kod yang dijana; lalai kepada ./_.js
- --icode-pkg: Nama pakej import untuk masa jalan asas icode dalam kod yang dijana; lalai kepada @i18n.site/icode.
- --bigint-type: Memetakan alias jenis yang ditentukan kepada pengekod BigInt (u64n atau i64n); menyokong nilai yang dipisahkan koma atau bendera berulang.

### Penjanaan Enum Stabil Berperingkat dan Struktur Argumen

Setiap imbasan terlebih dahulu membaca fail yang telah dijana dan menyelaraskan penomboran mengikut nama penuh fungsi; fungsi baharu menerima nombor urut seterusnya, fungsi yang dipadamkan mengekalkan nombornya sebagai penanda tempat komen yang tidak akan digunakan semula, dan fungsi yang dipulihkan dengan nama yang sama terus menggunakan nombor asalnya, bagi memastikan keserasian protokol merentasi versi semasa pelepasan kelabu dan but semula pantas:

```rust
// JANGAN SUNTING, DIJANA OLEH hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Untuk argumen fungsi perniagaan (tidak termasuk parameter rangka kerja), peraturan berikut terpakai secara automatik:

- Nol argumen perniagaan: hantar muatan kosong secara langsung; tiada struktur dijana.
- Satu argumen perniagaan yang sudah merupakan struktur tersuai: guna semula struktur tersebut secara langsung.
- Parameter input skalar, bekas, atau enum tunggal, serta fungsi berbilang parameter, secara automatik mensintesis struktur input tersembunyi dalam fail yang dijana untuk membawa anotasi susulan metadata icode, memudahkan penambahan parameter pilihan di hujung kemudian tanpa menjejaskan keserasian klien lama.
- Jika fungsi perniagaan menerima argumen sebagai &str atau &[u8], struktur argumen yang dijana secara automatik membawa parameter jangka hayat dan meminjam daripada penimbal permintaan dengan penyahkodan tanpa salinan; parameter Option berturutan di hujung secara automatik dianotasi dengan penanda nilai lalai icode.

### Penjejakan Kebolehcapaian Jenis dan Pengesahan

Pengimbas bermula daripada jenis antara muka akar yang didedahkan oleh setiap laluan dan menjejaki ke bawah melalui argumen, nilai pulangan, item StreamTx, dan ralat perniagaan untuk menjejaki struktur tersuai, enum, dan alias jenis yang dirujuk merentasi modul dan ruang kerja:

- Hanya jenis yang benar-benar boleh dicapai daripada antara muka akan dijana; struktur data persendirian dalaman tidak didedahkan kepada bahagian hadapan.
- Struktur generik dimonomorfikkan mengikut argumen jenis antara muka; alias jenis diselesaikan secara telus.
- Atribut langkau dan lalai tetap pada peringkat medan disegerakkan; jika nilai lalai mengandungi ungkapan kompleks yang tidak dapat dinilai pada bahagian statik, ralat semasa imbasan akan dilaporkan.
- Untuk jenis integer yang memerlukan kejituan penuh enam puluh empat bit, --bigint-type memetakan alias tertentu kepada pengekod BigInt bagi mengelakkan kehilangan kejituan daripada nombor titik apung kejituan berganda pelayar.
- Jika jenis tersuai yang boleh dicapai tidak mempunyai terbitan icode Encode atau Decode, fasa imbasan akan melaporkan ralat dengan laluan fail yang tepat.

### Struktur Artifak JS dan Penyaluran Lurus Komentar

Mengikut gaya kompilasi statik [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), penjanaan kod bahagian hadapan dilaksanakan dalam Rust tulen tanpa bergantung pada masa jalan hos Node atau Bun:

- Struktur dan tupel mengekalkan perwakilan tatasusunan kedudukan yang padat; pada masa kompilasi, pengombinasi asli yang digunakan berulang kali diekstrak ke dalam _e.js dan _d.js yang dikongsi; jenis dengan tandatangan wayar yang sama dieksport semula secara automatik untuk penggunaan semula, membolehkan pembungkusan melakukan penyingkiran pepohon mengikut permintaan.
- Objek pemalar indeks medan dijana selaras dengan setiap struktur, menyokong kedua-dua pemusatan tatasusunan dan akses medan berasaskan nama melalui pemalar indeks, tanpa overhed pembungkusan objek.
- Enum tanpa muatan menjana objek pemalar integer bernama; enum yang membawa muatan menjana kesatuan tupel berdiskriminasi; enum dan struktur ralat perniagaan diikat secara automatik kepada penyahkod ralat bagi panggilan yang sepadan.
- Setiap fail antara muka mengimport primitif panggilan asas daripada ./_.js, mengikat secara automatik ID fungsi, pengekod input, penyahkod output, dan penyahkod ralat.
- Ia juga menjana fail pengisytiharan .d.ts yang lengkap secara segerak, menggunakan tupel bernama TypeScript untuk mengekalkan semua nama medan, jenis pemalar indeks medan, dan definisi varian enum.
- Mengekstrak komen dokumentasi daripada sumber Rust dan secara automatik menyalurkannya kepada fungsi, parameter, struktur, medan, dan varian enum dalam fail .js dan .d.ts yang dijana.

## Ergonomi bahagian hadapan

### Konfigurasi masa jalan

Perpustakaan masa jalan bahagian hadapan ./_.js mengeksport State, StatusError, dan pautan konfigurasi persekitaran berikut:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Tetapkan alamat asas API atau awalan laluan
setBase('/api')

// Pilihan: laraskan had kelompok (lalai: sehingga 64 item dan 256 KiB bagi setiap kelompok).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Daftar logik pop timbul CAPTCHA segerak; setiap pencetus memanggilnya secara berasingan tanpa penggabungan
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Daftar pautan kod status global; nilai pulangan boleh digunakan untuk berhenti melanggan.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Panggilan perniagaan dan pengelompokan automatik

Fungsi bahagian hadapan yang dijana berkelakuan sama seperti fungsi segerak biasa; masa jalan mengekalkan barisan tertunda bagi setiap laluan dan menyokong penghantaran isyarat serta pengepala melalui parameter akhir pilihan:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Panggilan ke laluan yang sama dalam gelung peristiwa yang sama digabungkan secara automatik menjadi satu PUT melalui tugas mikro
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Medan boleh diakses melalui pemusatan atau pemalar indeks struktur, tanpa objek pembalut tambahan
const [uid, name] = user
console.log(uid, name, user[User.name])

// Ralat perniagaan yang bertipe kuat dinyahkod secara automatik dan kemudian dicampakkan
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Kata laluan salah')
  }
}

// Aliran sisi pelayar yang didorong memulangkan AsyncIterable dan menyokong pembatalan aktif melalui AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Peraturan pengelompokan dan penghantaran terus:

- Panggilan unari pada laluan yang sama didaftarkan dalam barisan, dan mikrotugas dijadualkan pada item pertama untuk mengosongkan barisan secara pukal; apabila bilangan item barisan atau bilangan bait terenkod mencapai had, kumpulan dihantar serta-merta.
- Panggilan cubaan semula yang membawa pengepala captcha c, muatan berlebihan yang melebihi ambang bait bagi setiap kelompok tunggal, dan panggilan penstriman sisi pelayan secara automatik memintas baris gilir kelompok dan mengeluarkan permintaan PUT bebas, sekali gus menghalang pembatalan permintaan penstriman di bahagian hadapan daripada secara tidak sengaja menamatkan panggilan pendek dalam kelompok yang sama.

## Cache Sijil Dinamik

Untuk senario TLS dan QUIC berbilang domain, menyediakan kontrak pemuatan sijil dan cache bebas kunci teras tunggal:

- Penyesuaian storan terpisah: hio_cert_trait::CertLoader tidak memerlukan batasan Send, jadi lapisan bawah boleh memegang kumpulan sambungan tempatan bebenang secara langsung; load menerima SNI pilihan (mengembalikan CertScope::Default apabila SNI tiada) dan menyokong skop Exact serta Wildcard.
- Penggabungan dan penyingkiran serentak: hio_cert::CertStore dikongsi melalui Rc setiap teras; pemuatan sejuk serentak untuk domain yang sama digabungkan menjadi satu pengambilan huluan tunggal dengan kawalan masa tamat; menyokong dasar penyingkiran S3-FIFO dan LRU, caching negatif untuk hasil kosong dan ralat, serta pembersihan berkala latar belakang.
- Pembuangan selamat tamat tempoh: apabila sijil tamat tempoh dikesan, ExpiredCert yang mengandungi cap jari SHA-256 sijil daun dihantar kepada CertLoader::remove, sekali gus menghalang pemadaman tidak sengaja terhadap sijil yang baru dikeluarkan semasa pembaharuan serentak.
- Penggunaan semula rentas protokol: CertStore yang sama menjana dan menyimpan konfigurasi pelayan TCP dan QUIC dalam cache melalui resolve_tcp dan resolve_quic mengikut senarai ALPN yang dikonfigurasikan, serta melaksanakan antara muka SniResolve untuk penyepaduan langsung dengan jabat tangan TLS.

## Penutupan lancar dan permulaan semula tanpa gangguan

### Isyarat penutupan dan penyaliran sambungan

Pelayan memantau isyarat gangguan dan penamatan melalui hio_signal::ShutdownFlag (Server::with_shutdown_flag atau antara muka Server::with_ctrl_c):

- Sebaik sahaja isyarat diterima, hentikan serta-merta penerimaan sambungan baharu, bangunkan dan tutup sambungan jangka panjang yang tidak aktif; pada masa yang sama, hantar bingkai GOAWAY kepada sambungan HTTP/2 dan HTTP/3 yang aktif untuk memaklumkan klien supaya berpindah.
- Tunggu sehingga permintaan yang sedang berjalan dan strim aktif selesai secara semula jadi dalam tetingkap drain_timeout, kemudian ambil alih sambungan yang tinggal dengan lancar dan tamatkan proses apabila masa tamat.

### Permulaan Semula Panas Linux dan Penyepaduan systemd

Dengan menyasarkan seni bina gelung peristiwa bebas setiap teras Linux, hio_restart dan hio_quic_dcid bekerjasama untuk mencapai permulaan semula panas tanpa kehilangan paket:

- Pembahagian trafik peringkat kernel dan penghijrahan TCP: setiap teras pekerja mendengar pada port melalui SO_REUSEPORT; pada Linux, KernelRouter mencipta peta dikongsi dan melampirkan BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Apabila instans baharu telah sedia, penjanaan active_gen ditukar untuk menghalakan sambungan baharu ke proses baharu, manakala net.ipv4.tcp_migrate_req menghijrahkan sambungan jabat tangan yang belum diambil oleh accept.
- Penghalaan QUIC berasaskan DCID: pelayan QUIC mengekodkan versi ajaib, nombor penjanaan, dan ID teras pekerja ke dalam pengenal pasti sambungan destinasi DcidRoute. Semasa tetingkap penaiktarafan, program eBPF menghalakan paket jabat tangan kepala panjang ke penjanaan baharu dan paket data kepala pendek yang membawa penjanaan lama kembali ke teras sepadan bagi proses lama, yang bekerjasama dengan mengeluarkan HTTP/3 GOAWAY untuk memandu penghijrahan klien.
- Aliran penyelarasan systemd: unit perkhidmatan menggunakan mod Type=notify; SdNotify melaporkan keadaan Ready, Reloading, dan Stopping kepada systemd, dan menyerahkan deskriptor fail peta BPF melalui soket domain Unix sebelum memaklumkan instans lama untuk menguras sambungan.
- Sandaran mesin pembangunan dan persekitaran terhad: pada macOS atau dalam persekitaran yang tidak mempunyai keistimewaan CAP_BPF / CAP_NET_ADMIN, sistem secara automatik turun taraf kepada penyerahan deskriptor fail mendengar melalui SCM_RIGHTS soket domain Unix (handoff_listener) dan melengkapkan pengurasan sambungan bersama-sama dengan GOAWAY.

## Membina Ruang Kerja Ini

Krate-krate bergantung pada masa jalan melalui keperluan `path` di samping `version` daftar, jadi semakan keluar [hio](https://atomgit.com/net3/hio) mesti diletakkan bersebelahan dengan repositori ini. `cargo publish` membuang laluan dan mengekalkan keperluan versi, jadi susun atur tempatan tidak mengubah keluaran.
