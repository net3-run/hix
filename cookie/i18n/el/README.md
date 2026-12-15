[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![άδεια χρήσης](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Αγγλικά](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Απλοποιημένα Κινεζικά](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Το μεσαίο επίπεδο cookie συσκευής και ο εξαγωγέας `DeviceId` για το [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Μια συσκευή αποκτά μια σταθερή τυχαία ταυτότητα ακόμη και χωρίς σύνδεση. Το middleware επιλύει την ταυτότητα πριν από τη δρομολόγηση, την επαναεκδίδει όταν η ημερομηνία έκδοσης υπερβεί το διάστημα ανανέωσης και γράφει το αποτέλεσμα στις ιδιότητες αιτήματος για να το διαβάσει ο εξαγωγέας.

## Βασικά Χαρακτηριστικά

- Χρησιμοποιείται ένα μόνο cookie `i`, με τιμή που αποτελείται από τη base64url χωρίς συμπλήρωση ενός αναγνωριστικού 16 byte ακολουθούμενη από ημερομηνία έκδοσης 3 byte, χωρίς διαχωριστικό. Η τιμή είναι πάντα 26 χαρακτήρες· το προфикσο του αναγνωριστικού παραμένει αμετάβλητο κατά την ανανέωση, επιτρέποντας στα edge proxies να συνδέσουν μια συσκευή με το ίδιο backend.
- Ένα απουσιάζον ή άκυρο αναγνωριστικό αντικαθίσταται με τυχαία byte. Ένα απουσιάζον ή κατεστραμμένο ημερομηνία έκδοσης διατηρεί το αναγνωριστικό και προκαλεί μόνο επανεκδοση· η καταστροφή στην ουρά δεν οδηγεί σε απώλεια της ταυτότητας.
- Το cookie έχει περίοδο ισχύος 400 ημερών με `HttpOnly`, `Secure`, `Path=/` και `Partitioned`. Εντός του διαστήματος ανανέωσης επαναχρησιμοποιείται χωρίς να γράφονται κεφαλίδες απόκρισης.
- Η πολιτική τομέα υποστηρίζει αυτόματικό eTLD+1, έναν επαληθευμένο σταθερό τομέα και μόνο το host.
- Το `DeviceId` υλοποιεί το `hio_api_core::Extract`, διαβάζοντας το αναγνωριστικό και τις σημαίες μέσω του `Ctx::attr`· όταν το middleware δεν είναι εγκατεστημένο, δημιουργείται νέα ταυτότητα και τα cookies που παρέχονται από τον πελάτη δεν είναι αξιόπιστα.

## Χρήση

Το ακόλουθο παράδειγμα αντιστοιχεί στο `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Δειγματικός εκτελεστής
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match ctx.extract::<DeviceId>().await {
      Ok(device) => {
        let _ = tx.ok(&device.as_b64()).await;
      }
      Err(err) => {
        let _ = tx.send_state(err.0, err.1).await;
      }
    }
  }
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new()
      .put("/rpc", RpcService::new(Api))
      .layer(CookieI::new().with_domain(CookieDomain::AUTO_TLD));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

Ο παραγόμενος εκτελεστής μεταβιβάζει την τιμή στη λειτουργία επιχείρησης μέσω του `Ext<DeviceId>`; το `Ext` αποαναφέρεται στον εξαγωγέα:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, και `with_tld_level`; υλοποιεί `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, και `fixed`; επιστρέφει `CookieErr::BadDomain` όταν το όνομα είναι άκυρο.
- `CookieErr`: προκύπτει όταν το όνομα ή ο τομέας είναι άκυροι, ή το αυτόματο eTLD+1 έχει λιγότερες από 2 ετικέτες.
- `DeviceId`: `bin`, `as_b64`, `is_new`, και `is_renew`; υλοποιεί `Extract`.
- `DEVICE_ID_LEN`: το μήκος σε bytes του ακατέργαστου αναγνωριστικού.
