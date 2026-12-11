//! chip8-cli library: keypad mapping, per-ROM speed defaults, ROM discovery.
//! Also hosts the terminal UI and headless runner as modules.

pub mod headless;
pub mod render;
pub mod tui;

use std::path::{Path, PathBuf};

/// COSMAC VIP keypad map: `1 2 3 4 / Q W E R / A S D F / Z X C V`
/// -> hex `1 2 3 C / 4 5 6 D / 7 8 9 E / A 0 B F`. Case-insensitive.
pub fn key_to_hex(c: char) -> Option<u8> {
    let key = c.to_ascii_lowercase();
    let hex = match key {
        '1' => 0x1,
        '2' => 0x2,
        '3' => 0x3,
        '4' => 0xC,
        'q' => 0x4,
        'w' => 0x5,
        'e' => 0x6,
        'r' => 0xD,
        'a' => 0x7,
        's' => 0x8,
        'd' => 0x9,
        'f' => 0xE,
        'z' => 0xA,
        'x' => 0x0,
        'c' => 0xB,
        'v' => 0xF,
        _ => return None,
    };
    Some(hex)
}

/// Instructions executed per frame for known games; 15 otherwise.
pub fn default_speed_for(path: &str) -> usize {
    let name = Path::new(path)
        .file_name()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match name.as_str() {
        "br8kout.ch8" => 7,
        "danm8ku.ch8" => 1000,
        _ => 15,
    }
}

/// List `.ch8` ROMs in `dir`, sorted by file name.
pub fn list_roms(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension()
                .map(|e| e.eq_ignore_ascii_case("ch8"))
                .unwrap_or(false)
            {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

pub fn howto_for(name: &str) -> &'static str {
    match name {
        "br8kout.ch8" => "Keys 7 and 9 (A/D) slide the paddle; clear bricks.",
        "danm8ku.ch8" => "Keys 5/7/8/9 (W A S D) move the ship; survive 8 waves.",
        _ => "",
    }
}
