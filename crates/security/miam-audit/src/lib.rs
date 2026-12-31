//! Every authentication attempt, authorization decision and administrative change must leave a
//! record that says who did what to which object, when, with which result, without ever
//! recording a secret.
//!
//! This crate is the low-level crate that gives every domain crate the same event envelope and
//! sink contract, so that no domain depends on another to be audited. It exposes:
//!   - [`AuditEvent<I>`] with its action, outcome, target and correlation identifier,
//!   - the [`AuditSink<I>`] trait,
//!   - an emitter that applies an explicit sink failure policy, redaction with pseudonymisation,
//!   - and an optional tamper-evident hash chain.

mod action;
mod correlation;
mod event;
mod id;
mod name;
mod outcome;
mod sink;
mod target;

pub use action::{AuditAction, AuditActionError};
pub use correlation::CorrelationId;
pub use event::AuditEvent;
pub use id::AuditIds;
pub use outcome::{AuditOutcome, FailureReason, FailureReasonError};
pub use sink::{AuditSink, SinkError};
pub use target::AuditTarget;

pub(crate) use name::{DottedName, NameValidationError};
