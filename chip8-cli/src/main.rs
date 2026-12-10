const USAGE: &str = "\
Usage: chip8-cli [OPTIONS] ROM

Options:
  --tui                      Run in terminal UI
  --frames N                 Run N frames then stop
  --screenshot out.ppm       Write final screen as PPM
  --input keys.txt           Scripted key input (\"frame key press|release\")
  --help                     Print this help

Example: chip8-cli --frames 20 --screenshot out.ppm roms/2-ibm-logo.ch8";

fn main() {
    let _machine = chip8_core::Chip8::new();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        std::process::exit(0);
    }
    eprintln!("{USAGE}");
    std::process::exit(2);
}
