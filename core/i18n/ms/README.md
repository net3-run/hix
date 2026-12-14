# hio_api_core

Kernel RPC pemprosesan berkelompok penstriman yang dibina atas masa jalan teras tunggal hio dan [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), di atas [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Satu permintaan PUT membawa satu kelompok panggilan yang dikodkan dengan icode. Pelayan melaksanakan semua subpanggilan secara serentak pada teras yang menerima sambungan, dan menulis hasil mengikut urutan penyelesaian ke dalam aliran respons yang dibingkai secara eksplisit; satu panggilan tunggal juga boleh terus menolak data. Apabila kelompok mengandungi panggilan yang menulis pengepala respons, pengepala respons akan menunggu sehingga panggilan penulisan pengepala terakhir selesai sebelum dihantar secara serentak.

## Ciri-ciri utama

- Badan permintaan ialah `CallLi`; senarai selari masing-masing memberikan nombor urutan panggilan, nombor fungsi dan parameter masuk yang dikodkan dengan icode. Semasa penyahkodan, panjang disemak mestilah sama, nombor urutan panggilan tidak boleh 0 dan tidak berulang, serta had bilangan kelompok dan bait dipatuhi; badan permintaan yang melebihi had akan ditolak sebelum peruntukan memori untuk penyahkodan lajur.
- Aliran respons dalam isi blok HTTP menggunakan bingkai eksplisit `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; nombor urutan panggilan bermula dari 1, manakala 0 dikhaskan untuk ralat protokol peringkat kelompok; penghuraian tidak bergantung pada sempadan pembahagian paket lapisan penghantaran; integer panjang berubah menggunakan LEB128 padat, manakala pengekodan yang melebihi lebar integer atau menggunakan bait berlebihan dan bukan bentuk minimum akan ditolak sebagai ralat protokol.
- Penghuraian bingkai terus menggunakan penimbal respons tanpa menyalin muatan, membolehkan pemanggil membaca bingkai satu persatu mengikut urutan ketibaan; jika penyahkodan gagal, penunjuk pemanggil tidak dialihkan.
- Kod status merangkumi kejayaan, entri penstriman, akhir penstriman, ralat perniagaan, kod pengesahan, tidak log masuk, tiada kebenaran, pengehadan kadar, fungsi tidak wujud, ralat parameter masuk, kelompok melebihi had, ralat dalaman dan ralat perisian antara.
- Model ralat membezakan antara status rangka kerja dan ralat perniagaan bertipe kuat; ralat perniagaan boleh ditukar secara automatik dengan `?`, manakala kod status boleh dikembalikan secara terus atau membawa muatan yang dikodkan; status yang dikembalikan oleh pengekstrak juga boleh ditukar kepada sebarang jenis ralat perniagaan.
- Subpanggilan serentak dalam kelompok yang sama berkongsi konteks permintaan. Pengekstrak tersuai dilesat mengikut jenis; apabila beberapa subpanggilan mengekstrak jenis yang sama secara serentak, `from_ctx` hanya dilaksanakan sekali, manakala yang lain menunggu dan menggunakan semula hasilnya; kegagalan juga digunakan semula, dan apabila tugasan pengekstrakan dibatalkan, pihak yang menunggu menerima ralat dan tidak tergantung selama-lamanya.
- `Ctx::attr` mendedahkan atribut permintaan yang dipasang oleh perisian antara, membolehkan pelaksanaan `Extract` luaran membaca atribut tersebut tanpa kernel perlu mengenali sebarang medan perniagaan. Kuki peranti, kod pengesahan dan IP klien yang dipercayai masing-masing berada dalam [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) dan [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Halangan penulisan pengepala ditandakan mengikut tandatangan masa kompilasi: jika kelompok tidak mengandungi panggilan penulisan pengepala, pengepala respons dihantar serta-merta; jika mengandungi, semua subpanggilan dilaksanakan secara serentak terlebih dahulu, bingkai hasil bagi panggilan biasa disimpan sementara, dan pengepala respons digabungkan serta dikeluarkan sekali gus apabila panggilan penulisan pengepala terakhir selesai. Halangan diselesaikan oleh `Drop` penghantar panggilan; jika panggilan penulisan pengepala mengalami panic atau dibatalkan, pengepala respons masih dapat dikeluarkan.
- Panggilan ditutup selepas bingkai penamatan; penghantaran berulang selepas itu akan diabaikan.
- Antara muka penstriman pelayan menghantar entri secara berterusan melalui `StreamTx`; apabila pemutusan klien menyebabkan saluran asas ditutup, penghantaran segera mengembalikan ralat, membolehkan tugasan perniagaan keluar.
- Semua status menggunakan `Rc`, `Cell` dan `RefCell`, tanpa memperkenalkan kunci rentas teras, operasi atomik atau future yang dibungkus.

## Penggunaan

Contoh berikut sepadan dengan `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Demonstrasi pengagih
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

// Mengekstrak pengguna log masuk sekali bagi setiap kelompok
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

// Demonstrasi ralat perniagaan
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Fungsi perniagaan: `?` memajukan status pengekstrak ke `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Memantulkan satu parameter UTF-8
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

`Extract::from_ctx` mengembalikan `Result` crate, manakala `Ctx::extract` mengembalikan `StatusErr`; kedua-dua penukaran ini membolehkan fungsi perniagaan, sama ada mengembalikan `Result<T>` atau `Result<T, BizErr>`, menggunakan `?` untuk memajukan ralat secara terus.

## Antara muka

- `RpcHandler`: `writes_head` dan `call`, dengan penghantaran bagi setiap set fungsi dilaksanakan oleh kod yang dijana.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; melaksanakan `Handler`, boleh dipasang terus pada `Router::put`, dan lapisan perisian antara boleh terus ditambah.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` dan `Ext`: kontrak untuk pengekstrak tersuai dan jenis pembungkus untuk fungsi perniagaan.
- `SetHeader`: menambah pengepala respons dan mengatasi kod status. `SetCookie`: menambah kuki.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, menghantar bingkai `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: kod status, pembawa ralat, status pengekstrak dan alias hasil.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` dan `decode_frame_li`: pengekodan dan penyahkodan bingkai respons, dengan `FrameRef` meminjam penimbal sumber tanpa salinan.
- `CallLi` dan `RpcCfg`: kelompok permintaan serta had bilangan, panjang dan badan permintaan asal.
