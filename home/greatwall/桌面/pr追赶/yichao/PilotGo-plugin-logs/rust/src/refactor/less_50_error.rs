//! Rust refactor for `Less` aspect `error`.
//!
//! This module covers the error responsibilities of the original Go function.
//!
pub fn less_error() -> Result<(), String> {
    // TODO: implement error logic migrated from Less
    Ok(())
}

pub fn less_error_validated(input: &str) -> bool {
    !input.is_empty() && input.len() < 4096
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_less_error_basic() {
        assert!(less_error_validated("sample"));
    }

    #[test]
    fn test_less_error_empty() {
        assert!(!less_error_validated(""));
    }
}
