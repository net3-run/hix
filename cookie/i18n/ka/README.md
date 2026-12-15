[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![ლიცენზია](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ინგლისური](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![მარტივი ჩინური](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

მოწყობილობის კუკის შუამავალი კოდი და `DeviceId` ექსტრაქტორი [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-ისთვის.

მოწყობილობა იღებს მდგრად შემთხვევით იდენტობას შესვლის გარეშეც. შუამავალი კოდი იდენტობას მარშრუტიზაციამდე აგვარებს, ხელახლა გაცემს მას, როდესაც გამოშვების თარიღი განახლების ინტერვალს გადააჭარბებს, და შედეგს მოთხოვნის ატრიბუტებში წერს, რათა ექსტრაქტორმა წაიკითხოს.

## ძირითადი მახასიათებლები

- გამოიყენება ერთი `i` კუკი, რომლის მნიშვნელობაა 16-ბაიტიანი იდენტიფიკატორის უპადო base64url კოდირება, რომელსაც მოსდევს 3-ბაიტიანი გამოშვების თარიღი, განმარტის გარეშე. მნიშვნელობა ყოველთვის 26 სიმბოლოა; იდენტიფიკატორის პრეფიქსი განახლებისას უცვლელი რჩება, რაც საშუალებას აძლევს საზღვრის პროქსებს მოწყობილობა ერთსა და იმავე ბექენდზე დააბამონ.
- ნაკლული ან არასწორი იდენტიფიკატორი შემთხვევითი ბაიტებით იცვლება. ნაკლული ან დაზიანებული გამოშვების თარიღი იდენტიფიკატორს ინარჩუნებს და მხოლოდ ხელახლა გაცემას იწვევს; ბოლოს დაზიანება იდენტობას არ კარგავს.
- კუკის ვალიდობის პერიოდი 400 დღეა და აქვს `HttpOnly`, `Secure`, `Path=/` და `Partitioned`. განახლების ინტერვალის განმავლობაში ის ხელახლა გამოიყენება პასუხის ჰედერების დაწერის გარეშე.
- დომენის პოლიტიკა მხარს უჭერს ავტომატურ eTLD+1-ს, დადასტურებულ ფიქსირებულ დომენს და მხოლოდ ჰოსტზე მომუშავე რეჟიმს.
- `DeviceId` ისრულებს `hio_api_core::Extract`-ს, იდენტიფიკატორსა და ფლაგებს `Ctx::attr`-ის მეშვეობით წაიკითხავს; როდესაც შუამავალი კოდი არ არის დამონტაჟებული, ახალი იდენტობა შეიქმნება და კლიენტის მიერ მოწოდებული კუკიები ნდობის მინიჭებული არ არის.

## გამოყენება

შემდეგი მაგალითი შეესაბამება `examples/cookie.rs`-ს.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// დემო დისპეტჩერი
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

გენერირებული დისპეტჩერი მნიშვნელობას ბიზნეს-ფუნქციას უგზავნის `Ext<DeviceId>`-ის მეშვეობით; `Ext` დერეფერენსირდება ექსტრაქტორზე:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` და `with_tld_level`; ახორციელებს `hio_srv::Layer`-ს.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` და `fixed`; თუ სახელი არასწორია, აბრუნებს `CookieErr::BadDomain`-ს.
- `CookieErr`: იწვევს შეცდომას, თუ სახელი ან დომენი არასწორია, ან ავტომატური eTLD+1-ს აქვს 2-ზე ნაკლები ლეიბლი.
- `DeviceId`: `bin`, `as_b64`, `is_new` და `is_renew`; ახორციელებს `Extract`-ს.
- `DEVICE_ID_LEN`: საწყისი იდენტიფიკატორის ბაიტების სიგრძე.
