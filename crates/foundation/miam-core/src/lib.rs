//! miam-core is the foundation of the whole IAM system: it holds the types shared by every other
//! crate of the workspace, grouped in these modules.
//!
//! - **id**: generic identifiers, declared with [`define_id!`].
//! - **tenant**: everything related to tenants.

mod error;
mod id;
mod subject;
mod tenant;

pub use error::IdError;
pub use id::{IdCodec, IdFamily, IdRepr, StringIds};
pub use subject::SubjectId;
pub use tenant::TenantId;
