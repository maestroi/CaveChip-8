//! chip8-core: CHIP-8 interpreter core (std-only, no unsafe).

#[derive(Debug)]
pub enum Error {
    BadRom,
}

const DISPLAY_W: usize = 64;
const DISPLAY_H: usize = 32;
const MEM_SIZE: usize = 4096;
const FONT_START: usize = 0x50;

/// Sprite font: 16 glyphs x 5 bytes, 4-wide.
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

pub struct Cpu {
    memory: [u8; MEM_SIZE],
    display: [u8; DISPLAY_W * DISPLAY_H],
    registers: [u8; 16],
    stack: [u16; 16],
    sp: usize,
    i: u16,
    pc: u16,
    dt: u8,
    st: u8,
    keys_held: [bool; 16],
    rand_seed: u32,
    pub quirks_shift_right: bool, // 8xy6/8xy7/8xyE direction quirk: false = right-shift semantics
}

impl Cpu {
    pub fn load(rom: &[u8]) -> Result<Self, Error> {
        if rom.is_empty() || rom.len() + 0x200 > MEM_SIZE {
            return Err(Error::BadRom);
        }
        let mut memory = [0u8; MEM_SIZE];
        memory[FONT_START..FONT_START + FONT.len()].copy_from_slice(&FONT);
        memory[0x200..0x200 + rom.len()].copy_from_slice(rom);
        Ok(Self {
            memory,
            display: [0; DISPLAY_W * DISPLAY_H],
            registers: [0; 16],
            stack: [0; 16],
            sp: 0,
            i: 0,
            pc: 0x200,
            dt: 0,
            st: 0,
            keys_held: [false; 16],
            rand_seed: 0x12345678,
            quirks_shift_right: false,
        })
    }

    fn fetch(&self) -> u16 {
        ((self.memory[self.pc as usize] as u16) << 8) | self.memory[self.pc as usize + 1] as u16
    }

    fn rand(&mut self) -> u8 {
        // xorshift32 — deterministic, std-only.
        self.rand_seed ^= self.rand_seed << 13;
        self.rand_seed ^= self.rand_seed >> 17;
        self.rand_seed ^= self.rand_seed << 5;
        (self.rand_seed >> 24) as u8
    }

