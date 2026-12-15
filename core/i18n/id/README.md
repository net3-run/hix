# hio_api_core

Dibangun di atas runtime inti tunggal hio dan kernel RPC batch streaming dari [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), serta ditumpangkan pada [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Satu permintaan PUT membawa batch pemanggilan yang dikodekan icode. Server mengeksekusi secara bersamaan semua subpemanggilan di inti yang menerima koneksi dan menuliskan hasil ke dalam stream respons berbingkai eksplisit sesuai urutan penyelesaian; pemanggilan individual juga dapat mendorong data secara kontinu. Ketika batch memuat pemanggilan yang menulis header respons, header ditahan hingga pemanggilan penulisan header terakhir selesai, kemudian dikirim bersama.

## Fitur Utama

- Isi permintaan adalah `CallLi`; daftar paralel masing-masing menyediakan nomor urut pemanggilan, ID fungsi, dan argumen input yang dikodekan icode; selama decoding, validasi bahwa panjangnya sesuai, nomor urut pemanggilan tidak nol dan unik, serta jumlah batch dan batas byte dipatuhi; isi permintaan yang melebihi batas ditolak sebelum decoding kolom mengalokasikan memori.
- Stream respons menggunakan bingkai eksplisit dalam isi chunked HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; nomor urut pemanggilan dimulai dari 1, dengan 0 dicadangkan untuk error protokol level batch; parsing tidak bergantung pada batas paket layer transport; bilangan bulat berpanjang variabel menggunakan LEB128 kompak, dan pengkodean non-minimal yang melampaui lebar bilangan bulat atau menggunakan byte berlebih ditolak sebagai error protokol.
- Parsing bingkai meminjam buffer respons secara langsung tanpa menyalin payload, sehingga pemanggil dapat membaca bingkai sesuai urutan kedatangan. Pada kegagalan decoding, kursor pemanggil tidak maju.
- Kode status mencakup sukses, entri streaming, akhir stream, error bisnis, kode verifikasi, tidak terautentikasi, tidak terotorisasi, dibatasi laju, fungsi tidak ditemukan, input tidak valid, batas batch terlampaui, error internal, dan error middleware.
- Model error membedakan status framework dari error bisnis berjenis kuat. Error bisnis dapat dikonversi otomatis dengan `?`; kode status dapat dikembalikan polos atau membawa payload terkodekan. Status yang dikembalikan oleh extractor juga dapat dikonversi ke jenis error bisnis apa pun.
- Panggilan subkonkuren dalam batch yang sama berbagi konteks permintaan. Ekstraktor khusus disimpan dalam cache berdasarkan tipe: ketika beberapa panggilan subkonkuren mengekstrak tipe yang sama secara bersamaan, `from_ctx` hanya dijalankan sekali dan sisanya menunggu untuk menggunakan kembali hasilnya. Kegagalan juga dibagikan; jika tugas ekstraksi dibatalkan, penunggu menerima kesalahan alih-alih tertahan tanpa batas waktu.
- `Ctx::attr` mengekspos atribut permintaan yang dipasang oleh middleware, sehingga implementasi `Extract` eksternal dapat membacanya tanpa perlu kernel mengetahui bidang bisnis apa pun. Cookie perangkat, kode verifikasi, dan IP klien tepercaya disediakan oleh [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha), dan [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) secara berurutan.
- Penghalang penulisan header ditandai pada saat kompilasi berdasarkan tanda tangan: jika batch tidak berisi panggilan penulisan header, header respons dikirim segera. Jika ada, semua panggilan subkonkuren dieksekusi secara bersamaan terlebih dahulu, bingkai hasil dari panggilan biasa ditahan, dan ketika panggilan penulisan header terakhir selesai, header digabungkan dan dirilis dalam satu kali. Penghalang ini diselesaikan oleh `Drop` dari pengirim panggilan, sehingga header tetap dirilis meskipun panggilan penulisan header mengalami panic atau dibatalkan.
- Panggilan ditutup setelah bingkai terminasinya; pengiriman duplikat berikutnya diabaikan.
- Antarmuka streaming sisi server terus mengirimkan entri melalui `StreamTx`; ketika klien memutuskan koneksi dan menutup saluran dasarnya, pengiriman mengembalikan kesalahan segera, memungkinkan tugas bisnis untuk keluar.
- Semua status menggunakan `Rc`, `Cell`, dan `RefCell`; tidak ada kunci lintas inti, operasi atomik, atau future yang dibungkus.

## Penggunaan

Contoh di bawah ini sesuai dengan `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Menunjukkan dispatcher
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, func_id: u32) -> bool {
    func_id == 2
  }

  async fn call(
    &self,
    ctx: Rc<Ctx>,
    func_id: u32,
    _call_id: u32,
    arg: Vec<u8>,
    tx: FrameTx,
  ) {
    match func_id {
      1 => {
        let _ = tx.reply(echo(&arg)).await;
      }
      2 => {
        SetCookie::new(Rc::clone(&ctx)).set_max("sid", "token");
        let _ = tx.ok(&"masuk").await;
      }
      3 => {
        let stream = tx.stream_tx::<u32>();
        for item in [1, 2, 3] {
          if stream.send(&item).await.is_err() {
            return;
          }
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      4 => {
        let _ = tx.reply(profile(&ctx).await).await;
      }
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

// Mengekstrak pengguna yang masuk sekali per batch
struct AuthUser {
  name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Some(name) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

// Menunjukkan kesalahan bisnis
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Fungsi bisnis: `?` meneruskan status ekstraktor ke `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Mengembalikan parameter UTF-8
fn echo(arg: &[u8]) -> Result<String> {
  Ok(from_utf8(arg).unwrap_or_default().to_owned())
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new().put("/rpc", RpcService::new(Api));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

`Extract::from_ctx` mengembalikan `Result` dari crate; `Ctx::extract` mengembalikan `StatusErr`. Kedua konversi ini memungkinkan fungsi bisnis menggunakan `?` untuk meneruskan kesalahan secara langsung, baik mengembalikan `Result<T>` maupun `Result<T, BizErr>`.

## Antarmuka

- `RpcHandler`: `writes_head` dan `call`; kode yang dihasilkan mengimplementasikan dispatch untuk setiap grup fungsi.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; mengimplementasikan `Handler` dan dapat dipasang langsung pada `Router::put` dengan lapisan middleware tambahan yang ditumpuk di atasnya.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` dan `Ext`: kontrak untuk ekstraktor kustom dan tipe pembungkus untuk fungsi bisnis.
- `SetHeader`: menambahkan header respons dan menimpa kode status. `SetCookie`: menambahkan cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, yang mengirimkan frame `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: kode status, pembawa kesalahan, status ekstraktor, dan alias hasil.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, dan `decode_frame_li`: pengodean/pendekodean frame respons, di mana `FrameRef` meminjam buffer sumber tanpa salinan.
- `CallLi` dan `RpcCfg`: batch permintaan dengan batasan jumlah panggilan, panjang, dan ukuran tubuh permintaan mentah.
