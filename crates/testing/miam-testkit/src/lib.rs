//! Test fixtures and helpers shared by every crate of the workspace. Not a dependency of the
//! library crates; only pulled in through `[dev-dependencies]`.
//!
//! - **block_on**: minimal poll-based executor so tests can drive futures without a runtime.
//! - **memory_audit_sink**: in-memory [`AuditSink`](miam_audit::AuditSink) for tests.

mod block_on;
mod memory_audit_sink;

pub use block_on::block_on;
pub use memory_audit_sink::MemoryAuditSink;
