//! miam-core is the foundation of the whole IAM system: it holds the types shared by every other
//! crate of the workspace, grouped in these modules.
//!
//! - **id**: generic identifiers, declared with [`define_id!`].
//! - **tenant**: everything related to tenants.

mod action;
mod error;
mod id;
mod resource;
mod subject;
mod tenant;
mod time;

pub use action::Action;
pub use error::IdError;
pub use id::{IdCodec, IdFamily, IdRepr, StringIds};
pub use resource::ResourceType;
pub use subject::SubjectId;
pub use tenant::TenantId;
pub use time::{Clock, FixedClock, UnixTimestamp, ValidityPeriod};
