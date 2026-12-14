//! Device cookie middleware and the `DeviceId` extractor for `hix`.

mod cookie;

pub use self::cookie::{CookieDomain, CookieErr, CookieI, DEVICE_ID_LEN, DeviceId};
