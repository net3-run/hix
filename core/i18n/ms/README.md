# hio_api_core

Dibina berasaskan masa jalan teras tunggal hio dan kernel RPC kelompok penstriman daripada [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), di atas [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Satu permintaan PUT membawa satu kelompok panggilan yang dikodkan icode. Pelayan melaksanakan semua subpanggilan secara serentak pada teras yang menerima sambungan dan menulis hasil ke dalam aliran respons berbingkai eksplisit mengikut urutan penyelesaian; panggilan individu juga boleh menolak data secara berterusan. Apabila kelompok tersebut mengandungi panggilan yang menulis pengepala respons, pengepala ditahan sehingga panggilan terakhir yang menulis pengepala selesai, kemudian dihantar bersama-sama.

## Ciri-ciri Utama

- Badan permintaan ialah `CallLi`; senarai selari masing-masing menyediakan nombor urutan panggilan, ID fungsi, dan argumen input yang dikodkan icode; semasa penyahkodan, sahkan bahawa panjangnya sepadan, nombor urutan panggilan bukan sifar dan unik, serta had bilangan kelompok dan had bait dipatuhi; badan permintaan yang melebihi had akan ditolak sebelum penyahkodan berkolom memperuntukkan memori.
- Aliran respons menggunakan pembingkaian eksplisit dalam badan terbahagi HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; nombor urutan panggilan bermula dari 1, dengan 0 dikhaskan untuk ralat protokol peringkat kelompok; penghuraian tidak bergantung pada sempadan paket lapisan pengangkutan; integer panjang berubah-ubah menggunakan LEB128 padat, dan pengekodan bukan minimum yang melebihi lebar integer atau menggunakan bait berlebihan akan ditolak sebagai ralat protokol.
- Penghuraian bingkai meminjam penimbal respons secara terus tanpa menyalin muatan, membolehkan pemanggil membaca bingkai mengikut urutan ketibaan. Apabila penyahkodan gagal, kursor pemanggil tidak dimajukan.
- Kod status merangkumi kejayaan, kemasukan penstriman, akhir penstriman, ralat perniagaan, kod pengesahan, tidak disahkan, tidak dibenarkan, dihadkan kadar, fungsi tidak ditemui, input tidak sah, had kelompok melebihi, ralat dalaman, dan ralat perisian tengah.
- Model ralat membezakan status rangka kerja daripada ralat perniagaan yang bertipe kuat. Ralat perniagaan boleh ditukar secara automatik dengan `?`; kod status boleh dikembalikan secara telanjang atau membawa muatan yang dikodkan. Status yang dikembalikan oleh pengekstrak juga boleh ditukar kepada sebarang jenis ralat perniagaan.
- Panggilan sub serentak dalam kelompok yang sama berkongsi konteks permintaan. Pengekstrak tersuai disimpan mengikut jenis: apabila beberapa panggilan sub mengekstrak jenis yang sama secara serentak, `from_ctx` hanya dijalankan sekali dan yang lain menunggu untuk menggunakan semula hasilnya. Kegagalan juga dikongsi; jika tugas pengekstrakan dibatalkan, penunggu akan menerima ralat dan tidak akan tergantung tanpa had.
- `Ctx::attr` mendedahkan atribut permintaan yang dipasang oleh perisian tengah, membolehkan pelaksanaan `Extract` luaran membacanya tanpa kernel perlu mengetahui sebarang medan perniagaan. Kuki peranti, kod pengesahan, dan IP klien dipercayai disediakan oleh [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha), dan [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) masing-masing.
- Halangan penulisan pengepala ditandakan semasa kompilasi melalui tandatangan: jika kelompok tidak mengandungi panggilan penulisan pengepala, pengepala respons dihantar serta-merta. Jika ada, semua panggilan sub dilaksanakan secara serentak terlebih dahulu, bingkai hasil daripada panggilan biasa ditahan, dan apabila panggilan penulisan pengepala terakhir selesai, pengepala digabungkan dan dikeluarkan sekali gus. Halangan diselesaikan melalui `Drop` penghantar panggilan, jadi pengepala tetap dikeluarkan walaupun panggilan penulisan pengepala mengalami panik atau dibatalkan.
- Panggilan ditutup selepas bingkai penamatnya; penghantaran pendua yang berikutnya diabaikan.
- Antara muka penstriman sisi pelayan menghantar entri secara berterusan melalui `StreamTx`; apabila klien memutuskan sambungan dan menutup saluran asas, penghantaran akan segera mengembalikan ralat, membolehkan tugas perniagaan keluar.
- Semua keadaan menggunakan `Rc`, `Cell`, dan `RefCell`; tiada kunci merentas teras, operasi atomik, atau futures yang dibungkus diperkenalkan.

## Penggunaan

Contoh di bawah sepadan dengan `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Menunjukkan penghantar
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

// Mengekstrak pengguna yang log masuk sekali bagi setiap kelompok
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

// Menunjukkan ralat perniagaan
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Fungsi perniagaan: `?` menyebarkan status pengekstrak kepada `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Membalas parameter UTF-8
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

`Extract::from_ctx` mengembalikan `Result` daripada crate; `Ctx::extract` mengembalikan `StatusErr`. Kedua-dua penukaran ini membolehkan fungsi perniagaan menggunakan `?` untuk menyebarkan ralat secara langsung, sama ada ia mengembalikan `Result<T>` atau `Result<T, BizErr>`.

## Antara Muka

- `RpcHandler`: `writes_head` dan `call`; kod yang dijana melaksanakan penghantaran untuk setiap kumpulan fungsi.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; melaksanakan `Handler` dan boleh dipasang secara langsung pada `Router::put` dengan lapisan perantara tambahan yang ditindan di atas.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` dan `Ext`: kontrak untuk pengekstrak tersuai dan jenis pembungkus untuk fungsi perniagaan.
- `SetHeader`: menambah pengepala respons dan mengatasi kod status. `SetCookie`: menambah kuki.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, yang menghantar bingkai `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: kod status, pembawa ralat, status pengekstrak, dan alias hasil.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, dan `decode_frame_li`: pengekodan/penyahkodan bingkai respons, di mana `FrameRef` meminjam penimbal sumber tanpa salinan.
- `CallLi` dan `RpcCfg`: kelompok permintaan dengan had pada bilangan panggilan, panjang, dan saiz badan permintaan mentah.
