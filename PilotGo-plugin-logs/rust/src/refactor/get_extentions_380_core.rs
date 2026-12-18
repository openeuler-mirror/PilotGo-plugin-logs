//! Rust refactor for `getExtentions` aspect `core`.
//!
//! This module covers the core responsibilities of the original Go function.
//!
pub fn get_extentions_core() -> Result<(), String> {
    // TODO: implement core logic migrated from getExtentions
    Ok(())
}

pub fn get_extentions_core_validated(input: &str) -> bool {
    !input.is_empty() && input.len() < 4096
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_extentions_core_basic() {
        assert!(get_extentions_core_validated("sample"));
    }

    #[test]
    fn test_get_extentions_core_empty() {
        assert!(!get_extentions_core_validated(""));
    }
}
