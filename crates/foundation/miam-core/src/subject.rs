//! Subject related structures and types.

crate::define_id!(
    /// Identifier of a subject.
    ///
    /// A subject can be a user or a service (or else) inside a tenant.
    /// Two tenant may use the same subject identifier for different subjets.
    ///
    /// The inner type `T` is chosen by the application (integer, UUID, string, etc).
    SubjectId
);
