use chip8_cli::{default_speed_for, key_to_hex, list_roms};

#[test]
fn keypad_map_matches_cosmac_vip() {
    // keyboard row 1: 1 2 3 4 -> hex 1 2 3 C
    assert_eq!(key_to_hex('1'), Some(0x1));
    assert_eq!(key_to_hex('2'), Some(0x2));
    assert_eq!(key_to_hex('3'), Some(0x3));
    assert_eq!(key_to_hex('4'), Some(0xC));
    // row 2: Q W E R -> 4 5 6 D
    assert_eq!(key_to_hex('q'), Some(0x4));
    assert_eq!(key_to_hex('w'), Some(0x5));
    assert_eq!(key_to_hex('e'), Some(0x6));
    assert_eq!(key_to_hex('r'), Some(0xD));
    // row 3: A S D F -> 7 8 9 E
    assert_eq!(key_to_hex('a'), Some(0x7));
    assert_eq!(key_to_hex('s'), Some(0x8));
    assert_eq!(key_to_hex('d'), Some(0x9));
    assert_eq!(key_to_hex('f'), Some(0xE));
    // row 4: Z X C V -> A 0 B F
    assert_eq!(key_to_hex('z'), Some(0xA));
    assert_eq!(key_to_hex('x'), Some(0x0));
    assert_eq!(key_to_hex('c'), Some(0xB));
    assert_eq!(key_to_hex('v'), Some(0xF));
    // upper case too
    assert_eq!(key_to_hex('Q'), Some(0x4));
    assert_eq!(key_to_hex('Z'), Some(0xA));
    // not a key
    assert_eq!(key_to_hex('!'), None);
}

#[test]
fn default_speeds_match_games() {
    assert_eq!(default_speed_for("roms/br8kout.ch8"), 7);
    assert_eq!(default_speed_for("roms/danm8ku.ch8"), 1000);
    assert_eq!(default_speed_for("roms/2-ibm-logo.ch8"), 15);
    assert_eq!(default_speed_for("/tmp/whatever.ch8"), 15);
}

#[test]
fn lists_roms_in_directory() {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../roms");
    let roms = list_roms(&dir);
    assert!(roms.len() >= 9, "expected at least 9 ROMs, got {roms:?}");
    assert!(roms
        .iter()
        .all(|p| p.extension().map(|e| e == "ch8").unwrap_or(false)));
}
