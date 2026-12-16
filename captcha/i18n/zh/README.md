[![crates.io](https://img.shields.io/crates/v/hix_captcha.svg)](https://crates.io/crates/hix_captcha) [![docs.rs](https://img.shields.io/docsrs/hix_captcha)](https://docs.rs/crate/hix_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![英语](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hix/blob/main/captcha/README.md) [![简体中文](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hix/blob/main/captcha/i18n/zh/README.md)

# hix_captcha

验证码答案与原调用一起放入 [hix](https://crates.io/crates/hix) 的二进制请求体。点击验证需要挂载 `CaptchaLayer`，它提供 `POST /captcha` 取题和 `Ext<Captcha>` 答案校验。

## 接入

```rust
use hix::{Ext, Result};
use hix_captcha::Captcha;

pub async fn clear(_captcha: Ext<Captcha>) -> Result<()> {
  Ok(())
}
```

前端通过 `submit(answer)` 提交答案字节。运行时自动写入 `extra_li` 的 `ExtraKind::CaptchaAnswer` 扩展，固定编号为 `1`。同一请求可以携带其他类型的扩展。

- 普通请求的扩展列表默认为空。需要验证时，客户端只重试原来的一个调用。无需为验证码添加跨域请求头。
- 未答题、答案无法解码、答错或过期时，`Ext<Captcha>` 返回 `State::Captcha` 和新题目。正确答案只能使用一次。
- 重复类型、类型为零、空验证码答案或多个调用共用答案时，服务端返回 `State::ArgsInvalid`。
- 需要自行校验时使用 `Ext<CaptchaToken>`。用 `as_ref()` 获取可选字节，或用 `require()?` 在缺失时返回 `State::Captcha`。取到字节并不表示校验通过。

完整接入见 [demo](https://atomgit.com/net3/hix/blob/main/demo/README.md)，自定义提取器示例见 [captcha.rs](https://atomgit.com/net3/hix/blob/main/captcha/examples/captcha.rs)。
