//! miam-core is the foundation of the whole IAM system: it holds the types shared by every other
//! crate of the workspace, grouped in these modules.
//!
//! - **action**: actions that can be made on resources.
//! - **actor**: actors of an authorization request.
//! - **attribute**: attributes used in some PDP models.
//! - **id**: generic identifiers, declared with [`define_id!`].
//! - **resource**: a resource that we want access to.
//! - **store**: versioning of a record and other store related structures.
//! - **subject**: who's trying to perform an action on a resource.
//! - **tenant**: everything related to tenants.
//! - **time**: clock/time management.

mod action;
mod actor;
mod attribute;
mod id;
mod resource;
mod store;
mod subject;
mod tenant;
mod time;

pub use action::Action;
pub use actor::{ActorChain, ActorChainError, MAX_ACTOR_CHAIN_DEPTH};
pub use attribute::{AttributeName, AttributeNameError, AttributeValue, MAX_ATTRIBUTE_NAME_LENGTH};
pub use id::{IdCodec, IdError, IdFamily, IdGenerator, IdRepr, StringIds};
pub use resource::{ResourceId, ResourceRef, ResourceType};
pub use store::{Revision, StoreError, Versioned, WriteCondition};
pub use subject::{SubjectId, SubjectKind, SubjectRef};
pub use tenant::TenantId;
pub use time::{Clock, FixedClock, UnixTimestamp, ValidityPeriod};
