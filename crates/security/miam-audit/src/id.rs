//! Identifier family extension carried by every audit event.

use miam_core::{IdFamily, IdRepr, StringIds};

/// Extension of [`IdFamily`] that names the inner representation of correlation identifiers.
///
/// A correlation identifier is created once per incoming request and carried by every event,
/// decision and downstream call of that request. Domain families (sessions, identity, RBAC) extend
/// this trait so that every crate emits events with the same identifiers.
pub trait AuditIds: IdFamily {
    /// Inner representation of a correlation identifier.
    type Correlation: IdRepr;
}

impl AuditIds for StringIds {
    type Correlation = String;
}
