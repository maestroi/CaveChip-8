//! CHIP-8 emulator core (no I/O).
//!
//! 64x32 display, Octo quirks off (standard semantics), Timendus keypad map.

/// Number of instructions executed per frame by default.
pub const DEFAULT_SPEED: usize = 15;

pub const SCREEN_W: usize = 64;
pub const SCREEN_H: usize = 32;

/// Frame outcome info returned by `step_frame`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameInfo {
    /// Instructions executed this frame.
    pub instrs: usize,
    /// Whether the sound timer was on at the end of the frame.
    pub sound: bool,
}

/// Errors from loading a ROM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Empty,
    TooLarge,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Empty => write!(f, "empty ROM"),
            Error::TooLarge => write!(f, "ROM too large (max 0x1E00 bytes)"),
        }
    }
}

impl std::error::Error for Error {}

const FONT: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, 0x20, 0x60, 0x20, 0x20, 0x70, 0xF0, 0x10, 0xF0, 0x80, 0xF0, 0xF0,
    0x10, 0xF0, 0x10, 0xF0, 0x90, 0x90, 0xF0, 0x10, 0x10, 0xF0, 0x80, 0xF0, 0x10, 0xF0, 0xF0, 0x80,
    0xF0, 0x90, 0xF0, 0xF0, 0x10, 0x20, 0x40, 0x40, 0xF0, 0x90, 0xF0, 0x90, 0xF0, 0xF0, 0x90, 0xF0,
    0x10, 0xF0, 0xF0, 0x90, 0xF0, 0x90, 0x90, 0xE0, 0x90, 0xE0, 0x90, 0xE0, 0xF0, 0x80, 0x80, 0x80,
    0xF0, 0xE0, 0x90, 0x90, 0x90, 0xE0, 0xF0, 0x80, 0xF0, 0x80, 0xF0, 0xF0, 0x80, 0xF0, 0x80, 0x80,
];

pub struct Emulator {
    mem: [u8; 0x1000],
    rng: u32,
    v: [u8; 16],
    i: usize,
    pc: usize,
    stack: Vec<usize>,
    delay: u8,
    sound: u8,
    screen: [bool; SCREEN_W * SCREEN_H],
    keys: [bool; 16],
    speed: usize,
    halted: bool,
}

impl Emulator {
    /// Load a ROM. Valid ROMs are 1..=0x1E00 bytes; loaded at 0x200.
    pub fn load(rom: &[u8]) -> Result<Self, Error> {
        if rom.is_empty() {
            return Err(Error::Empty);
        }
        if rom.len() > 0x1E00 {
            return Err(Error::TooLarge);
        }
        let mut mem = [0u8; 0x1000];
        mem[0x050..0x050 + FONT.len()].copy_from_slice(&FONT);
        mem[0x200..0x200 + rom.len()].copy_from_slice(rom);
        Ok(Emulator {
            mem,
            rng: 0x12345678,
            v: [0; 16],
            i: 0,
            pc: 0x200,
            stack: Vec::new(),
            delay: 0,
            sound: 0,
            screen: [false; SCREEN_W * SCREEN_H],
            keys: [false; 16],
            speed: DEFAULT_SPEED,
            halted: false,
        })
    }

    /// Set instructions executed per frame.
    pub fn set_speed(&mut self, speed: usize) {
        self.speed = speed.max(1);
    }

    /// Set the keypad state (16 bits, hex 0..F).
    pub fn set_keys(&mut self, keys: &[bool; 16]) {
        self.keys = *keys;
    }

    pub fn screen(&self) -> [bool; SCREEN_W * SCREEN_H] {
        self.screen
    }

    pub fn sound_on(&self) -> bool {
        self.sound > 0
    }

    pub fn delay_timer(&self) -> u8 {
        self.delay
    }

    pub fn sound_timer(&self) -> u8 {
        self.sound
    }

