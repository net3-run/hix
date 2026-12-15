[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![άδεια](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Αγγλικά](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Απλουστευμένα Κινεζικά](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Ο εξαγωγέας διαπιστευτηρίων επαναλήψης captcha για το [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Όταν μια κλήση επιστρέψει κατάσταση captcha, το πρόγραμμα περιήγησης επιχειρεί ξανά με το διαπιστευτήριο επαλήθευσης στην κεφαλίδα `c`. Ο εξαγωγέας αποκωδικοποιεί αυτή την κεφαλίδα σε ένα `CaptchaToken`, ώστε ο πυρήνας RPC να μην χρειάζεται να γνωρίζει αυτόν τον επιχειρησιακό τομέα.

## Βασικά Χαρακτηριστικά

- Αποκωδ
- Όταν η κεφαλίδα λείπει, η εξαγωγή επιστρέφει σήμα none· όταν η κεφαλίδα υπάρχει αλλά είναι κενή ή κακοδιαμορφωμένη, επιστρέφει `State::ArgsInvalid` — οι δύο περιπτώσεις διακρίνονται.
- Το `require` επιστρέφει `State::Captcha` όταν δεν υπάρχει πιστοποιητικό· αυτό το σφάλμα κατάστασης μπορεί να μετατραπεί σε οποιοδήποτε αποτέλεσμα επιχείρησης μέσω `?`.
- Το `CAPTCHA_HEADER` παρέχει το όνομα της κεφαλίδας για χρήση με το CORS `allow_header` και σε δοκιμές.

## Χρήση

Τα παρακάτω παραδείγματα αντιστοιχούν στο αρχείο `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Αποστολέας επίδειξης
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Συνάρτηση επιχείρησης: μεταβίβαση του πιστοποιητικού μέσω `?`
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

Ο παραγόμενος αποστολέας παρέχει το πιστοποιητικό στη συνάρτηση επιχείρησης μέσω `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Κατά την εγκατάσταση του `hio_srv_mw::Cors`, χρησιμοποιήστε το `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` για να επιτρέψετε την κεφαλίδα αιτήματος επανεκκίνησης.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` και `require`· υλοποιεί το `Extract`.
- `CAPTCHA_HEADER`: το όνομα της κεφαλίδας αιτήματος.
