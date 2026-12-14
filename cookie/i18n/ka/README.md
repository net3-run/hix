[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ინგლისური](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![მარტივი ჩინური](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-ის მოწყობილობის Cookie-ის მდელი და `DeviceId`-ის გამომცემი.

მოწყობილობას შესვლის გარეშეც შეუძლია მდგრადი შემთხვევითი იდენტობის მიღება. მდელი იდენტობას მარშრუტიზაციამდე ანალიზებს; თუ გაცემის თარიღი განახლების პერიოდს აღემატება, მას ხელახლა გააგზავნის და შედეგს მოთხოვნის ატრიბუტებში წერს, რათა გამომცემმა წაიკითხოს.

## ძირითადი მახასიათებლები

- მხოლოდ ერთი `i` Cookie იყენება; მნიშვნელობაა ათბერ ბაიტის იდენტიფიკატორის შეუსრულებელი base64url კოდირება, რომელსაც მოსდევს სამბაიტიანი გაცემის თარიღი, გამყოფის გარეშე. მნიშვნელობა მუდმივად ოცდაექვსნიშნაა; განახლებისას იდენტიფიკატორის პრეფიქსი უცვლელი რჩება, რის საფუძველზეც სათაურის პროქსი ერთ მოწყობილობას ერთსა და იმავე ბექენდთან აკავშირებს.
- თუ იდენტიფიკატორი არ არის მოცემული ან არასწორია, იგი შემთხვევითი ბაიტებით ჩანაცვლდება. თუ გაცემის თარიღი არ არის მოცემული ან დაზიანებულია, იდენტიფიკატორი ინახება და მხოლოდ ხელახლა გაგზავნა იწყება; ბოლო ნაწილის დაზიანება იდენტობას არ კარგავს.
- Cookie-ის მოქმედების ვადა ოთხასი დღეა; მას აქვს `HttpOnly`, `Secure`, `Path=/` და `Partitioned` პარამეტრები. განახლების პერიოდის განმავლობაში მისი ხელახლა გამოყენებისას პასუხის თავსახურში მონაცემები არ იწერება.
- დომენის პოლიტიკა მხარს უჭერს ავტომატურ მთავარ დომენს, შემოწმებულ მყარ დომენსა და მხოლოდ ჰოსტს.
- `DeviceId` ახორციელებს `hio_api_core::Extract`-ს და `Ctx::attr`-ის მეშვეობით კითხულობს იდენტიფიკატორსა და ნიშნულს; თუ მდელი არ არის დაკავშირებული, იგი ახალ იდენტობას ქმნის და კლიენტის Cookie-ს არ ენდობა.

## გამოყენება

ქვემოთ მოცემული მაგალითი შეესაბამება `examples/cookie.rs`-ს.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// დისტრიბუტორის დემო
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

გენერირებული დისტრიბუტორი `Ext<DeviceId>`-ით მნიშვნელობას ბიზნეს-ფუნქციას აწოდებს; `Ext` გამომცემზე იმპლიციტურად გადაიქმნება:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## ინტერფეისები

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` და `with_tld_level`; ახორციელებს `hio_srv::Layer`-ს.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` და `fixed`; თუ სახელი არასწორია, აბრუნებს `CookieErr::BadDomain`-ს.
- `CookieErr`: სახელი ან დომენი არასწორია, ან ავტომატური მთავარი დომენის ლეიტლების რაოდენობა 2-ზე ნაკლებია.
- `DeviceId`: `bin`, `as_b64`, `is_new` და `is_renew`; ახორციელებს `Extract`-ს.
- `DEVICE_ID_LEN`: საწყისი იდენტიფიკატორის ბაიტების რაოდენობა.
