//! Permission is used by models of PDP during permission request checks. Not all models
//! use the permission type.

use miam_core::IdFamily;

/// The right to perform one action on resources of one type.
/// It is a value compared by equality, not a stored entity, and it is shared by every model:
/// roles hold permissions, policies and relationship schemas refer to them, and scopes or
/// entitlements map to them only through explicit configuration.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Permission<I>
where
    I: IdFamily,
{
    /// Action covered by the permission.
    pub action: I::Action,

    /// Resource type covered by the permission.
    pub resource_type: I::ResourceType,
}

impl<I> Permission<I>
where
    I: IdFamily,
{
    /// Builds a new [`Permission`] giving the action and the resource type.
    ///
    /// # Arguments
    /// * `action` - Action covered by the permission.
    /// * `resource_type` - Resource type covered by the permission.
    ///
    /// # Returns
    /// A new [`Permission`].
    pub fn new(action: I::Action, resource_type: I::ResourceType) -> Self {
        Self {
            action,
            resource_type,
        }
    }
}
