pub mod errors;
pub use errors::{Error, Result};

pub mod file_ops;
pub mod models;

// crates/gamound-core/src/lib.rs
/// Returns the schema version this build writes.
///
/// ```
/// assert_eq!(gamound_core::schema_version(), 1);
/// ```
pub fn schema_version() -> u32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_version_is_one() {
        assert_eq!(schema_version(), 1);
    }
}
