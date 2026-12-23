//! UniFFI binding surface for the Muajjin engine.
//!
//! This crate is a boundary, not a layer. It re-exports engine calls with foreign-friendly
//! signatures and nothing else: no formatting, no validation, no fallbacks, no platform
//! behaviour. Anything that needs shaping belongs in `muajjin-core`, where it can be tested
//! once instead of once per platform.
//!
//! Binding sources for each platform are generated from the compiled library, never written
//! by hand and never committed.

#![forbid(unsafe_code)]

uniffi::setup_scaffolding!();

/// Version of the calculation engine.
///
/// Mirrors [`muajjin_core::engine_version`]; used by the UI to show which engine a build
/// actually contains.
#[uniffi::export]
#[must_use]
pub fn engine_version() -> String {
    muajjin_core::engine_version().to_owned()
}

#[cfg(test)]
mod tests {
    #[test]
    fn forwards_engine_version_from_core() {
        assert_eq!(super::engine_version(), muajjin_core::engine_version());
    }
}
