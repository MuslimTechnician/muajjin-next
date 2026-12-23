//! The Muajjin calculation engine.
//!
//! The engine is *pure*. Every function takes all of its inputs as arguments and returns a
//! value; nothing is read from the clock, the filesystem, the network or a global. That is what
//! makes the same engine usable from Android, iOS and the web, and what makes its results
//! testable against golden cases.
//!
//! Platform code is responsible for the impure half: reading the current instant, obtaining
//! coordinates, loading settings, and rendering the returned values.
//!
//! # Status
//!
//! Foundation only. The engine currently exposes its version; prayer-time and Hijri
//! calculation are not implemented and their scope is undecided
//! (see `docs/decisions/0003-feature-scope.md`).

#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// Version of the calculation engine.
///
/// Taken from the crate metadata at compile time, so an engine build can always state which
/// source produced a given set of results.
#[must_use]
pub fn engine_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::engine_version;

    #[test]
    fn engine_version_matches_crate_metadata() {
        assert_eq!(engine_version(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn engine_version_is_three_numeric_parts() {
        let parts: Vec<&str> = engine_version().split('.').collect();
        assert_eq!(parts.len(), 3, "expected major.minor.patch");
        for part in parts {
            assert!(
                !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()),
                "version part {part:?} is not numeric"
            );
        }
    }
}
