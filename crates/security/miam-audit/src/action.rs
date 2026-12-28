//! Stable dotted name of an audited operation.

use crate::{DottedName, NameValidationError};

/// List of possible errors when building an [`AuditAction`].
#[derive(Debug, thiserror::Error)]
pub enum AuditActionError {
    /// The action name is empty.
    #[error("audit action name is empty")]
    Empty,

    /// The action name contains a character outside the allowed set.
    #[error("audit action name contains a disallowed character")]
    InvalidChar,
}

/// The stable dotted name of an audited operation, such as `authn.login` or `rbac.role_assigned`.
///
/// Lower-case ASCII letters, digits, `.` and `_`, never empty. Each emitting crate owns its names
/// as constants; the catalogue only grows. The inner value is a `&'static str`, so an action can
/// only be built from a constant declared at compile time, not from runtime input.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct AuditAction(DottedName);

impl AuditAction {
    /// Builds a new [`AuditAction`] from its stable dotted name.
    ///
    /// # Arguments
    /// * `name` - The dotted name, declared as a `&'static str` constant by the emitting crate.
    ///
    /// # Returns
    /// A validated [`AuditAction`] or an [`AuditActionError`].
    pub fn new(name: &'static str) -> Result<Self, AuditActionError> {
        DottedName::new(name).map(Self).map_err(|e| match e {
            NameValidationError::Empty => AuditActionError::Empty,
            NameValidationError::InvalidChar => AuditActionError::InvalidChar,
        })
    }

    /// Returns the inner dotted name.
    ///
    /// # Returns
    /// The dotted name as a string slice.
    pub fn get(&self) -> &'static str {
        self.0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROLE_ASSIGNED: &str = "rbac.role_assigned";

    #[test]
    fn build_an_audit_action() {
        let action = AuditAction::new(ROLE_ASSIGNED).expect("valid action name");
        assert_eq!(action.get(), ROLE_ASSIGNED);

        assert!(matches!(AuditAction::new(""), Err(AuditActionError::Empty)));

        assert!(matches!(
            AuditAction::new("Rbac.role_assigned"),
            Err(AuditActionError::InvalidChar)
        ));

        assert!(matches!(
            AuditAction::new("rbac role_assigned"),
            Err(AuditActionError::InvalidChar)
        ));
    }
}
