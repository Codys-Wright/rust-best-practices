//! Two things an app needs for observability, and nothing else:
//!
//! - [`telemetry::init`]: the one function an app's `main` calls;
//! - [`meter`]: how a real-time thread measures itself without logging.
//!
//! Everything else is the `tracing` macros, used directly.

pub mod meter;
pub mod telemetry;
