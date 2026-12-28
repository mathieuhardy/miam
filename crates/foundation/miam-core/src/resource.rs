//! Resources related structures.

use std::fmt::Debug;
use std::hash::Hash;

use crate::{IdFamily, TenantId};

crate::define_id!(
    /// Identifier of a protected resource inside its resource type and tenant.
    ///
    /// The inner type `T` is chosen by the application (integer, UUID, string, etc).
    ResourceId
);

/// The contract for a type used as the resource-type dimension of a permission.
/// The application supplies its own type (an enum for example), and opts in with impl miam_core::ResourceType.
pub trait ResourceType: Clone + Debug + Eq + Hash + Send + Sync + 'static {}

impl ResourceType for String {}

/// A full identifier of a resource inside a tenant scope.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResourceRef<I>
where
    I: IdFamily,
{
    /// Tenant the resource belongs to.
    pub tenant: TenantId<I::Tenant>,

    /// Resource identifier inside the tenant.
    pub id: ResourceId<I::Resource>,

    /// Whether the resource is a user or a service.
    pub kind: I::ResourceType,
}

impl<I> ResourceRef<I>
where
    I: IdFamily,
{
    /// Builds a new resource.
    ///
    /// # Arguments
    /// * `tenant` - Tenant scope of the resource.
    /// * `id` - Identifier of the resource.
    /// * `kind` - Type of the resource.
    ///
    /// # Returns
    /// A [`ResourceRef`] instance.
    pub fn new(
        tenant: TenantId<I::Tenant>,
        id: ResourceId<I::Resource>,
        kind: I::ResourceType,
    ) -> Self {
        Self { tenant, id, kind }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::StringIds;

    #[test]
    fn build_resource() {
        let tenant_id = TenantId::new("scope-tests-user".to_string()).expect("valid tenant ID");
        let resource_id = ResourceId::new("resource-1".to_string()).expect("valid resource ID");
        let kind = "resource-type".to_string();

        let r = ResourceRef::<StringIds>::new(tenant_id.clone(), resource_id.clone(), kind.clone());
        assert_eq!(r.tenant, tenant_id.clone());
        assert_eq!(r.id, resource_id.clone());
        assert_eq!(r.kind, kind);
    }
}
