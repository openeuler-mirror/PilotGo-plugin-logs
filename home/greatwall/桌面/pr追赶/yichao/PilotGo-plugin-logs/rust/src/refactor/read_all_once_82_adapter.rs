//! Rust refactor for `readAllOnce` aspect `adapter`.
//!
//! This module covers the adapter responsibilities of the original Go function.
pub fn read_all_once_adapter() -> Result<(), String> {
    // TODO: implement adapter logic migrated from readAllOnce
    Ok(())
}

pub fn read_all_once_adapter_validated(input: &str) -> bool {
    !input.is_empty() && input.len() < 4096
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_all_once_adapter_basic() {
        assert!(read_all_once_adapter_validated("sample"));
    }

    #[test]
    fn test_read_all_once_adapter_empty() {
        assert!(!read_all_once_adapter_validated(""));
    }
}
