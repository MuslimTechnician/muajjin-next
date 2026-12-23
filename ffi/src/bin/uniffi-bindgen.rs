//! Standalone binding generator.
//!
//! Run through `scripts/build-rust-android.sh`, which passes the exact options used for the
//! shipped Kotlin sources:
//!
//! ```text
//! cargo run -p muajjin-ffi --features bindgen-cli --bin uniffi-bindgen -- \
//!     generate --library <path-to-libmuajjin_ffi.so> --language kotlin --out-dir <dir>
//! ```

fn main() {
    uniffi::uniffi_bindgen_main();
}
