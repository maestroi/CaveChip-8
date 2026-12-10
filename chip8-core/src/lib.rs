//! CHIP-8 machine skeleton.

/// Minimal machine placeholder.
pub struct Chip8;

impl Chip8 {
    /// Stub constructor; real ROM loading lands in the next increment.
    pub fn new() -> Self {
        Chip8
    }
}

impl Default for Chip8 {
    fn default() -> Self {
        Self::new()
    }
}
