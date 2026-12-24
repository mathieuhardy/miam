//! Tenant related structures. The tenant concept and its scoping rules are documented on
//! [`TenantId`], which is re-exported at the crate root.

crate::define_id!(
    /// Identifier of a tenant.
    ///
    /// A tenant is an isolated partition of the IAM data: an organisation, a customer, a project,
    /// etc. Subjects, resources, roles, sessions and every other tenant-scoped record belong to
    /// exactly one tenant, and nothing is shared between tenants unless it goes through an explicit
    /// platform tenant.
    ///
    /// Scoping rules followed by the whole workspace:
    ///
    /// - Every tenant-scoped identifier is used together with its `TenantId`.
    /// - Store keys always start with the tenant.
    /// - A store method never takes an identifier without a tenant, and never returns records of
    ///   another tenant.
    ///
    /// The inner type `T` is chosen by the application (integer, UUID, string, etc).
    TenantId
);
