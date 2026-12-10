//! CHIP-8 machine: loads a ROM, executes a minimal opcode set, exposes screen/keys.


/// Standard 5x7 font (16 chars x 5 bytes), stored at 0x050.
const FONT: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

/// Quirks configuration. Defaults are the naive CHIP-8 semantics; quirks land in later increments.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    /// When true, 0xDxxx clips sprites at the screen edge instead of wrapping.
    pub clip_display: bool,
    /// When true, 0xF055/0xF065 increment I by X+1 (legacy COSMAC VIP behavior).
    pub load_store_incr: bool,
}

/// One of 16 CHIP-8 keys (nibble 0..=15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    N0,
    N1,
    N2,
    N3,
    N4,
    N5,
    N6,
    N7,
    N8,
    N9,
    NA,
    NB,
    NC,
    ND,
    NE,
    NF,
}

impl Key {
    pub fn nibble(self) -> u8 {
        match self {
            Key::N0 => 0,
            Key::N1 => 1,
            Key::N2 => 2,
            Key::N3 => 3,
            Key::N4 => 4,
            Key::N5 => 5,
            Key::N6 => 6,
            Key::N7 => 7,
            Key::N8 => 8,
            Key::N9 => 9,
            Key::NA => 10,
            Key::NB => 11,
            Key::NC => 12,
            Key::ND => 13,
            Key::NE => 14,
            Key::NF => 15,
        }
    }
}

/// Errors from loading a ROM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// ROM is empty.
    Empty,
    /// ROM exceeds the 4096-byte addressable space (loaded at 0x200).
    TooLarge,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Empty => write!(f, "ROM is empty"),
            Error::TooLarge => write!(f, "ROM too large (max 0x1E00 bytes)"),
        }
    }
}

impl std::error::Error for Error {}

/// Minimal CHIP-8 machine.
#[allow(dead_code)]
pub struct Chip8 {
    memory: [u8; 4096],
    v: [u8; 16],
    i: u16,
    pc: u16,
    stack: [u16; 16],
    sp: u8,
    screen: [u8; 64 * 32],
    keys: [bool; 16],
    delay_timer: u8,
    sound_timer: u8,
    _cfg: Config,
    rng: u32,
}

impl Chip8 {
    /// Load a ROM into memory at 0x200.
    pub fn new(rom: &[u8], cfg: Config) -> Result<Self, Error> {
        if rom.is_empty() {
            return Err(Error::Empty);
        }
        if rom.len() > 0x1000 - 0x200 {
            return Err(Error::TooLarge);
        }
        let mut memory = [0u8; 4096];
        memory[0x050..0x050 + FONT.len()].copy_from_slice(&FONT);
        memory[0x200..0x200 + rom.len()].copy_from_slice(rom);
        Ok(Self {
            memory,
            v: [0; 16],
            i: 0,
            pc: 0x200,
            stack: [0; 16],
            sp: 0,
            screen: [0; 64 * 32],
            keys: [false; 16],
            delay_timer: 0,
            sound_timer: 0,
            _cfg: cfg,
            rng: rom.iter().fold(0x9E3779B9u32, |a, &b| {
                a.wrapping_mul(0x01000193).wrapping_add(b as u32)
            }) | 1,
        })
    }

