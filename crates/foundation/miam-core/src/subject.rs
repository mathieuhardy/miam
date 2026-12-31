//! Subject related structures.

use crate::{IdFamily, TenantId};

crate::define_id!(
    /// Identifier of a subject.
    ///
    /// A subject can be a user or a service (or else) inside a tenant.
    /// Two tenants may use the same subject identifier for different subjects.
    ///
    /// The inner type `T` is chosen by the application (integer, UUID, string, etc).
    SubjectId
);

/// Whether a subject is a user or a service.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SubjectKind {
    /// A human user.
    User,

    /// A service or workload acting on its own.
    Service,
}

/// A full identifier of a subject inside a tenant scope.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SubjectRef<I>
where
    I: IdFamily,
{
    /// Tenant the subject belongs to.
    pub tenant: TenantId<I::Tenant>,

    /// Subject identifier inside the tenant.
    pub id: SubjectId<I::Subject>,

    /// Whether the subject is a user or a service.
    pub kind: SubjectKind,
}

impl<I> SubjectRef<I>
where
    I: IdFamily,
{
    /// Builds a new user subject.
    ///
    /// # Arguments
    /// * `tenant` - Tenant scope of the subject.
    /// * `id` - Identifier of the subject.
    ///
    /// # Returns
    /// A [`SubjectRef`] instance.
    pub fn new_user(tenant: TenantId<I::Tenant>, id: SubjectId<I::Subject>) -> Self {
        Self {
            tenant,
            id,
            kind: SubjectKind::User,
        }
    }

    /// Builds a new service subject.
    ///
    /// # Arguments
    /// * `tenant` - Tenant scope of the subject.
    /// * `id` - Identifier of the subject.
    ///
    /// # Returns
    /// A [`SubjectRef`] instance.
    pub fn new_service(tenant: TenantId<I::Tenant>, id: SubjectId<I::Subject>) -> Self {
        Self {
            tenant,
            id,
            kind: SubjectKind::Service,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::StringIds;

    #[test]
    fn build_subjects() {
        let tenant_id = TenantId::new("scope-tests-user".to_string()).expect("valid tenant ID");
        let subject_id = SubjectId::new("user-1".to_string()).expect("valid subject ID");

        let s = SubjectRef::<StringIds>::new_user(tenant_id.clone(), subject_id.clone());
        assert_eq!(s.tenant, tenant_id.clone());
        assert_eq!(s.id, subject_id.clone());
        assert_eq!(s.kind, SubjectKind::User);

        let s = SubjectRef::<StringIds>::new_service(tenant_id.clone(), subject_id.clone());
        assert_eq!(s.tenant, tenant_id);
        assert_eq!(s.id, subject_id);
        assert_eq!(s.kind, SubjectKind::Service);
    }
}
