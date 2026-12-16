//! Single-core request context, response-header handles and extractor cache.

use core::{
  any::{Any, TypeId},
  cell::{Cell, RefCell},
  future::Future,
  net::IpAddr,
  ops::Deref,
  pin::pin,
  result::Result as CoreResult,
};
use std::{borrow::Cow, rc::Rc};

use hio_http_base::{
  cookie::{ERR_NAME, ERR_VALUE, MAX_AGE_SEC, value_ok},
  grammar::is_token,
  vocab::{Method, StatusCode},
};
use hio_srv::{AttrValue, Ctx as SrvCtx, HeaderLi, PeerAddr, RequestHead, Version};
use hio_sync::Notify;
use ihash::{HashMap, HashMapExt};

use crate::{
  call::{CallExtra, ExtraKind},
  error::{Result, StatusErr},
  state::State,
};

/// Only a contended extraction needs a waiter list.
enum ExtEntry {
  Pending(Option<Rc<Notify>>),
  Ready(Rc<dyn Any>),
  Err(StatusErr),
}

/// Publishes a terminal result even if the owning future is cancelled.
struct ExtGuard<'a> {
  ctx: &'a Ctx,
  id: TypeId,
  result: Option<ExtEntry>,
}

impl Drop for ExtGuard<'_> {
  fn drop(&mut self) {
    let result = self
      .result
      .take()
      .unwrap_or_else(|| ExtEntry::Err(State::Internal.into()));
    // Release the map borrow before waking a potentially reentrant waiter.
    let prev = self.ctx.ext.borrow_mut().insert(self.id, result);
    if let Some(ExtEntry::Pending(Some(notify))) = prev {
      notify.notify_waiter_li();
    }
  }
}

/// Request context shared by every call of one batch.
///
/// The context never crosses a core: it holds plain `Rc`, `Cell` and
/// `RefCell` state only.
pub struct Ctx {
  /// Server request metadata (peer, parsed head, body and middleware attributes).
  srv: SrvCtx<()>,
  /// Validated extensions in wire order, including unrecognized nonzero tags.
  pub extra_li: Vec<Rc<CallExtra>>,
  /// Response fields appended by write-head handlers.
  header_li: RefCell<HeaderLi>,
  /// Response status override.
  status: Cell<Option<StatusCode>>,
  /// Extractor state keyed by type.
  ext: RefCell<HashMap<TypeId, ExtEntry>>,
}

impl Ctx {
  /// Builds the batch context from the server request context.
  pub(crate) fn from_srv<S>(srv: SrvCtx<S>, extra_li: Vec<CallExtra>) -> Self {
    Self {
      srv: srv.into_without_state(),
      extra_li: extra_li.into_iter().map(Rc::new).collect(),
      header_li: RefCell::new(HeaderLi::new()),
      status: Cell::new(None),
      ext: RefCell::new(HashMap::new()),
    }
  }

  /// Borrows an extension so extractors can share its bytes without copying.
  #[inline]
  pub fn extra(&self, kind: ExtraKind) -> Option<&Rc<CallExtra>> {
    self.extra_li.iter().find(|extra| extra.kind == kind as u8)
  }

  /// Connected peer.
  #[inline]
  pub const fn peer(&self) -> PeerAddr {
    self.srv.peer()
  }

  /// Peer IP address of the connection.
  #[inline]
  pub const fn ip(&self) -> IpAddr {
    self.srv.peer().ip()
  }

  /// First attribute named `key`, if a mounted middleware attached one.
  #[inline]
  pub fn attr(&self, key: &str) -> Option<&AttrValue> {
    self.srv.attr(key)
  }

