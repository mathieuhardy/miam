//! Attributes structures used by PDP models.

use std::collections::BTreeSet;

use crate::UnixTimestamp;

/// Maximum number of characters allowed for an attribute name.
pub const MAX_ATTRIBUTE_NAME_LENGTH: usize = 255;

/// Error returned when an attribute name fails validation.
#[derive(Debug, thiserror::Error)]
pub enum AttributeNameError {
    /// The attribute name is empty.
    #[error("attribute name is empty")]
    Empty,

    /// The attribute name contains a character outside the allowed set.
    #[error("attribute name contains a disallowed character")]
    InvalidChar,

    /// The attribute name exceeds [`MAX_ATTRIBUTE_NAME_LENGTH`] bytes.
    #[error("attribute name is too long")]
    TooLong,
}

/// Validated attribute name: [a-z0-9._-]+, bounded length.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AttributeName(String);

impl AttributeName {
    /// Builds a new [`AttributeName`].
    ///
    /// # Arguments
    /// * `name` - Name of the attribute.
    ///
    /// # Returns
    /// A [`AttributeName`] if success, a [`AttributeNameError`] otherwise.
    pub fn new(name: impl Into<String>) -> Result<Self, AttributeNameError> {
        let name = name.into();

        if name.is_empty() {
            return Err(AttributeNameError::Empty);
        }

        if name.len() > MAX_ATTRIBUTE_NAME_LENGTH {
            return Err(AttributeNameError::TooLong);
        }

        if !name
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_' | b'-'))
        {
            return Err(AttributeNameError::InvalidChar);
        }

        Ok(Self(name))
    }

    /// Returns the attribute name as string slice.
    ///
    /// # Returns
    /// String slice of the attribute name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A typed attribute value: string, integer, boolean, timestamp or set of values. Comparisons
/// between different variants are false, never coerced.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AttributeValue {
    /// String attribute.
    String(String),

    /// Signed integer attribute.
    Integer(i64),

    /// Boolean attribute.
    Boolean(bool),

    /// Time attribute.
    Timestamp(UnixTimestamp),

    /// Set of attributes.
    Set(BTreeSet<AttributeValue>),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_an_attribute_name() {
        let name = AttributeName::new("this_name_is-valid.1").expect("valid attribute");
        assert_eq!(name.as_str(), "this_name_is-valid.1");

        assert!(matches!(
            AttributeName::new(""),
            Err(AttributeNameError::Empty)
        ));

        assert!(matches!(
            AttributeName::new("inva lid"),
            Err(AttributeNameError::InvalidChar)
        ));

        assert!(matches!(
            AttributeName::new("Department"),
            Err(AttributeNameError::InvalidChar)
        ));

        assert!(matches!(
            AttributeName::new("bad\tname"),
            Err(AttributeNameError::InvalidChar)
        ));

        assert!(matches!(
            AttributeName::new("bad\x00name"),
            Err(AttributeNameError::InvalidChar)
        ));

        let max = "a".repeat(MAX_ATTRIBUTE_NAME_LENGTH);
        assert_eq!(
            AttributeName::new(&max).expect("valid attribute").as_str(),
            max
        );

        assert!(matches!(
            AttributeName::new("a".repeat(MAX_ATTRIBUTE_NAME_LENGTH + 1)),
            Err(AttributeNameError::TooLong)
        ));
    }
}
