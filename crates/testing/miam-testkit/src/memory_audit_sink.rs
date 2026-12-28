//! In-memory implementation of [`AuditSink`] intended for tests. Stores every recorded event in
//! emission order and exposes a switch to simulate an outage.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use miam_audit::{AuditEvent, AuditIds, AuditSink, SinkError};

/// Audit sink that keeps every recorded event in memory, in emission order. Tests inspect the
/// stored events through [`MemoryAuditSink::events`] and simulate an outage with
/// [`MemoryAuditSink::set_up`].
pub struct MemoryAuditSink<I>
where
    I: AuditIds,
{
    is_up: AtomicBool,
    events: Mutex<Vec<AuditEvent<I>>>,
}

impl<I> MemoryAuditSink<I>
where
    I: AuditIds,
{
    /// Builds a new sink in the up state, with no stored events.
    ///
    /// # Returns
    /// A new [`MemoryAuditSink`] instance.
    pub fn new() -> Self {
        Self {
            is_up: AtomicBool::new(true),
            events: Mutex::new(Vec::new()),
        }
    }

    /// Returns a clone of every recorded event, in emission order.
    ///
    /// # Returns
    /// The list of stored events.
    pub fn events(&self) -> Vec<AuditEvent<I>> {
        self.events
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Sets the sink's up state. When down, [`record`](Self::record) returns
    /// [`SinkError::Unavailable`] without storing the event.
    ///
    /// # Arguments
    /// * `up` - New up state.
    pub fn set_up(&self, up: bool) {
        self.is_up.store(up, Ordering::SeqCst);
    }
}

impl<I> Default for MemoryAuditSink<I>
where
    I: AuditIds,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<I> AuditSink<I> for MemoryAuditSink<I>
where
    I: AuditIds,
{
    async fn record(&self, event: &AuditEvent<I>) -> Result<(), SinkError> {
        if !self.is_up.load(Ordering::SeqCst) {
            return Err(SinkError::Unavailable);
        }

        self.events
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(event.clone());

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use miam_audit::{AuditAction, AuditOutcome, AuditTarget};
    use miam_core::{Clock, FixedClock, StringIds, SubjectId, SubjectRef, TenantId};

    use crate::block_on;

    fn create_test_event(clock: &FixedClock, action: &'static str) -> AuditEvent<StringIds> {
        let tenant_id = TenantId::new("scope-tests".to_string()).expect("valid tenant ID");
        let subject_id = SubjectId::new("user-1".to_string()).expect("valid subject ID");
        let target_actor = SubjectRef::<StringIds>::new_user(tenant_id.clone(), subject_id);
        let target = AuditTarget::Subject(target_actor);
        let action = AuditAction::new(action).expect("valid action name");

        AuditEvent::new(
            clock.now(),
            tenant_id,
            action,
            target,
            AuditOutcome::Success,
        )
    }

    #[test]
    fn records_events_in_emission_order() {
        let sink = MemoryAuditSink::<StringIds>::new();
        let clock = FixedClock::from_secs(1);

        let first = create_test_event(&clock, "authn.login");
        clock.advance(1);
        let second = create_test_event(&clock, "authn.logout");

        block_on(sink.record(&first)).expect("sink is up");
        block_on(sink.record(&second)).expect("sink is up");

        let stored = sink.events();
        assert_eq!(stored, vec![first, second]);
    }

    #[test]
    fn reports_unavailable_when_down() {
        let sink = MemoryAuditSink::<StringIds>::new();
        let clock = FixedClock::from_secs(1);

        let event = create_test_event(&clock, "authn.login");

        sink.set_up(false);

        let outcome = block_on(sink.record(&event));
        assert!(matches!(outcome, Err(SinkError::Unavailable)));
        assert!(sink.events().is_empty());
    }

    #[test]
    fn resumes_recording_when_brought_back_up() {
        let sink = MemoryAuditSink::<StringIds>::new();
        let clock = FixedClock::from_secs(1);

        let first = create_test_event(&clock, "authn.login");
        clock.advance(1);
        let second = create_test_event(&clock, "authn.logout");

        sink.set_up(false);
        let _ = block_on(sink.record(&first));

        sink.set_up(true);
        block_on(sink.record(&second)).expect("sink is up");

        assert_eq!(sink.events(), vec![second]);
    }
}
