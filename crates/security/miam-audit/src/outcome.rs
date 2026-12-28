//! Possible outcome of an action recorded in this crate.

/// Possible errors raised when trying to build a failure reason.
#[derive(Debug, thiserror::Error)]
pub enum FailureReasonError {
    /// The failure code is empty.
    #[error("failure reason is empty")]
    Empty,

    /// The failure code contains a character outside the allowed set.
    #[error("failure reason contains a disallowed character")]
    InvalidChar,
}

/// Internal failure reason carried by [`AuditOutcome::Failure`].
///
/// Stable short code of why an operation failed internally. Lower-case ASCII letters, digits, `.`
/// and `_`, never empty. Each emitting crate owns its reasons as constants (e.g.
/// `authn.wrong_password`, `rbac.role_unknown`, `store.conflict`). This value stays in the audit
/// trail and is never returned to the caller.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct FailureReason(&'static str);

impl FailureReason {
    /// Creates a new failure reason giving a string code.
    ///
    /// # Arguments
    /// * `code` - The dotted code, declared as a `&'static str` constant by the emitting crate.
    ///
    /// # Returns
    /// A validated [`FailureReason`] or a [`FailureReasonError`].
    pub fn new(code: &'static str) -> Result<Self, FailureReasonError> {
        if code.is_empty() {
            return Err(FailureReasonError::Empty);
        }

        if !code
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_'))
        {
            return Err(FailureReasonError::InvalidChar);
        }

        Ok(Self(code))
    }

    /// Returns the inner dotted code.
    ///
    /// # Returns
    /// The dotted code as a string slice.
    pub fn get(&self) -> &'static str {
        self.0
    }
}

/// The result of an audited operation: success, denied, or failure with an internal reason code.
/// The reason stays in the audit trail and is never returned to the caller, so external errors
/// stay uniform.
#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq)]
pub enum AuditOutcome {
    /// Action is denied.
    Denied,

    /// Action failed to perform.
    Failure(FailureReason),

    /// Action is successful.
    Success,
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAILURE_REASON: &str = "failure.reason";

    #[test]
    fn build_a_failure_reason() {
        let reason = FailureReason::new(FAILURE_REASON).expect("valid failure reason");
        assert_eq!(reason.get(), FAILURE_REASON);

        assert!(matches!(
            FailureReason::new(""),
            Err(FailureReasonError::Empty)
        ));

        assert!(matches!(
            FailureReason::new("Failure.reason"),
            Err(FailureReasonError::InvalidChar)
        ));

        assert!(matches!(
            FailureReason::new("failure reason"),
            Err(FailureReasonError::InvalidChar)
        ));
    }
}
