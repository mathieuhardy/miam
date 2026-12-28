//! Audit event is a set of value identifying an action that must be recorded.

use miam_core::{SubjectRef, TenantId, UnixTimestamp};

use crate::{AuditAction, AuditIds, AuditOutcome, AuditTarget};

/// One audit record in the envelope shared by every crate: time from the injected clock, tenant,
/// actor, action, target, outcome, correlation identifier and typed details. It has no field
/// that can hold a Secret. Tokens, sessions and credentials appear by identifier or digest.
/// Events are emitted where the outcome is known, on success and failure paths, and are never
/// sampled.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuditEvent<I>
where
    I: AuditIds,
{
    /// Timestamp of an event.
    pub at: UnixTimestamp,

    /// Tenant scope.
    pub tenant: TenantId<I::Tenant>,

    /// Who has trigger the event by performing the action.
    pub actor: Option<SubjectRef<I>>,

    /// Action performed by the actor.
    pub action: AuditAction,

    /// Target of the action.
    pub target: AuditTarget<I>,

    /// Outcome of the action: success, failure, etc.
    pub outcome: AuditOutcome,
    // TODO:
    // pub severity: AuditSeverity,
    // pub correlation: CorrelationId<I::Correlation>,
    // pub details: /* (AttributeName, AttributeValue) pairs bornés */,
}

impl<I> AuditEvent<I>
where
    I: AuditIds,
{
    /// Builds a new [`AuditEvent`].
    ///
    /// # Arguments
    /// * `at` - Timestamp of the event, read from the injected [`Clock`](miam_core::Clock).
    /// * `tenant` - Tenant scope the event belongs to.
    ///
    /// # Returns
    /// A new [`AuditEvent`] instance.
    pub fn new(
        at: UnixTimestamp,
        tenant: TenantId<I::Tenant>,
        action: AuditAction,
        target: AuditTarget<I>,
        outcome: AuditOutcome,
    ) -> Self {
        Self {
            at,
            tenant,
            actor: None,
            action,
            target,
            outcome,
        }
    }

    /// Builds a new [`AuditEvent`] providing an actor.
    ///
    /// # Arguments
    /// * `actor` - The actor to be set.
    ///
    /// # Returns
    /// A new [`AuditEvent`] instance.
    pub fn with_actor(self, actor: SubjectRef<I>) -> Self {
        Self {
            actor: Some(actor),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use miam_core::{Clock, FixedClock, StringIds, SubjectId};

    use crate::FailureReason;

    #[test]
    fn build_an_audit_event() {
        let tenant_id = TenantId::new("scope-tests".to_string()).expect("valid tenant ID");
        let subject_id = SubjectId::new("user-1".to_string()).expect("valid subject ID");
        let target_subject_id = SubjectId::new("user-2".to_string()).expect("valid subject ID");
        let actor = SubjectRef::<StringIds>::new_user(tenant_id.clone(), subject_id);
        let target_actor = SubjectRef::<StringIds>::new_user(tenant_id.clone(), target_subject_id);
        let action = AuditAction::new("rbac.role_assigned").expect("valid action name");
        let target = AuditTarget::Subject(target_actor);
        let outcome = AuditOutcome::Failure(
            FailureReason::new("outcome.failure_reason").expect("valid outcome"),
        );
        let clock = FixedClock::default();

        // Base
        let event = AuditEvent::<StringIds>::new(
            clock.now(),
            tenant_id.clone(),
            action,
            target.clone(),
            outcome,
        );

        assert_eq!(event.at, clock.now());
        assert_eq!(event.tenant, tenant_id);
        assert!(event.actor.is_none());
        assert_eq!(event.action, action);
        assert_eq!(event.target, target);
        assert_eq!(event.outcome, outcome);

        // With actor
        let event = event.with_actor(actor.clone());
        assert_eq!(event.actor, Some(actor));
    }
}
