//! Structures used to represent names used in this crate with validation.

/// List of possible errors when building an [`DottedName`].
#[derive(Debug, thiserror::Error)]
pub(crate) enum NameValidationError {
    /// The action name is empty.
    #[error("audit action name is empty")]
    Empty,

    /// The action name contains a character outside the allowed set.
    #[error("audit action name contains a disallowed character")]
    InvalidChar,
}

/// Struct used to build a non empty name that allows only letters, numbers, dots, and underscores.
#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct DottedName(pub &'static str);

impl DottedName {
    /// Builds a dotted name providing a value to validate.
    ///
    /// # Arguments
    /// * `value` - Value to be stored.
    ///
    /// # Returns
    /// a [`DottedName`] if success, a [`NameValidationError`] otherwise.
    pub(crate) fn new(value: &'static str) -> Result<Self, NameValidationError> {
        if value.is_empty() {
            return Err(NameValidationError::Empty);
        }

        if !value
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_'))
        {
            return Err(NameValidationError::InvalidChar);
        }

        Ok(Self(value))
    }
}
