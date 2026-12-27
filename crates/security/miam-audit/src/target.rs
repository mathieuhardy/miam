//! Target of an audit action to be recorded.

use miam_core::{IdFamily, ResourceRef, SubjectRef, TenantId};

/// List of possible targets for an audit action.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AuditTarget<I>
where
    I: IdFamily,
{
    /// A resource is the target of the action.
    Resource(ResourceRef<I>),

    /// A subject is the target of the action.
    Subject(SubjectRef<I>),

    /// The tenant itself is the target of the action.
    Tenant(TenantId<I::Tenant>),
}
