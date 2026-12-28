//! Contract between enforcement points, the policy decision point and the access control
//! models. Defines the authorization request, decision values, obligations and advice,
//! the shared attribute snapshot, and the combining algorithms.

mod permission;

pub use permission::Permission;
