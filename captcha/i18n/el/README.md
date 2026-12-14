[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Αγγλικά](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Απλοποιημένα κινεζικά](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Εξορύκτης διαπιστευτηρίων επανάληψης CAPTCHA του [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Μετά την επιστροφή της κατάστασης CAPTCHA, το πρόγραμμα περιήγησης τοποθετεί το διαπιστευτήριο επαλήθευσης στην κεφαλίδα `c` και επαναλαμβάνει την κλήση. Ο εξορύκτης αποκωδικοποιεί αυτή την κεφαλίδα σε `CaptchaToken`, χωρίς ο πυρήνας RPC να χρειάζεται να γνωρίζει αυτό το πεδίο επιχείρησης.

## Βασικά χαρακτηριστικά

- Αποκωδικοποιεί την κεφαλίδα `c` ως base64url χωρίς συμπλήρωση, απορρίπτοντας συμπληρώσεις, ξένους χαρακτήρες και μη μηδενικά υπόλοιπα.
- Εάν η κεφαλίδα απουσιάζει, ο εξορισμός επιστρέφει κενό σημάδι· εάν υπάρχει αλλά είναι κενή ή μη έγκυρη, επιστρέφει το `State::ArgsInvalid`, επιτρέποντας τη διάκριση μεταξύ των δύο περιπτώσεων.
- Το `require` επιστρέφει το `State::Captcha` όταν δεν υπάρχουν διαπιστευτήρια· αυτό το σφάλμα κατάστασης μπορεί να μετατραπεί σε οποιοδήποτε αποτέλεσμα επιχείρησης μέσω `?`.
- Το `CAPTCHA_HEADER` παρέχει το όνομα της κεφαλίδας, διευκολύνοντας τη χρήση του `allow_header` στο CORS και στις δοκιμές.

## Χρήση

Τα παρακάτω παραδείγματα αντιστοιχούν στο `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Παράδειγμα διανομέα
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Συνάρτηση επιχείρησης: διαβίβαση διαπιστευτηρίων μέσω `?`
async fn verify(ctx: &Ctx) -> Result<Vec<u8>> {
  let token = ctx.extract::<CaptchaToken>().await?;
  Ok(token.require()?.to_vec())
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

Ο παραγόμενος διανομέας παραδίδει τα διαπιστευτήρια στη συνάρτηση επιχείρησης ως `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Κατά την εγκατάσταση του `hio_srv_mw::Cors`, χρησιμοποιήστε `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` για να επιτρέψετε την κεφαλίδα επανάληψης.

## Διασύνδεση

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` και `require`· υλοποιεί το `Extract`.
- `CAPTCHA_HEADER`: όνομα κεφαλίδας αιτήματος.
