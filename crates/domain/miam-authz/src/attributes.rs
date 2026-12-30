//! Attributes structures that takes part in the authorization.

/// The part of a request an attribute describes: subject, resource, action or environment.
/// Time, network location and threat level are environment attributes. The enforcement point's
/// context is one source of them.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AttributeCategory {
    /// The attribute describes a subject.
    Subject,

    /// The attribute describes a resource.
    Resource,

    /// The attribute describes an action.
    Action,

    /// The attribute describes an environment.
    Environment,
}
