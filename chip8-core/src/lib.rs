//! CHIP-8 emulator core (no I/O).

/// Sentinel: the core will expose the emulator here.
pub const CORE_VERSION: &str = "0.1.0";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_version_is_set() {
        assert!(!CORE_VERSION.is_empty());
    }
}
