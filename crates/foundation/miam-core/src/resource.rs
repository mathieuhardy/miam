//! Resources related structures and types.

use std::fmt::Debug;
use std::hash::Hash;

/// The contract for a type used as the resource-type dimension of a permission.
/// The application supplies its own type (an enum for example), and opts in with impl miam_core::ResourceType.
pub trait ResourceType: Clone + Debug + Eq + Hash + Send + Sync + 'static {}

impl ResourceType for String {}
