//! Errors that can be raised in this crate.

/// List of possible errors related to identifiers.
#[derive(Debug, thiserror::Error)]
pub enum IdError {
    /// The bool identifier is forbidden.
    #[error("bool identifier is forbidden")]
    BooleanForbidden,

    /// The char identifier is forbidden.
    #[error("char identifier is forbidden")]
    CharForbidden,

    /// The identifier contains control characters.
    #[error("control characters found in identifier")]
    ControlChar,

    /// The identifier cannot be decoded.
    #[error("cannot decode identifier")]
    Decode,

    /// The identifier is empty (valid for types like String for example).
    #[error("identifier is empty")]
    Empty,

    /// The UUID identifier is invalid.
    #[error("invalid UUID identifier")]
    InvalidUuid,

    /// The identifier is not allowed to be signed.
    #[error("identifier cannot be signed")]
    Signed,

    /// The identifier is too long.
    #[error("identifier too long")]
    TooLong,
}
