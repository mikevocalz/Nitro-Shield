//! Portable reporting boundary for vendor adapters. No ambient authorization.
//!
//! A ready observation is only a diagnostic. The vendor must still check
//! authority on each operation. Do not persist observations across sessions.
//!
//! ```
//! use shield_contracts::{Capability, Observation, Status};
//! let desired = Capability::DynamicsManagedFiles;
//! assert_eq!(desired.status(None, 0, 5), Status::Unknown);
//! let locked = Observation::new(desired, Status::Locked, 10);
//! assert_eq!(desired.status(Some(&locked), 11, 5), Status::Locked);
//! ```
#![no_std]
#![forbid(unsafe_code)]

/// Evidence is scoped to a specific provider and operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Capability {
    DynamicsManagedFiles,
    DynamicsManagedNetwork,
    DynamicsManagedDatabase,
    DynamicsAppExchange,
    QnxPolicyEnforcement,
    QnxPolicyEvents,
    QnxCryptoProvider,
    QnxStorageDomain,
    QnxDmaIsolation,
}

/// Diagnostic outcomes. Never interpret these as bearer credentials.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Status {
    Unknown,
    Unsupported,
    Unavailable,
    NotEntitled,
    Locked,
    Denied,
    Ready,
    WrongCapability,
    Stale,
}

/// A single adapter sample from the same monotonic clock and session.
/// Contains neither a user identity nor arbitrary provider error strings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Observation {
    capability: Capability,
    status: Status,
    sampled_ms: u64,
}

impl Observation {
    pub const fn new(capability: Capability, status: Status, sampled_ms: u64) -> Self {
        Self {
            capability,
            status,
            sampled_ms,
        }
    }
}

impl Capability {
    /// Return the sampled status only inside the exclusive validity window.
    /// Callers must discard samples on lock, revocation or identity change.
    pub fn status(self, sample: Option<&Observation>, now_ms: u64, ttl_ms: u64) -> Status {
        let Some(sample) = sample else {
            return Status::Unknown;
        };
        if self != sample.capability {
            return Status::WrongCapability;
        }
        match now_ms.checked_sub(sample.sampled_ms) {
            Some(age) if age < ttl_ms => sample.status,
            _ => Status::Stale,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Capability::*, Observation, Status::*};

    #[test]
    fn scope_cannot_cross_provider_or_operation() {
        let files = Observation::new(DynamicsManagedFiles, Ready, 1);
        for other in [DynamicsManagedDatabase, QnxStorageDomain] {
            assert_eq!(other.status(Some(&files), 1, 2), WrongCapability);
        }
    }

    #[test]
    fn unavailable_is_never_ready() {
        assert_eq!(QnxCryptoProvider.status(None, 1, 5), Unknown);
        for state in [
            Unsupported,
            Unavailable,
            Locked,
            Denied,
            NotEntitled,
            Unknown,
        ] {
            let sample = Observation::new(QnxCryptoProvider, state, 1);
            assert_eq!(QnxCryptoProvider.status(Some(&sample), 2, 5), state);
        }
    }

    #[test]
    fn expiry_and_clock_reset() {
        let sample = Observation::new(QnxPolicyEnforcement, Ready, 10);
        for (now, ttl, expected) in [
            (10, 0, Stale),
            (9, 5, Stale),
            (14, 5, Ready),
            (15, 5, Stale),
            (u64::MAX, 5, Stale),
        ] {
            assert_eq!(
                QnxPolicyEnforcement.status(Some(&sample), now, ttl),
                expected
            );
        }
    }
}