  /// Borrows a typed handle installed by middleware on the server context.
  #[inline]
  pub fn shared<T: 'static>(&self) -> Option<&T> {
    self.srv.shared()
  }

  /// Request attributes attached by middleware before the router.
  #[inline]
  pub fn attr_li(&self) -> impl Iterator<Item = (&'static str, &AttrValue)> {
    self.srv.attr_li()
  }

  /// Parsed method.
  #[inline]
  pub const fn method(&self) -> Method {
    self.srv.method()
  }

  /// Method token as it appeared on the wire.
  #[inline]
  pub fn method_str(&self) -> &str {
    self.srv.method_str()
  }

  /// Protocol version.
  #[inline]
  pub const fn version(&self) -> Version {
    self.srv.version()
  }

  /// Request path.
  #[inline]
  pub fn path(&self) -> &str {
    self.srv.path()
  }

  /// Full request target, query string included.
  #[inline]
  pub fn target(&self) -> &str {
    self.srv.target()
  }

  /// Query string without the leading `?`.
  #[inline]
  pub fn query(&self) -> &str {
    self.srv.query()
  }

  /// Parsed head.
  #[inline]
  pub const fn head(&self) -> &RequestHead {
    self.srv.head()
  }

  /// Collected request body.
  #[inline]
  pub fn body(&self) -> &[u8] {
    self.srv.body()
  }

  /// First value of the field named `name`, compared case-insensitively.
  #[inline]
  pub fn header(&self, name: &str) -> Option<&str> {
    self.srv.header(name)
  }

  /// Appends one response field.
  ///
  /// The field reaches the wire only when the call is marked by
  /// [`crate::FuncMeta::writes_head`] and sets the field before its first frame.
  /// A batch without a write-head call sends its head before any call starts.
  fn add_header(&self, name: impl Into<Cow<'static, str>>, val: impl Into<Cow<'static, str>>) {
    self.header_li.borrow_mut().push((name.into(), val.into()));
  }

  /// Overrides the response status.
  ///
  /// The same write-head rule as [`Ctx::add_header`] applies.
  #[inline]
  fn set_status(&self, status: StatusCode) {
    self.status.set(Some(status));
  }

  /// Extracts one value, computing it once per batch.
  ///
  /// The first task that asks for `T` runs [`Extract::from_ctx`]; concurrent
  /// tasks wait on the same slot and reuse its result or error. The returned
  /// [`StatusErr`] converts into [`crate::ApiErr`] for every business error
  /// type, so a business function can forward it with `?` from either
  /// [`Result<T>`] or [`Result<T, BizErr>`].
  pub async fn extract<T: Extract>(&self) -> CoreResult<Rc<T>, StatusErr> {
    let id = TypeId::of::<T>();
    loop {
      let notify = {
        let mut ext = self.ext.borrow_mut();
        match ext.get_mut(&id) {
          Some(ExtEntry::Ready(val)) => {
            return Ok(
              Rc::clone(val)
                .downcast::<T>()
                .expect("extractor keyed by TypeId"),
            );
          }
          Some(ExtEntry::Err(err)) => return Err(err.clone()),
          Some(ExtEntry::Pending(wait)) => Rc::clone(wait.get_or_insert_with(Rc::default)),
          None => {
            ext.insert(id, ExtEntry::Pending(None));
            break;
          }
        }
      };
      // Waker::clone may cancel the owner. Link before polling so its
      // broadcast cannot pass an unregistered waiter.
      let mut waiter = pin!(notify.notified());
      waiter.as_mut().enable();
      waiter.await;
    }
    let mut guard = ExtGuard {
      ctx: self,
      id,
      result: None,
    };
    let result = T::from_ctx(self)
      .await
      .map(Rc::new)
      .map_err(StatusErr::from);
    guard.result = Some(match &result {
      Ok(val) => ExtEntry::Ready(val.clone()),
      Err(err) => ExtEntry::Err(err.clone()),
    });
    result
  }

  /// Moves the response fields accumulated so far out of the context.
  pub(crate) fn take_header_li(&self) -> HeaderLi {
    self.header_li.take()
  }

  /// Response status override accumulated so far.
  pub(crate) fn status_override(&self) -> Option<StatusCode> {
    self.status.get()
  }
}

/// Value a request context can extract once per batch.
pub trait Extract: Sized + 'static {
  /// Computes the value from the request context.
  ///
  /// An extractor must not request itself, directly or through another
  /// extractor, because the owning call would then wait on its own slot; a
  /// cycle between two extractors deadlocks the same way.
  fn from_ctx(ctx: &Ctx) -> impl Future<Output = Result<Self>>;
}

/// Extracted value handed to a business function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ext<T>(pub Rc<T>);

impl<T> Deref for Ext<T> {
  type Target = T;

  #[inline]
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

/// Handle that appends response headers.
pub struct SetHeader {
  /// Request context of the batch.
  ctx: Rc<Ctx>,
}

impl SetHeader {
  /// Wraps a request context.
  #[inline]
  pub const fn new(ctx: Rc<Ctx>) -> Self {
    Self { ctx }
  }

  /// Appends one header field.
  #[inline]
  pub fn set(&self, name: impl Into<Cow<'static, str>>, val: impl Into<Cow<'static, str>>) {
    self.ctx.add_header(name, val);
  }

  /// Overrides the response status.
  #[inline]
  pub fn status(&self, status: StatusCode) {
    self.ctx.set_status(status);
  }
}

/// Handle that appends `Set-Cookie` fields.
pub struct SetCookie {
  /// Request context of the batch.
  ctx: Rc<Ctx>,
}

impl SetCookie {
  /// Wraps a request context.
  #[inline]
  pub const fn new(ctx: Rc<Ctx>) -> Self {
    Self { ctx }
  }

  /// Appends one raw cookie value.
  #[inline]
  pub fn raw(&self, val: impl Into<Cow<'static, str>>) {
    self.ctx.add_header("set-cookie", val);
  }

  /// Sets one session cookie for the current path.
  ///
  /// `name` must be an RFC 7230 token and `val` must not contain control bytes
  /// or `;`; either would break the field or inject another attribute. Debug
  /// builds assert this.
  pub fn set(&self, name: &str, val: &str) {
    debug_assert!(is_token(name.as_bytes()), "{ERR_NAME}");
    debug_assert!(value_ok(val), "{ERR_VALUE}");
    self.raw(format!("{name}={val}; Path=/"));
  }

  /// Sets one long-lived secure cookie.
  ///
  /// `name` must be an RFC 7230 token and `val` must not contain control bytes
  /// or `;`; debug builds assert this.
  pub fn set_max(&self, name: &str, val: &str) {
    debug_assert!(is_token(name.as_bytes()), "{ERR_NAME}");
    debug_assert!(value_ok(val), "{ERR_VALUE}");
    self.raw(format!(
      "{name}={val}; Max-Age={MAX_AGE_SEC}; Path=/; HttpOnly; Secure; SameSite=Lax; Partitioned"
    ));
  }

  /// Deletes one cookie.
  ///
  /// `name` must be an RFC 7230 token; debug builds assert this.
  pub fn remove(&self, name: &str) {
    debug_assert!(is_token(name.as_bytes()), "{ERR_NAME}");
    self.raw(format!("{name}=; Max-Age=0; Path=/"));
  }
}
