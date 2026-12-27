//! Store contract: versioning and types shared by every store trait.

use std::hash::Hash;

use thiserror::Error;

/// Error shared by every store trait.
#[derive(Debug, Error)]
pub enum StoreError {
    /// The record does not exist.
    #[error("record not found")]
    NotFound,

    /// The write precondition was not met.
    #[error("write conflict")]
    Conflict {
        /// The revision currently in the store (if available).
        current: Option<Revision>,
    },

    /// The store is temporarily unreachable (network, locks, replica lag).
    #[error("store unavailable")]
    Unavailable,

    /// The payload is rejected by the store (schema, size, invariant).
    #[error("invalid input")]
    InvalidInput,
}

/// Monotonic version number of a stored record.
///
/// Starts at 1 on first successful write and increases by 1 on every subsequent write. Used by
/// stores to implement optimistic concurrency: a writer names the revision it read, and the store
/// refuses the write if the record has moved since.
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Revision(u64);

impl Revision {
    /// The first revision of a record after its first successful write.
    pub const INITIAL: Self = Self(1);

    /// Builds a [`Revision`] from the raw value read back from a store.
    ///
    /// # Arguments
    /// * `value` - Raw revision read from the store.
    ///
    /// # Returns
    /// `Some(Revision)` when `value >= 1`, `None` when the stored value is zero.
    pub fn from_stored(value: u64) -> Option<Self> {
        (value >= 1).then_some(Self(value))
    }

    /// Returns the revision that follows this one.
    ///
    /// # Returns
    /// A [`Revision`] strictly greater than `self`.
    pub fn next(self) -> Self {
        Self(self.0 + 1)
    }

    /// Returns the raw value, for a store adapter that needs to persist it.
    ///
    /// # Returns
    /// The underlying `u64`.
    pub fn as_u64(self) -> u64 {
        self.0
    }
}

/// A stored value together with its revision.
///
/// Every stoer read returns this struct so the caller can make its next write conditional on the
/// same revision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Versioned<T> {
    /// The value read from the store.
    pub value: T,

    /// The revision the value was read at.
    pub revision: Revision,
}

impl<T> Versioned<T> {
    /// Builds a [`Versioned`] from a value and the revision it was read at.
    ///
    /// # Arguments
    /// * `value` - The value just read from the store.
    /// * `revision` - The revision the store returned alongside the value.
    ///
    /// # Returns
    /// A [`Versioned`] pairing both.
    pub fn new(value: T, revision: Revision) -> Self {
        Self { value, revision }
    }
}

/// Precondition of a store write.
///
/// A write whose condition fails returns [`StoreError::Conflict`] and changes nothing.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum WriteCondition {
    /// The record must not exist yet.
    MustNotExist,

    /// The record must still be at at a given revision.
    RevisionMustBe(Revision),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_a_revision() {
        let r = Revision::from_stored(42u64).expect("valid revision");
        assert_eq!(r.as_u64(), 42u64);

        assert!(Revision::from_stored(0u64).is_none());
    }

    #[test]
    fn revision_increase() {
        let r = Revision::INITIAL;
        assert!(r.next() > r);
        assert!(r.next().next() > r.next());
    }

    #[test]
    fn build_a_versioned() {
        let r = Revision::from_stored(3u64).expect("valid revision");
        let v = Versioned::<String>::new("first_value".to_string(), r);
        assert_eq!(v.value, "first_value".to_string());
        assert_eq!(v.revision.as_u64(), 3u64);
    }
}
