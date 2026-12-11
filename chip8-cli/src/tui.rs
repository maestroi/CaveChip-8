//! Terminal UI: full-screen list + game screen (half-block render, status line).
//! std + libc only; raw mode via termios.

use crate::{default_speed_for, howto_for, key_to_hex, list_roms, render::render_screen};
use chip8_core::Emulator;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

pub const ENTER_ALT: &str = "\x1b[?1049h\x1b[2J\x1b[H\x1b[?25l";
pub const LEAVE_ALT: &str = "\x1b[?25h\x1b[0m\x1b[?1049l";

pub struct RawMode {
    orig: libc::termios,
}

impl RawMode {
    pub fn enter() -> Option<RawMode> {
        unsafe {
            let mut orig: libc::termios = std::mem::zeroed();
            if libc::tcgetattr(0, &mut orig) != 0 {
                return None;
            }
            let mut raw = orig;
            libc::cfmakeraw(&mut raw);
            if libc::tcsetattr(0, libc::TCSANOW, &raw) != 0 {
                return None;
            }
            Some(RawMode { orig })
        }
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        unsafe {
            libc::tcsetattr(0, libc::TCSANOW, &self.orig);
        }
    }
}

pub struct Stdin {
    buf: [u8; 256],
}

impl Stdin {
    pub fn new() -> Stdin {
        Stdin { buf: [0; 256] }
    }

    pub fn poll(&mut self, timeout: Duration) -> Vec<u8> {
        let mut pfd = libc::pollfd {
            fd: 0,
            events: libc::POLLIN,
            revents: 0,
        };
        let r = unsafe { libc::poll(&mut pfd, 1, timeout.as_millis() as i32) };
        if r <= 0 {
            return Vec::new();
        }
        let n = unsafe {
            libc::read(
                0,
                self.buf.as_mut_ptr() as *mut libc::c_void,
                self.buf.len(),
            )
        };
        if n <= 0 {
            return Vec::new();
        }
        self.buf[..n as usize].to_vec()
    }
}

impl Default for Stdin {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyEvent {
    Char(char),
    Esc,
    Enter,
    Up,
    Down,
    Other,
}

pub(crate) fn read_key(stdin: &mut Stdin) -> Option<KeyEvent> {
    let bytes = stdin.poll(Duration::from_millis(20));
    if bytes.is_empty() {
        return None;
    }
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == 0x1B {
            if i + 1 < bytes.len() && bytes[i + 1] == b'[' {
                if i + 2 < bytes.len() {
                    let c = bytes[i + 2];
                    return Some(match c {
                        b'A' => KeyEvent::Up,
                        b'B' => KeyEvent::Down,
                        _ => KeyEvent::Other,
                    });
                }
                i += 2;
                continue;
            }
            return Some(KeyEvent::Esc);
        }
        if b == b'\r' || b == b'\n' {
            return Some(KeyEvent::Enter);
        }
        if b == 0x7F || b == 0x08 {
            return Some(KeyEvent::Other);
        }
        if (0x20..=0x7E).contains(&b) {
            return Some(KeyEvent::Char(b as char));
        }
        i += 1;
    }
    None
}

fn status_line(keys: &[bool; 16], beep: bool) -> String {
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
    let mut s = String::new();
    if !pressed.is_empty() {
        s.push_str(&format!(" keys {}", pressed));
    }
    if beep {
        s.push_str("  beep");
    }
    s.push_str("  |  P pause  |  Esc back/quit");
    s
}

fn draw_frame(screen: &[bool; 64 * 32], status: &str) {
    let mut out = String::new();
    out.push_str("\x1b[H");
    out.push_str(&render_screen(screen));
    out.push_str("\x1b[17;1H\x1b[K");
    out.push_str(status);
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(out.as_bytes());
    let _ = stdout.flush();
}

/// Run one game screen until Esc/q. Returns true to stay in list, false to quit.
pub(crate) fn run_game(path: &Path, stdin: &mut Stdin) -> bool {
    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(_) => return false,
    };
    let mut emu = match Emulator::load(&data) {
        Ok(e) => e,
        Err(_) => return false,
    };
    emu.set_speed(default_speed_for(path.to_str().unwrap_or("")));
    let mut keys = [false; 16];
    let mut last = Instant::now();
    loop {
        if let Some(ev) = read_key(stdin) {
            match ev {
                KeyEvent::Esc => return true,
                KeyEvent::Char('q') | KeyEvent::Char('Q') => return true,
                KeyEvent::Char(c) => {
                    if let Some(k) = key_to_hex(c) {
                        keys[k as usize] = true; // held until next press/Esc
                    }
                }
                _ => {}
            }
        }
        let screen = emu.screen();
        let status = status_line(&keys, emu.sound_on());
        draw_frame(&screen, &status);
        let elapsed = last.elapsed();
        if elapsed < Duration::from_millis(16) {
            std::thread::sleep(Duration::from_millis(16) - elapsed);
        }
        last = Instant::now();
        emu.step_frame(&keys);
    }
}

fn draw_list(roms: &[PathBuf], selected: usize) {
    let mut out = String::new();
    out.push_str("\x1b[H\x1b[2J");
    out.push_str("chip8-8 — select a ROM (arrows + Enter), Esc/q quits\n\n");
    for (i, p) in roms.iter().enumerate() {
        let name = p
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let howto = howto_for(&name);
        if i == selected {
            out.push_str(&format!("\x1b[7m  {}\x1b[0m\n      {}\n", name, howto));
        } else {
            out.push_str(&format!("  {}\n      {}\n", name, howto));
        }
    }
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(out.as_bytes());
    let _ = stdout.flush();
}

pub fn run_list(dir: &Path) -> ExitCode {
    let roms = list_roms(dir);
    if roms.is_empty() {
        eprintln!("error: no ROMs found in {}", dir.display());
        return ExitCode::from(1);
    }
    let mut selected = 0usize;
    let mut stdin = Stdin::new();
    let _raw = RawMode::enter();
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(ENTER_ALT.as_bytes());
    let _ = stdout.flush();
    drop(stdout);

    loop {
        draw_list(&roms, selected);
        if let Some(ev) = read_key(&mut stdin) {
            match ev {
                KeyEvent::Up => selected = selected.saturating_sub(1),
                KeyEvent::Down => selected = (selected + 1) % roms.len(),
                KeyEvent::Enter => {
                    let path = roms[selected].clone();
                    let _stay = run_game(&path, &mut stdin);
                }
                KeyEvent::Esc => break,
                KeyEvent::Char('q') | KeyEvent::Char('Q') => break,
                _ => {}
            }
        } else {
            std::thread::sleep(Duration::from_millis(16));
        }
    }
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(LEAVE_ALT.as_bytes());
    let _ = stdout.flush();
    ExitCode::SUCCESS
}

/// Standalone game screen for a ROM passed on the command line.
pub fn run_standalone(path: &Path) -> ExitCode {
    let mut stdin = Stdin::new();
    let _raw = RawMode::enter();
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(ENTER_ALT.as_bytes());
    let _ = stdout.flush();
    let _stay = run_game(path, &mut stdin);
    let _ = stdout.write_all(LEAVE_ALT.as_bytes());
    let _ = stdout.flush();
    ExitCode::SUCCESS
}