    pub fn step(&mut self) {
        let op = self.fetch();
        let x = ((op >> 8) & 0xF) as usize;
        let y = ((op >> 4) & 0xF) as usize;
        self.pc = self.pc.wrapping_add(2);
        match op & 0xF000 {
            0x0000 => {
                if op == 0x00E0 {
                    self.display = [0; DISPLAY_W * DISPLAY_H];
                } else if op == 0x00EE && self.sp > 0 {
                    self.sp -= 1;
                    self.pc = self.stack[self.sp];
                }
                // other 0nnn: ignore
            }
            0x1000 => self.pc = op & 0x0FFF,
            0x2000 => {
                if self.sp < 16 {
                    self.stack[self.sp] = self.pc;
                    self.sp += 1;
                }
                self.pc = op & 0x0FFF;
            }
            0x3000 => {
                if self.registers[x] == (op & 0xFF) as u8 {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            0x4000 => {
                if self.registers[x] != (op & 0xFF) as u8 {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            0x5000 => {
                if self.registers[x] == self.registers[y] {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            0x6000 => self.registers[x] = (op & 0xFF) as u8,
            0x7000 => self.registers[x] = self.registers[x].wrapping_add((op & 0xFF) as u8),
            0x8000 => match op & 0x000F {
                0x0 => self.registers[x] = self.registers[y],
                0x1 => self.registers[x] |= self.registers[y],
                0x2 => self.registers[x] &= self.registers[y],
                0x3 => self.registers[x] ^= self.registers[y],
                0x4 => {
                    let sum = self.registers[x] as u16 + self.registers[y] as u16;
                    self.registers[0xF] = if sum > 0xFF { 1 } else { 0 };
                    self.registers[x] = sum as u8;
                }
                0x5 => {
                    let d = self.registers[x] as i16 - self.registers[y] as i16;
                    self.registers[0xF] = if self.registers[x] >= self.registers[y] {
                        1
                    } else {
                        0
                    };
                    self.registers[x] = d as u8;
                }
                0x6 => {
                    self.registers[0xF] = self.registers[x] & 1;
                    self.registers[x] >>= 1;
                }
                0x7 => {
                    let d = self.registers[y] as i16 - self.registers[x] as i16;
                    self.registers[0xF] = if self.registers[y] >= self.registers[x] {
                        1
                    } else {
                        0
                    };
                    self.registers[x] = d as u8;
                }
                0xE => {
                    self.registers[0xF] = (self.registers[x] >> 7) & 1;
                    self.registers[x] <<= 1;
                }
                _ => {}
            },
            0x9000 => {
                if self.registers[x] != self.registers[y] {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            0xA000 => self.i = op & 0x0FFF,
            0xB000 => {
                self.pc = self.registers[0] as u16 + (op & 0x0FFF);
            }
            0xC000 => {
                let r = self.rand();
                self.registers[x] = r & (op & 0xFF) as u8;
            }
            0xD000 => {
                let vx = self.registers[x] as usize;
                let vy = self.registers[y] as usize;
                let height = op & 0xF;
                let mut collision = false;
                for row in 0..height as usize {
                    let y = (vy + row) % DISPLAY_H;
                    let sprite_row = self.memory[self.i as usize + row];
                    for col in 0..8 {
                        let bit = (sprite_row >> (7 - col)) & 1;
                        if bit == 0 {
                            continue;
                        }
                        let x = (vx + col) % DISPLAY_W;
                        let idx = y * DISPLAY_W + x;
                        if self.display[idx] != 0 {
                            collision = true;
                        }
                        self.display[idx] = if self.display[idx] != 0 { 0 } else { 1 };
                    }
                }
                self.registers[0xF] = if collision { 1 } else { 0 };
            }
            0xE000 => {
                let key = self.registers[x] as usize;
                let pressed = self.keys_held.get(key).copied().unwrap_or(false);
                let skip = (op & 0x00FF) == 0x9E && pressed || (op & 0x00FF) == 0xA1 && !pressed;
                if skip {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            0xF000 => match op & 0x00FF {
                0x07 => self.registers[x] = self.dt,
                0x15 => self.st = self.registers[x],
                0x18 => self.dt = self.registers[x], // Fx18 sets delay timer; Fx15 sets sound
                0x29 => {
                    self.i = FONT_START as u16 + self.registers[x] as u16 * 5;
                }
                0x33 => {
                    let v = self.registers[x];
                    self.memory[self.i as usize] = v / 100;
                    self.memory[self.i as usize + 1] = (v / 10) % 10;
                    self.memory[self.i as usize + 2] = v % 10;
                }
                0x55 => {
                    for i in 0..=x {
                        self.memory[self.i as usize + i] = self.registers[i];
                    }
                }
                0x65 => {
                    for i in 0..=x {
                        self.registers[i] = self.memory[self.i as usize + i];
                    }
                }
                0x1E => self.i = self.i.wrapping_add(self.registers[x] as u16),
                0x0A => {} // ignore unknown
                _ => {}
            },
            _ => {}
        }
    }

    pub fn tick(&mut self, dt_ms: u64) {
        // ~60 Hz: decrement timers roughly every 16.6 ms of dt
        let steps = dt_ms / 16;
        for _ in 0..steps {
            if self.dt > 0 {
                self.dt -= 1;
            }
            if self.st > 0 {
                self.st -= 1;
            }
        }
    }

    pub fn display(&self) -> &[u8; 64 * 32] {
        &self.display
    }

    pub fn keys(&mut self, held: [bool; 16]) {
        self.keys_held = held;
    }

    pub fn sound_timer(&self) -> u8 {
        self.st
    }

    pub fn dt(&self) -> u8 {
        self.dt
    }
}

pub fn screenshot_ppm(display: &[u8; 64 * 32], path: &std::path::Path) -> std::io::Result<()> {
    use std::io::Write;
    let mut f = std::fs::File::create(path)?;
    write!(f, "P6\n64 32\n255\n")?;
    for &px in display {
        let v = px * 255;
        f.write_all(&[v, v, v])?;
    }
    Ok(())
}
