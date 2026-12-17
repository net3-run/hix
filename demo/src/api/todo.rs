//! A todo list that exercises the framework end to end.
//!
//! The store is thread-local on purpose: the demo runs one hio core, so every
//! request of a process lands on the same core and the list needs no lock.

use std::{
  cell::{Cell, RefCell},
  time::Duration,
};

use hio_exec::sleep;
use hix::{Ext, Result, SetCookie, StreamTx};

thread_local! {
  /// Items of this core, in insertion order.
  static DB: RefCell<Vec<Todo>> = const { RefCell::new(Vec::new()) };
  /// Next item id.
  static SEQ: Cell<u32> = const { Cell::new(1) };
}

/// One todo item.
///
/// The derive list is what reaches the browser: the generator emits an icode
/// codec, a field-index constant and a TypeScript tuple for it.
#[derive(Clone, Debug, icode::Encode, icode::Decode)]
pub struct Todo {
  /// Stable id assigned on insert.
  pub id: u32,
  /// Title shown by the page.
  pub title: String,
  /// Whether the item is done.
  pub done: bool,
}

/// Business errors of the route.
///
/// `icode::Encode`/`Decode` plus the `Result<T, E>` position are enough for the
/// generator to bind this enum to the error decoder of every call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, icode::Encode, icode::Decode)]
pub enum TodoErr {
  /// The title was empty after trimming.
  EmptyTitle,
  /// No item carries the id.
  NotFound,
}

/// Lists the items in insertion order.
pub async fn list() -> Result<Vec<Todo>> {
  Ok(DB.with(|db| db.borrow().clone()))
}

/// Adds one item and returns it.
pub async fn add(title: String) -> Result<Todo, TodoErr> {
  let title = title.trim().to_owned();
  if title.is_empty() {
    return Err(TodoErr::EmptyTitle.into());
  }
  let id = SEQ.with(|seq| {
    let id = seq.get();
    seq.set(id + 1);
    id
  });
  let item = Todo {
    id,
    title,
    done: false,
  };
  DB.with(|db| db.borrow_mut().push(item.clone()));
  Ok(item)
}

/// Flips the done flag and returns the new value.
pub async fn toggle(id: u32) -> Result<bool, TodoErr> {
  DB.with(|db| {
    let mut db = db.borrow_mut();
    let Some(item) = db.iter_mut().find(|item| item.id == id) else {
      return Err(TodoErr::NotFound.into());
    };
    item.done = !item.done;
    Ok(item.done)
  })
}

/// Removes every item after verifying the click captcha answer in the RPC body.
pub async fn clear(_cap: Ext<hix_captcha::Captcha>) -> Result<u32, TodoErr> {
  Ok(DB.with(|db| db.borrow_mut().drain(..).count() as u32))
}

/// Reports the device cookie and the resolved client address.
///
/// `DeviceId` is filled by the `CookieI` middleware, `Ip` by `RealIp`, so the
/// function body never parses a header.
pub async fn who(device: Ext<hix_cookie::DeviceId>, ip: Ext<hio_srv_mw::Ip>) -> Result<String> {
  Ok(format!("{}|{}", device.as_b64(), ip.get()))
}

/// Stores a session cookie in the response head and greets the caller.
///
/// The `SetCookie` parameter is a write-head parameter: the generator flags the
/// function, and the server holds the response head until every concurrent call
/// of the batch has produced its cookies.
pub async fn login(cookie: SetCookie, name: String) -> Result<String> {
  cookie.set_max("sid", &name);
  Ok(format!("hello, {name}"))
}

/// Pushes `steps` counter values, sleeping `ms` between two of them.
///
/// The browser receives them as an async iterable and can abort the producer
/// with an `AbortSignal`.
pub async fn progress(tx: StreamTx<u32>, steps: u32, ms: u32) -> Result<()> {
  for idx in 0..steps {
    if tx.send(&idx).await.is_err() {
      break;
    }
    sleep(Duration::from_millis(u64::from(ms))).await;
  }
  Ok(())
}

/// Checks an answer without changing the todo list.
pub async fn verify(_cap: Ext<hix_captcha::Captcha>) -> Result<()> {
  Ok(())
}
