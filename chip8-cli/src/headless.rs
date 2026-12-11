//! Headless runner: no terminal, no sleep; writes PPM screenshot.

use chip8_core::Emulator;
use std::fs;
use std::path::PathBuf;

pub fn parse_keys(path: &PathBuf) -> Vec<(usize, u8, bool)> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut events = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 {
            if let (Ok(f), Ok(k)) = (parts[0].parse::<usize>(), parts[1].parse::<u8>()) {
                let press = parts[2] != "release" && parts[2] != "off";
                events.push((f, k, press));
            }
        }
    }
    events
}

pub fn write_ppm(path: &PathBuf, screen: &[bool; 64 * 32]) -> Result<(), std::io::Error> {
    let mut out = Vec::new();
    out.extend_from_slice(b"P6\n64 32\n255\n");
    for &p in screen {
        let v = if p { 255 } else { 0 };
        out.extend_from_slice(&[v, v, v]);
    }
    fs::write(path, &out)
}

pub fn run(emu: &mut Emulator, frames: usize, keys: &[(usize, u8, bool)]) {
    for frame in 0..frames {
        let mut k = [false; 16];
        for &(f, kk, press) in keys {
            if f <= frame {
                k[kk as usize & 0xF] = press;
            }
        }
        emu.step_frame(&k);
    }
}
