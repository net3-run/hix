//! Route groups of the demo.
//!
//! Every public submodule becomes one route: `todo` is mounted as `PUT /todo`,
//! and every public async function inside it becomes one callable function.

pub mod todo;
