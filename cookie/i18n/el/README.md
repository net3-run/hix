[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Αγγλικά](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Απλοποιημένα Κινεζικά](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Το διαμεσολαβητικό πρόγραμμα Cookie συσκευών και ο ανασυστατής `DeviceId` του [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Ακόμη και χωρίς σύνδεση, μια συσκευή αποκτά σταθερή τυχαία ταυτότητα. Το διαμεσολαβητικό πρόγραμμα αναλύει την ταυτότητα πριν από τη δρομολόγηση, επανέκδιδε όταν η ημερομηνία έκδοσης υπερβαίνει το διάστημα ανανέωσης και γράφει το αποτέλεσμα στα χαρακτηριστικά του αιτήματος για ανάγνωση από τον ανασυστατή.

## Βασικά χαρακτηριστικά

- Χρησιμοποιείται μόνο ένα Cookie `i`, του οποίου η τιμή είναι κωδικοποίηση base64url χωρίς συμπλήρωση δεκαεξάριθμου αναγνωριστικού τεσσάρων byte, ακολουθούμενη από τριών byte ημερομηνία έκδοσης, χωρίς διαχωριστικά. Η τιμή έχει σταθερό μήκος είκοσι εξi χαρακτήρες· το πρόθεμα του αναγνωριστικού παραμένει αμετάβλητο κατά την ανανέωση, ώστε ο διαμεσολαβητής άκρου να ακινητοποιεί μια συσκευή στο ίδιο σύστημα οπισθοδρόμησης.
- Όταν ο αναγνωριστικός απουσιάζει ή είναι άκυρος, αντικαθίσταται με τυχαία byte. Όταν η ημερομηνία έκδοσης απουσιάζει ή είναι κατεστραμμένη, διατηρείται ο αναγνωριστικός και εκτελείται μόνο επανέκδοση· βλάβη στο τέλος δεν οδηγεί σε απώλεια ταυτότητας.
- Το Cookie έχει ισχύ τετρακοσίων ημερών και φέρει `HttpOnly`, `Secure`, `Path=/` και `Partitioned`. Εντός του διαστήματος ανανέωσης, η επαναχρησιμοποίηση δεν γράφει κεφαλαία απόκρισης.
- Η πολιτική τομέα υποστηρίζει αυτόματο κύριο τομέα, επαληθευμένο σταθερό τομέα και μόνο όνομα κεντρικού υπολογιστή.
- Το `DeviceId` υλοποιεί το `hio_api_core::Extract` και διαβάζει τον αναγνωριστικό και τις σημαίες μέσω του `Ctx::attr`· όταν το διαμεσολαβητικό πρόγραμμα δεν είναι εγκατεστημένο, παράγει νέα ταυτότητα και δεν εμπιστεύεται τα Cookie του πελάτη.

## Χρήση

Το παρακάτω παράδειγμα αντιστοιχεί στο `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Παράδειγμα διανομέα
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

Ο δημιουργημένος διανομέας παραδίδει την τιμή στη λειτουργία επιχείρησης μέσω του `Ext<DeviceId>`, το `Ext` αποαναφέρει στον ανασυστατή:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Διεπαφή

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` και `with_tld_level`· υλοποιεί το `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` και `fixed`· όταν το όνομα είναι άκυρο, επιστρέφει `CookieErr::BadDomain`.
- `CookieErr`: άκυρο όνομα ή τομέας, ή ο αριθμός ετικετών του αυτόματου κύριου τομέα είναι μικρότερος του 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` και `is_renew`· υλοποιεί το `Extract`.
- `DEVICE_ID_LEN`: μήκος σε byte του αρχικού αναγνωριστικού.
