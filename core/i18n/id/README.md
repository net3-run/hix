# hio_api_core

Berdasarkan runtime single-core hio dan kernel RPC batch streaming [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), dibangun di atas [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Satu permintaan PUT membawa satu batch pemanggilan yang dikodekan dengan icode. Sisi server mengeksekusi semua sub-pemanggilan secara konkuren pada core yang menerima koneksi, lalu menulis hasilnya ke aliran respons dengan pembingkaian eksplisit sesuai urutan penyelesaian; satu pemanggilan tunggal juga dapat terus mendorong data. Jika batch berisi pemanggilan untuk menulis header respons, header respons akan ditunggu hingga pemanggilan penulisan header terakhir selesai sebelum dikirim sekaligus.

## Fitur inti

- Badan permintaan berupa `CallLi`, dengan daftar paralel yang masing-masing mencantumkan nomor urut pemanggilan, nomor fungsi, dan parameter masuk yang dikodekan icode. Saat mendekode, diverifikasi bahwa panjangnya konsisten, nomor urut pemanggilan bukan 0 dan tidak berulang, serta jumlah batch dan batas bait terpenuhi; badan permintaan yang melebihi batas akan ditolak sebelum alokasi memori untuk dekode berbasis kolom dilakukan.
- Aliran respons menggunakan pembingkaian eksplisit `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` di dalam chunk HTTP. Nomor urut pemanggilan dimulai dari 1, sedangkan 0 dicadangkan untuk kesalahan protokol tingkat batch; parsing tidak bergantung pada batas pemotongan paket lapisan transmisi; integer panjang variabel menggunakan LEB128 yang ringkas, dan pengodean yang melebihi lebar integer atau menggunakan byte berlebih (bukan representasi terpendek) akan ditolak sebagai kesalahan protokol.
- Parsing bingkai langsung menggunakan buffer respons tanpa menyalin payload, sehingga pemanggil dapat membaca bingkai satu per satu sesuai urutan kedatangannya; jika dekode gagal, kursor pemanggil tidak digeser.
- Kode status mencakup sukses, entri streaming, akhir streaming, kesalahan bisnis, kode verifikasi, belum login, tidak berwenang, pembatasan laju, fungsi tidak ada, kesalahan parameter masuk, batch melebihi batas, kesalahan internal, dan kesalahan middleware.
- Model kesalahan membedakan antara status framework dan kesalahan bisnis bertipe kuat; kesalahan bisnis dapat dikonversi secara otomatis dengan `?`, kode status dapat dikembalikan secara langsung atau membawa payload yang dikodekan, dan status yang dikembalikan oleh ekstraktor juga dapat dikonversi ke jenis kesalahan bisnis apa pun.
- Sub-pemanggilan konkuren dalam batch yang sama berbagi konteks permintaan. Ekstraktor khusus disimpan dalam cache berdasarkan tipe; ketika beberapa sub-pemanggilan secara bersamaan mengekstrak tipe yang sama, `from_ctx` hanya dieksekusi sekali, sementara yang lain menunggu dan menggunakan kembali hasilnya; kegagalan juga digunakan kembali, dan ketika tugas ekstraksi dibatalkan, penunggu menerima kesalahan alih-alih menggantung selamanya.
- `Ctx::attr` mengekspos atribut permintaan yang dipasang middleware, sehingga implementasi `Extract` eksternal dapat membaca atribut tersebut tanpa perlu mengenal field bisnis apa pun. Cookie perangkat, kode verifikasi, dan IP klien tepercaya masing-masing berada di [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha), dan [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Penghalang penulisan header ditandai dengan tanda tangan saat kompilasi: jika batch tidak berisi pemanggilan penulisan header, header respons langsung dikirim; jika berisi pemanggilan penulisan header, semua sub-pemanggilan dieksekusi secara konkuren terlebih dahulu, bingkai hasil dari pemanggilan biasa disimpan sementara, lalu saat pemanggilan penulisan header terakhir selesai, header respons digabungkan dan dikeluarkan sekaligus. Penghalang diselesaikan oleh `Drop` dari pengirim pemanggilan; jika pemanggilan penulisan header mengalami panic atau dibatalkan, header respons tetap dapat dikeluarkan.
- Pemanggilan ditutup setelah bingkai terminasi, dan pengiriman ulang setelahnya diabaikan.
- Antarmuka streaming sisi server terus mengirimkan entri melalui `StreamTx`; ketika pemutusan klien menyebabkan penutupan saluran dasar, pengiriman langsung mengembalikan kesalahan, sehingga tugas bisnis dapat keluar.
- Semua status menggunakan `Rc`, `Cell`, dan `RefCell`, tanpa memperkenalkan kunci lintas-core, operasi atomik, atau future yang di-box.

## Penggunaan

Contoh berikut sesuai dengan `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstrasi dispatcher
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
        let _ = tx.ok(&"signed in").await;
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

// Mengekstrak pengguna yang login sekali per batch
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

// Demonstrasi kesalahan bisnis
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

// Menggemaikan satu parameter UTF-8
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

`Extract::from_ctx` mengembalikan `Result` dari crate, sedangkan `Ctx::extract` mengembalikan `StatusErr`; konversi di kedua tempat ini memungkinkan fungsi bisnis yang mengembalikan `Result<T>` maupun `Result<T, BizErr>` untuk meneruskannya langsung dengan `?`.

## Antarmuka

- `RpcHandler`: `writes_head` dan `call`, diimplementasikan oleh kode yang dihasilkan untuk mendistribusikan setiap kelompok fungsi.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; mengimplementasikan `Handler`, dapat langsung dipasang ke `Router::put`, dan lapisan middleware dapat ditambahkan lebih lanjut.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` dan `Ext`: kontrak untuk ekstraktor khusus dan tipe pembungkus untuk fungsi bisnis.
- `SetHeader`: menambahkan header respons dan menimpa kode status. `SetCookie`: menambahkan Cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, mengirimkan bingkai `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: alias untuk kode status, pembawa kesalahan, status ekstraktor, dan hasil.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, dan `decode_frame_li`: pengodean dan dekode bingkai respons, di mana `FrameRef` meminjam buffer sumber tanpa penyalinan.
- `CallLi` dan `RpcCfg`: batch permintaan serta batas jumlah, panjang, dan badan permintaan asli.
