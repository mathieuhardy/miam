//! Contract between enforcement points, the policy decision point and the access control
//! models. Defines the authorization request, decision values, obligations and advice,
//! the shared attribute snapshot, and the combining algorithms.

mod attributes;
mod permission;
mod request;

pub use attributes::{
    AttributeBag, AttributeCategory, AttributeRequirements, EvaluationError, ResolvedAttributes,
};
pub use permission::Permission;
pub use request::AuthorizationRequest;
