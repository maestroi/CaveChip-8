use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
}

// Minimal ROM: set delay=1, wait until delay==0, then draw one pixel.
// With per-frame tick_timers + N steps/frame the timer decrements and the
// frame becomes non-blank; without it the loop never exits and the PPM is blank.
// Layout (loaded at 0x200):
//   0x200: 0x61 0x01   V1 = 1
//   0x202: 0x15 0x01   delay = V1 (= 1)
//   0x204: 0xF0 0x07   V0 = delay
//   0x206: 0x90 0x01   skip if V0 != V1
//   0x208: 0x12 0x04   jump 0x204 (loop)
//   0x20A: 0xA2 0x00   I = 0x200
//   0x20C: 0xD0 0x11   draw 1 sprite at x=0, y=1 (sprite data at I=0x200)
fn write_wait_timer_rom() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("steps-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let rom = dir.join("wait.ch8");
    let bytes = [
        0x61, 0x01, // V1 = 1
        0xF1, 0x15, // delay = V1
        0xF0, 0x07, // V0 = delay
        0x90, 0x11, // skip if V0 != V1
        0x12, 0x04, // jump 0x204
        0xA2, 0x00, // I = 0x200
        0xD0, 0x11, // draw at x=0,y=1, 1 row
    ];
    std::fs::write(&rom, bytes).unwrap();
    rom
}

fn nonblank(ppm: &std::path::Path) -> bool {
    let data = std::fs::read(ppm).unwrap();
    let mut i = 0;
    let mut lines = 0;
    while lines < 2 {
        let nl = data[i..].iter().position(|&b| b == b'\n').unwrap() + i;
        i = nl + 1;
        lines += 1;
    }
    data[i..].chunks(3).any(|p| p[0] != 0)
}

#[test]
fn headless_loop_ticks_timers_and_steps_per_frame() {
    let rom = write_wait_timer_rom();
    let out = rom.with_extension("out.ppm");
    let status = bin()
        .arg("--frames")
        .arg("60")
        .arg("--screenshot")
        .arg(&out)
        .arg(&rom)
        .output()
        .expect("run");
    assert!(
        status.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&status.stderr)
    );
    assert!(
        nonblank(&out),
        "expected a non-blank PPM after the delay timer reached zero"
    );
    let _ = std::fs::remove_file(&out);
    let _ = std::fs::remove_file(&rom);
}
