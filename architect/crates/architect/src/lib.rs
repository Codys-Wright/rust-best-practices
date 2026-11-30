//! Services as native traits, zero-cost by default.
//!
//! Put [`#[service]`](macro@service) on a trait whose methods take `&self`,
//! sync or `async fn`:
//!
//! ```
//! #[architect::service]
//! pub trait Library {
//!     async fn title(&self, id: u64) -> Option<String>;
//!     fn len(&self) -> usize;
//! }
//! ```
//!
//! and you get:
//!
//! - **`Library`**, the native trait. Each `async fn` becomes
//!   `fn title(&self, id: u64) -> impl Future<Output = Option<String>> + Send`.
//!   Generic code (`impl Library`, `T: Library`) is statically dispatched and
//!   allocates nothing. Implementations write plain `async fn`; they need no
//!   macro.
//! - **`DynLibrary`**, a `dyn`-compatible twin, implemented for every
//!   `Library`. Its async methods return a [`BoxFuture`] (one allocation per
//!   call); its sync methods are plain vtable calls (no allocation).
//! - **`LibraryRef`** = `Arc<dyn DynLibrary>`, the handle to hold where you
//!   want compile isolation: a crate holding it never recompiles when the
//!   implementation changes.
//! - **`Library` for `Arc<T>`, `Box<T>`, `&T` and `dyn DynLibrary`**, so the
//!   handle is itself a `Library`. One generic function takes a concrete
//!   implementation (zero-cost) or a `LibraryRef` (boxed) alike.
//!
//! `#[service(local)]` drops the `Send` and `Sync` bounds, for single-threaded
//! code and wasm.
//!
//! ## What a service can't be
//!
//! Anything that couldn't be called through `dyn`, or couldn't stay
//! zero-cost, is rejected with a message saying why:
//!
//! ```compile_fail
//! #[architect::service]
//! pub trait Store {
//!     // error: service methods can't be generic
//!     async fn get<T>(&self, key: T) -> Option<String>;
//! }
//! ```
//!
//! ```compile_fail
//! #[architect::service]
//! pub trait Store {
//!     // error: service methods take `&self`
//!     async fn clear(&mut self);
//! }
//! ```
//!
//! ```compile_fail
//! #[architect::service]
//! pub trait Store {
//!     // error: a service trait holds only methods
//!     type Key;
//! }
//! ```
//!
//! ```compile_fail
//! # pub trait Library: Send + Sync {}
//! #[architect::service]
//! pub trait Counter {
//!     async fn bump(&self) -> u32;
//! }
//! struct Cell(std::cell::Cell<u32>);
//! impl Counter for Cell {
//!     async fn bump(&self) -> u32 { 1 }
//! }
//! // error: a non-`local` service must be Send + Sync, futures included
//! let _handle: CounterRef = std::sync::Arc::new(Cell(std::cell::Cell::new(0)));
//! ```
//!
//! The crate is `no_std` (it needs `alloc` only for the `dyn` twin's boxes),
//! so contract crates can use it.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::boxed::Box;
use core::{future::Future, pin::Pin};

pub use architect_macros::service;

/// What a `Dyn` twin's async method returns.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// What a `#[service(local)]` twin's async method returns.
pub type LocalBoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

#[doc(hidden)]
pub mod __private {
    pub use alloc::{boxed::Box, sync::Arc};
    pub use core::{future::Future, pin::Pin};
}
