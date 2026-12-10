use chip8_core::Cpu;

#[test]
fn renders_half_block_lines_exact() {
    let mut cpu = Cpu::new();
    // 2x2 block of pixels: (0,0)(1,0) top row; (0,1)(1,1) bottom row
    cpu.screen[0] = true;
    cpu.screen[1] = false;
    cpu.screen[64] = true;
    cpu.screen[65] = false;
    let out = cpu.render_half_blocks();
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 16, "32px / 2 per cell = 16 rows");
    // first line: cell(0): top=on, bottom=on -> '█'; cell(1): top=off, bottom=off -> ' '
    assert_eq!(
        lines[0],
        "█".to_string() + &" ".repeat(63),
        "exact first row"
    );
    // last row of cells: row 15 -> pixels y=30,31 (both off) -> all spaces
    assert!(lines[15].trim().is_empty());
    // rows 1..15 are all spaces
    assert!(lines[1..15].iter().all(|l| l.trim().is_empty()));
}

#[test]
fn render_exact_pattern_with_top_only_and_bottom_only() {
    let mut cpu = Cpu::new();
    cpu.screen[0] = true; // cell(0,0) top only
    cpu.screen[65] = true; // bottom pixel of cell(1,0)
    let out = cpu.render_half_blocks();
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(
        lines[0].chars().next().unwrap(),
        '▀',
        "top-only cell -> '▀'"
    );
    assert_eq!(
        lines[0].chars().nth(1).unwrap(),
        '▄',
        "bottom-only cell -> '▄'"
    );
}

#[test]
fn blank_screen_renders_empty_cells() {
    let cpu = Cpu::new();
    let out = cpu.render_half_blocks();
    assert_eq!(out.lines().count(), 16);
    assert!(out.trim().is_empty());
}
