//! Ways to write Effect's `R`, a program's requirements, in Rust.
//!
//! Every module solves the same task, "archive notes older than a cutoff",
//! needing a note store and a clock. They differ in where the requirements
//! are written down and when a missing one is caught.
//!
//! | Module | Where R is written | Missing dependency caught |
//! |---|---|---|
//! | [`params`] | the function's parameters | compile time |
//! | [`has`] | `Has*` bounds on one environment type | compile time |
//! | [`from_ref`] | `where Dep: FromRef<S>` clauses (axum) | compile time |
//! | [`missing`] | a type parameter that must become `()` (axum's `Router<S>`) | compile time |
//! | [`hlist`] | a type-level list shrunk by `.provide()` (Effect itself) | compile time |
//! | [`ambient`] | nowhere: a thread-local (tokio's runtime handle) | **run time, as a panic** |
//!
//! The examples are synchronous so the crate needs no executor; every
//! pattern works the same with `async fn`.

pub mod ambient;
pub mod domain;
pub mod from_ref;
pub mod has;
pub mod hlist;
pub mod missing;
pub mod params;