    pub fn status_line(&self) -> String {
        let mut s = String::new();
        // pressed keys shown as hex chars
        for (k, &down) in self.keys.iter().enumerate() {
            if down {
                let c = if k < 10 {
                    (b'0' + k as u8) as char
                } else {
                    (b'A' + (k - 10) as u8) as char
                };
                s.push(c);
            }
        }
        if !s.is_empty() {
            s.push(' ');
        }
        if self.sound > 0 {
            s.push_str("beep ");
        }
        s.push_str("P pause");
        s
    }

    fn fetch(&self) -> u16 {
        let hi = self.mem[self.pc & 0xFFF] as u16;
        let lo = self.mem[(self.pc + 1) & 0xFFF] as u16;
        (hi << 8) | lo
    }

    fn step(&mut self) {
        let opcode = self.fetch();
        self.pc = (self.pc + 2) & 0xFFF;
        let x = ((opcode >> 8) & 0xF) as usize;
        let y = ((opcode >> 4) & 0xF) as usize;
        let n = (opcode & 0xFF) as u8;
        let nnnn = (opcode & 0x0FFF) as usize;

        match opcode & 0xF000 {
            0x0000 => {
                if opcode == 0x00E0 {
                    self.screen = [false; SCREEN_W * SCREEN_H];
                } else if opcode == 0x00EE {
                    if let Some(ret) = self.stack.pop() {
                        self.pc = ret;
                    }
                } else if opcode == 0x00FF {
                    self.halted = true;
                } else if nnnn == 0x00E0 || nnnn == 0x00EE {
                    // handled above
                }
            }
            0x1000 => self.pc = nnnn,
            0x2000 => {
                if self.stack.len() < 16 {
                    self.stack.push(self.pc);
                    self.pc = nnnn;
                }
            }
            0x3000 => {
                if self.v[x] == n {
                    self.pc = (self.pc + 2) & 0xFFF;
                }
            }
            0x4000 => {
                if self.v[x] != n {
                    self.pc = (self.pc + 2) & 0xFFF;
                }
            }
            0x5000 => {
                if self.v[x] == self.v[y] {
                    self.pc = (self.pc + 2) & 0xFFF;
                }
            }
            0x6000 => self.v[x] = n,
            0x7000 => {
                self.v[x] = self.v[x].wrapping_add(n);
            }
            0x8000 => match opcode & 0x000F {
                0x0 => self.v[x] = self.v[y],
                0x1 => self.v[x] |= self.v[y],
                0x2 => self.v[x] ^= self.v[y],
                0x3 => self.v[x] &= self.v[y],
                0x4 => {
                    let sum = self.v[x] as u16 + self.v[y] as u16;
                    self.v[x] = sum as u8;
                    self.v[0xF] = if sum > 0xFF { 1 } else { 0 };
                }
                0x5 => {
                    self.v[0xF] = if self.v[x] >= self.v[y] { 1 } else { 0 };
                    self.v[x] = self.v[x].wrapping_sub(self.v[y]);
                }
                0x6 => {
                    self.v[0xF] = self.v[x] & 0x1;
                    self.v[x] >>= 1;
                }
                0x7 => {
                    self.v[0xF] = if self.v[y] > self.v[x] { 1 } else { 0 };
                    self.v[x] = self.v[y].wrapping_sub(self.v[x]);
                }
                0xE => {
                    self.v[0xF] = self.v[x] >> 7;
                    self.v[x] <<= 1;
                }
                _ => {}
            },
            0x9000 => {
                if self.v[x] != self.v[y] {
                    self.pc = (self.pc + 2) & 0xFFF;
                }
            }
            0xA000 => self.i = nnnn,
            0xB000 => self.pc = nnnn.wrapping_add(self.v[0] as usize),
            0xC000 => {
                // xorshift32 PRNG, deterministic per-instance seed.
                let mut h = self.rng;
                h ^= h << 13;
                h ^= h >> 17;
                h ^= h << 5;
                self.rng = h;
                self.v[x] = (h >> 24) as u8 & n;
            }
            0xD000 => {
                // sprite height is the low 4 bits of the opcode (Octo/CHIP-8)
                let h = (opcode & 0x0F) as usize;
                let x0 = self.v[x] as usize % SCREEN_W;
                let y0 = self.v[y] as usize % SCREEN_H;
                let mut vf = 0u8;
                for row in 0..h {
                    let sy = y0 + row;
                    if sy >= SCREEN_H {
                        break;
                    }
                    let byte = self.mem[(self.i + row) & 0xFFF];
                    for col in 0..8 {
                        let sx = x0 + col;
                        if sx >= SCREEN_W {
                            break;
                        }
                        let bit = (byte >> (7 - col)) & 1;
                        let idx = sy * SCREEN_W + sx;
                        if bit == 1 {
                            if self.screen[idx] {
                                vf = 1;
                            }
                            self.screen[idx] = !self.screen[idx];
                        } else {
                            self.screen[idx] = false;
                        }
                    }
                }
                self.v[0xF] = vf;
            }
            0xE000 => {
                let pressed = self.keys[self.v[x] as usize & 0xF];
                if (opcode & 0x00FF == 0x009E && pressed) || (opcode & 0x00FF == 0x00A1 && !pressed)
                {
                    self.pc = (self.pc + 2) & 0xFFF;
                }
            }
            0xF000 => match opcode & 0x00FF {
                0x07 => self.v[x] = self.delay,
                0x0A => {
                    // Wait for keypress (non-blocking in headless: check current state)
                    let mut found = None;
                    for (k, &down) in self.keys.iter().enumerate() {
                        if down {
                            found = Some(k);
                            break;
                        }
                    }
                    if let Some(k) = found {
                        self.v[x] = k as u8;
                    } else {
                        self.pc -= 2;
                    }
                }
                0x15 => self.delay = self.v[x],
                0x18 => self.sound = self.v[x],
                0x1E => {
                    let sum = self.v[x] as u16 + self.v[0xF] as u16;
                    self.i = (sum & 0xFFF) as usize;
                    self.v[0xF] = if sum > 0xFFF { 1 } else { 0 };
                }
                0x29 => {
                    self.i = 0x50 + (self.v[x] as usize & 0xF) * 5;
                }
                0x33 => {
                    let n2 = self.v[x];
                    self.v[x] = n2 / 100;
                    self.v[(x + 1) & 0xF] = (n2 / 10) % 10;
                    self.v[(x + 2) & 0xF] = n2 % 10;
                }
                0x55 => {
                    for r in 0..=x {
                        self.mem[(self.i + r) & 0xFFF] = self.v[r];
                    }
                    self.i = (self.i + x + 1) & 0xFFF;
                }
                0x65 => {
                    for r in 0..=x {
                        self.v[r] = self.mem[(self.i + r) & 0xFFF];
                    }
                    self.i = (self.i + x + 1) & 0xFFF;
                }
                _ => {}
            },
            _ => {}
        }
    }

    /// Run one frame: execute `speed` instructions, then tick timers once.
    pub fn step_frame(&mut self, keys: &[bool; 16]) -> FrameInfo {
        self.keys = *keys;
        let mut instrs = 0;
        while instrs < self.speed && !self.halted {
            let before = self.pc;
            self.step();
            if self.pc == before {
                // 0x0A with no key: pc went back, we must not spin forever.
                // Treat as executed-and-waiting: stop the frame.
                break;
            }
            instrs += 1;
        }
        // Timers tick once per frame (60 Hz).
        if self.delay > 0 {
            self.delay -= 1;
        }
        if self.sound > 0 {
            self.sound -= 1;
        }
        FrameInfo {
            instrs,
            sound: self.sound > 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke() {
        assert!(Emulator::load(&[0x00, 0xE0]).is_ok());
    }
}
