//! Authorization request unique identifier.

miam_core::define_id!(
    /// The identifier of one incoming request, assigned by the web adapter at reception and
    /// carried by every audit event, authorization request and outgoing call that the request
    /// causes.
    ///
    /// It lets an auditor join the authentication, decision and application events of one request.
    /// A value received from outside is accepted only from a configured trusted gateway; otherwise
    /// a new one is assigned.
    ///
    /// The inner type `T` is chosen by the application (integer, UUID, string, etc).
    CorrelationId
);
