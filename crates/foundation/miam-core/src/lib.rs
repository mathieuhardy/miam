//! miam-core is the foundation of the whole IAM system: it holds the types shared by every other
//! crate of the workspace, grouped in these modules.
//!
//! - **action**: actions that can be made on resources.
//! - **id**: generic identifiers, declared with [`define_id!`].
//! - **resource**: a resource that we want access to.
//! - **subjet**: who's trying to perform an action on a resource.
//! - **tenant**: everything related to tenants.
//! - **time**: clock/time management.
//! - **version**: versioning of a record.

mod action;
mod error;
mod id;
mod resource;
mod subject;
mod tenant;
mod time;
mod version;

pub use action::Action;
pub use error::IdError;
pub use id::{IdCodec, IdFamily, IdRepr, StringIds};
pub use resource::ResourceType;
pub use subject::SubjectId;
pub use tenant::TenantId;
pub use time::{Clock, FixedClock, UnixTimestamp, ValidityPeriod};
