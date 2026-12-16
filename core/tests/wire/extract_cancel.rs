//! Cancellation while a contending extractor registers its waker.

use core::{
  cell::Cell,
  future::{Future, pending},
  pin::{Pin, pin},
  ptr,
  task::{Context, Poll, RawWaker, RawWakerVTable, Waker},
};
use std::rc::Rc;

use hio_srv::Router;
use hio_test_http::run_once;
use hix::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, State};
use hix_test::{rpc_req, sole_frame};

struct Pending;

impl Extract for Pending {
  async fn from_ctx(_: &Ctx) -> Result<Self> {
    pending().await
  }
}

type Owner = Pin<Box<dyn Future<Output = ()>>>;
thread_local! {
  static OWNER: Cell<Option<Owner>> = const { Cell::new(None) };
}

fn cancel_on_clone(data: *const ()) -> RawWaker {
  drop(OWNER.take());
  RawWaker::new(data, &VTABLE)
}

static VTABLE: RawWakerVTable = RawWakerVTable::new(cancel_on_clone, |_| {}, |_| {}, |_| {});

struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _: u32, _: u32, _: Vec<u8>, tx: FrameTx) {
    let owner_ctx = Rc::clone(&ctx);
    let mut owner = Box::pin(async move {
      let _ = owner_ctx.extract::<Pending>().await;
    });
    assert!(
      owner
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
        .is_pending()
    );
    OWNER.set(Some(owner));
    // SAFETY: the static vtable never dereferences data and only accesses thread-local state.
    let waker = unsafe { Waker::from_raw(RawWaker::new(ptr::null(), &VTABLE)) };
    let mut waiter = pin!(ctx.extract::<Pending>());
    let poll = waiter.as_mut().poll(&mut Context::from_waker(&waker));
    let _ = tx
      .send_status(match poll {
        Poll::Ready(Err(err)) => err.0,
        _ => State::Ok,
      })
      .await;
  }
}

#[test]
fn owner_cancelled_during_waiter_registration() {
  let app = Router::new().put("/rpc", RpcService::new(Api));
  let resp = run_once(app, &rpc_req("example.com", &[], &[1]));
  assert_eq!(sole_frame(&resp).state, State::Internal);
}
