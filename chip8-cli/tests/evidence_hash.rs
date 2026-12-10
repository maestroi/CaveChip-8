use std::process::Command;

#[test]
fn evidence_asserts_exact_logo_hash() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = Command::new("sh")
        .arg("scripts/evidence.sh")
        .current_dir(&dir)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "evidence.sh must exit 0\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert!(
        stdout.contains("hash=0xc5ca8a7e88b3f661"),
        "evidence.sh must print the exact logo frame hash\nstdout: {stdout}"
    );
}
