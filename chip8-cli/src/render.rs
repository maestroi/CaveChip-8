//! Half-block rendering: 64x32 pixel grid -> 64 columns x 16 rows of `▀▄█`.

use chip8_core::{SCREEN_H, SCREEN_W};

pub fn render_screen(screen: &[bool; SCREEN_W * SCREEN_H]) -> String {
    let mut out = String::new();
    for row in 0..SCREEN_H / 2 {
        for col in 0..SCREEN_W {
            let top = screen[(row * 2) * SCREEN_W + col];
            let bottom = screen[(row * 2 + 1) * SCREEN_W + col];
            let c = match (top, bottom) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            };
            out.push(c);
        }
        out.push('\n');
    }
    out
}

/// Status line: pressed keys, beep marker, pause, Esc hint.
pub fn status_line(keys: &[bool; 16], beep: bool) -> String {
    let mut s = String::new();
    let mut pressed = String::new();
    for (k, &down) in keys.iter().enumerate() {
        if down {
            let c = if k < 10 {
                (b'0' + k as u8) as char
            } else {
                (b'A' + (k - 10) as u8) as char
            };
            pressed.push(c);
        }
    }
    if !pressed.is_empty() {
        s.push_str(&format!(" keys {}", pressed));
    }
    if beep {
        s.push_str("  beep");
    }
    s.push_str("  |  P pause  |  Esc back/quit");
    s
}
