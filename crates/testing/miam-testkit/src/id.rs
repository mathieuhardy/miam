//! Identifier structures used for testing in this repository.

use miam_audit::AuditIds;
use miam_core::IdFamily;

/// Counter implementation of the trait [`IdFamily`] for testing purpose.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct CounterIds;

impl IdFamily for CounterIds {
    type Tenant = u64;
    type Subject = u64;
    type Resource = u64;
    type Action = String;
    type ResourceType = String;
}

impl AuditIds for CounterIds {
    type Correlation = u64;
}
