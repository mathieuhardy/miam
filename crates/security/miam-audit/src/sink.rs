//! The sink is anendpoint for event. It's role is to record them to an output. It's required that
//! the user bring its own implementation (syslog, opentelemetry, etc).

use crate::{AuditEvent, AuditIds};

/// List of possible errors when recording a [`AuditEvent`] with [`AuditSink`].
#[derive(Debug, thiserror::Error)]
pub enum SinkError {
    /// Sink is not available (yet?).
    #[error("sink is unavailable")]
    Unavailable,
}

/// The destination of audit events. A sink receives events that are already redacted, keeps their
/// order and reports every failure. It never drops an event silently. What happens on failure is
/// decided by the emitter, not by the sink.
pub trait AuditSink<I>: Send + Sync
where
    I: AuditIds,
{
    /// Record an audit event.
    ///
    /// # Argument
    /// * `event` - Event object to record.
    ///
    /// # Returns
    /// [`SinkError`] in case of failure.
    fn record(&self, event: &AuditEvent<I>) -> impl Future<Output = Result<(), SinkError>> + Send;
}

// TODO: crates/testing/miam-testkit (ou crates/support/), à côté de foundation/, security/, adapters/.