    /// Execute one instruction.
    pub fn step(&mut self) {
        let opcode =
            (self.memory[self.pc as usize] as u16) << 8 | self.memory[self.pc as usize + 1] as u16;
        let addr = self.pc + 2;
        let x = (opcode >> 8) as u8 & 0x0F;
        let y = (opcode >> 4) as u8 & 0x0F;
        let imm = (opcode & 0x0FFF) as u8;
        let imm12 = opcode & 0x0FFF;
        match opcode {
            o if o & 0xF000 == 0x3000 => {
                if self.v[x as usize] == imm {
                    self.pc = addr + 2;
                } else {
                    self.pc = addr;
                }
            }
            o if o & 0xF000 == 0x4000 => {
                if self.v[x as usize] != imm {
                    self.pc = addr + 2;
                } else {
                    self.pc = addr;
                }
            }
            o if o & 0xF000 == 0x5000 => {
                if self.v[x as usize] == self.v[y as usize] {
                    self.pc = addr + 2;
                } else {
                    self.pc = addr;
                }
            }
            o if o & 0xF000 == 0x6000 => {
                self.v[x as usize] = imm;
                self.pc = addr;
            }
            o if o & 0xF000 == 0x7000 => {
                self.v[x as usize] = self.v[x as usize].wrapping_add(imm);
                self.pc = addr;
            }
            o if o & 0xF000 == 0x9000 => {
                if self.v[x as usize] != self.v[y as usize] {
                    self.pc = addr + 2;
                } else {
                    self.pc = addr;
                }
            }
            o if o & 0xF000 == 0xE000 => {
                let key = self.v[x as usize] & 0x0F;
                let pressed = self.keys[key as usize];
                let skip = match o & 0x00FF {
                    0x009E => pressed,
                    0x00A1 => !pressed,
                    _ => false,
                };
                self.pc = if skip { addr + 2 } else { addr };
            }
            o if o & 0xF000 == 0xC000 => {
                self.v[x as usize] = self.next_rand() & imm;
                self.pc = addr;
            }
            o if o & 0xF000 == 0x8000 => {
                let x = x as usize;
                let y = y as usize;
                match o & 0x000F {
                    0 => {
                        self.v[x] = self.v[y];
                    }
                    1 => {
                        self.v[x] |= self.v[y];
                        self.v[15] = 0;
                    }
                    2 => {
                        self.v[x] &= self.v[y];
                        self.v[15] = 0;
                    }
                    3 => {
                        self.v[x] ^= self.v[y];
                        self.v[15] = 0;
                    }
                    4 => {
                        let sum = self.v[x] as u16 + self.v[y] as u16;
                        self.v[15] = u8::from(sum > 0xFF);
                        self.v[x] = sum as u8;
                    }
                    5 => {
                        let borrow = self.v[x] < self.v[y];
                        self.v[15] = u8::from(!borrow);
                        self.v[x] = self.v[x].wrapping_sub(self.v[y]);
                    }
                    6 => {
                        self.v[15] = self.v[y] & 1;
                        self.v[x] = self.v[y] >> 1;
                    }
                    7 => {
                        // 0x8007: VX = VY - VX; VF = 1 if no borrow (VY >= VX)
                        let borrow = self.v[y] < self.v[x];
                        self.v[15] = u8::from(!borrow);
                        self.v[x] = self.v[y].wrapping_sub(self.v[x]);
                    }
                    0x0E => {
                        self.v[15] = self.v[y] >> 7;
                        self.v[x] = self.v[y] << 1;
                    }
                    _ => {}
                }
                self.pc = addr;
            }
            0x00E0 => {
                self.screen.fill(0);
                self.pc = addr;
            }
            o if o & 0xF000 == 0xA000 => {
                self.i = imm12;
                self.pc = addr;
            }
            o if o & 0xF000 == 0xB000 => {
                self.pc = self.i + self.v[x as usize] as u16;
            }
            o if o & 0xF000 == 0xD000 => {
                let n = opcode & 0x000F;
                let vx = self.v[x as usize] as u16;
                let vy = self.v[y as usize] as u16;
                for row in 0..n {
                    let byte = self.memory[(self.i + row) as usize];
                    for bit in 0..8u8 {
                        if byte & (0x80 >> bit) != 0 {
                            let px = vx + bit as u16;
                            let py = vy + row;
                            if self._cfg.clip_display {
                                if px < 64 && py < 32 {
                                    self.screen[py as usize * 64 + px as usize] ^= 1;
                                }
                            } else {
                                let px = px % 64;
                                let py = py % 32;
                                self.screen[py as usize * 64 + px as usize] ^= 1;
                            }
                        }
                    }
                }
                self.pc = addr;
            }
            o if o & 0xF000 == 0x1000 => {
                self.pc = imm12;
            }
            o if o & 0xF000 == 0x2000 => {
                if self.sp < 16 {
                    self.stack[self.sp as usize] = addr;
                    self.sp += 1;
                }
                self.pc = imm12;
            }
            o if o & 0xF000 == 0xF000 => {
                // 0xF0xx: F0xx with low nibble in {0,7,15,18,55,65}
                match o & 0x00FF {
                    0x07 => {
                        self.v[x as usize] = self.delay_timer;
                        self.pc = addr;
                    }
                    0x15 => {
                        self.delay_timer = self.v[x as usize];
                        self.pc = addr;
                    }
                    0x18 => {
                        self.sound_timer = self.v[x as usize];
                        self.pc = addr;
                    }
                    0x1E => {
                        self.i += self.v[x as usize] as u16;
                        self.pc = addr;
                    }
                    0x1F => {
                        self.v[x as usize] = self.next_rand();
                        self.pc = addr;
                    }
                    0x0A => {
                        if let Some(key) = self.keys.iter().position(|&k| k) {
                            self.v[x as usize] = key as u8;
                            self.pc = addr;
                        } // no key: leave pc unchanged (wait)
                    }
                    0x29 => {
                        self.i = 0x050 + (self.v[x as usize] & 0x0F) as u16 * 5;
                        self.pc = addr;
                    }
                    0x33 => {
                        let val = self.v[x as usize];
                        self.memory[self.i as usize] = val / 100;
                        self.memory[self.i as usize + 1] = (val / 10) % 10;
                        self.memory[self.i as usize + 2] = val % 10;
                        self.pc = addr;
                    }
                    0x55 => {
                        for i in 0..=x {
                            self.memory[(self.i + i as u16) as usize] = self.v[i as usize];
                        }
                        if self._cfg.load_store_incr {
                            self.i += x as u16 + 1;
                        }
                        self.pc = addr;
                    }
                    0x65 => {
                        for i in 0..=x {
                            self.v[i as usize] = self.memory[(self.i + i as u16) as usize];
                        }
                        if self._cfg.load_store_incr {
                            self.i += x as u16 + 1;
                        }
                        self.pc = addr;
                    }
                    _ => {
                        self.pc = addr;
                    }
                }
            }
            0x00EE if self.sp > 0 => {
                self.sp -= 1;
                self.pc = self.stack[self.sp as usize];
            }
            _ => {
                self.pc = addr;
            }
        }
    }

