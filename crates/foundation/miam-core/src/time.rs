//! Time related structures.

use std::sync::atomic::{AtomicI64, Ordering};

/// Representation of a Unix timestamp value. This is the only value used in the crates of this
/// repository.
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct UnixTimestamp(i64);

impl UnixTimestamp {
    /// Returns a [`UnixTimestamp`] instance giving the number of seconds since epoch.
    ///
    /// # Arguments
    /// * `seconds` - Number of seconds since the Unix epoch.
    ///
    /// # Returns
    /// A [`UnixTimestamp`] instance.
    pub fn from_secs(seconds: i64) -> Self {
        Self(seconds)
    }

    /// Returns the timestamp value as a number of seconds since the Unix epoch.
    ///
    /// # Returns
    /// Number of seconds since the Unix epoch.
    pub fn as_secs(&self) -> i64 {
        self.0
    }
}

/// The source of current time. No crate reads the system clock directly.
/// Tests use a fixed clock.
/// User is expected to provide its own clock implementation.
pub trait Clock: Send + Sync {
    /// Gets the current time as Unix timestamp.
    ///
    /// # Returns
    /// A [`UnixTimestamp`] value set to now.
    fn now(&self) -> UnixTimestamp;
}

/// Clock that only moves when told to (for tests of expiry and timeouts).
pub struct FixedClock(AtomicI64);

impl FixedClock {
    /// Returns a [`FixedClock`] instance giving the number of seconds since epoch.
    ///
    /// # Arguments
    /// * `seconds` - Number of seconds since the Unix epoch.
    ///
    /// # Returns
    /// A [`FixedClock`] instance.
    pub fn from_secs(seconds: i64) -> Self {
        Self(seconds.into())
    }

    /// Advance the clock in the future.
    ///
    /// # Arguments
    /// * `seconds` - Number of seconds to advance.
    pub fn advance(&self, seconds: i64) {
        self.0.fetch_add(seconds, Ordering::SeqCst);
    }
}

impl Default for FixedClock {
    fn default() -> Self {
        Self::from_secs(0)
    }
}

impl Clock for FixedClock {
    fn now(&self) -> UnixTimestamp {
        UnixTimestamp(self.0.load(Ordering::SeqCst))
    }
}

/// List of possible errors related to period validation.
#[derive(Debug, thiserror::Error)]
pub enum PeriodError {
    /// Range is inversed.
    #[error("period start/end are inversed")]
    InversedRange,

    /// The period is null.
    #[error("period is null")]
    NullRange,
}

/// A half-open time interval: valid from not_before included to not_after excluded.
/// At not_after the period has ended. The constructor refuses empty and reversed intervals,
/// and contains is the only expiry test used in the workspace.
pub struct ValidityPeriod {
    not_before: UnixTimestamp,
    not_after: UnixTimestamp,
}

impl ValidityPeriod {
    /// Builds a new [`ValidityPeriod`] giving the time range.
    ///
    /// # Arguments
    /// * `not_before` - Low bound value.
    /// * `not_after` - High bound value.
    ///
    /// # Returns
    /// An optional [`ValidityPeriod`] with provided time range (if it's valid).
    pub fn new(not_before: UnixTimestamp, not_after: UnixTimestamp) -> Result<Self, PeriodError> {
        if not_before > not_after {
            return Err(PeriodError::InversedRange);
        }

        if not_before == not_after {
            return Err(PeriodError::NullRange);
        }

        Ok(Self {
            not_before,
            not_after,
        })
    }

    /// Checks if a timestamp is within the range of the period.
    ///
    /// # Arguments
    /// * `ts` - Timestamp to be checked.
    ///
    /// # Return
    /// `true` if the `not_before` <= ts < `not_after`, `false` otherwise.
    pub fn contains(&self, ts: UnixTimestamp) -> bool {
        ts >= self.not_before && ts < self.not_after
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_unix_ts() {
        let ts = UnixTimestamp::from_secs(42);
        assert_eq!(ts.as_secs(), 42);
    }

    #[test]
    fn unix_ts_as_secs() {
        let ts = UnixTimestamp(42);
        assert_eq!(ts.as_secs(), 42);
    }

    #[test]
    fn build_fixed_clock() {
        let c = FixedClock::from_secs(42);
        assert!(matches!(c.now(), UnixTimestamp(42)));
    }

    #[test]
    fn fixed_clock_now() {
        let c = FixedClock(42.into());
        assert!(matches!(c.now(), UnixTimestamp(42)));
    }

    #[test]
    fn fixed_clock_advance() {
        let c = FixedClock(37.into());
        c.advance(5);
        assert!(matches!(c.now(), UnixTimestamp(42)));
    }

    #[test]
    fn build_validity_period() {
        let period = ValidityPeriod::new(UnixTimestamp::from_secs(1), UnixTimestamp::from_secs(10));
        assert!(period.is_ok());

        let period = ValidityPeriod::new(UnixTimestamp::from_secs(3), UnixTimestamp::from_secs(3));
        assert!(matches!(period, Err(PeriodError::NullRange)));

        let period = ValidityPeriod::new(UnixTimestamp::from_secs(10), UnixTimestamp::from_secs(1));
        assert!(matches!(period, Err(PeriodError::InversedRange)));
    }

    #[test]
    fn validity_period_contains() {
        let period = ValidityPeriod::new(UnixTimestamp::from_secs(2), UnixTimestamp::from_secs(4))
            .expect("valid period");

        assert!(!period.contains(UnixTimestamp::from_secs(1)));
        assert!(period.contains(UnixTimestamp::from_secs(2)));
        assert!(period.contains(UnixTimestamp::from_secs(3)));
        assert!(!period.contains(UnixTimestamp::from_secs(4)));
    }
}