    fn next_rand(&mut self) -> u8 {
        // xorshift32, deterministic seed from ROM bytes
        let mut s = self.rng;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        self.rng = s;
        (s >> 24) as u8
    }

    /// Delay timer value.
    pub fn delay_timer(&self) -> u8 {
        self.delay_timer
    }

    /// Sound timer value.
    pub fn sound_timer(&self) -> u8 {
        self.sound_timer
    }

    /// Index register value.
    pub fn i(&self) -> u16 {
        self.i
    }

    /// Memory byte at address.
    pub fn mem(&self, addr: u16) -> u8 {
        self.memory[addr as usize]
    }

    /// Decrement timers at 60 Hz.
    pub fn tick_timers(&mut self, dt: std::time::Duration) {
        let ticks = (dt.as_nanos() * 60 + 500_000_000) / 1_000_000_000;
        if ticks == 0 {
            return;
        }
        let ticks = ticks.min(u8::MAX as u128) as u8;
        self.delay_timer = self.delay_timer.saturating_sub(ticks);
        self.sound_timer = self.sound_timer.saturating_sub(ticks);
    }

    /// Register x value.
    pub fn v(&self, x: usize) -> u8 {
        self.v[x]
    }

    /// Program counter.
    pub fn pc(&self) -> u16 {
        self.pc
    }

    /// 64x32 screen buffer, 0/1 pixels.
    pub fn screen(&self) -> &[u8; 64 * 32] {
        &self.screen
    }

    /// Latch a key down.
    pub fn key_press(&mut self, key: Key) {
        self.keys[key.nibble() as usize] = true;
    }

    /// Release a key.
    pub fn key_release(&mut self, key: Key) {
        self.keys[key.nibble() as usize] = false;
    }

    /// Whether a key is currently latched down.
    pub fn key_pressed(&self, key: Key) -> bool {
        self.keys[key.nibble() as usize]
    }
}

impl Default for Chip8 {
    fn default() -> Self {
        // Skeleton default: empty machine (no ROM).
        Chip8::new(&[0x00, 0xE0], Config::default()).unwrap()
    }
}
