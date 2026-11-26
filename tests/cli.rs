use std::process::Command;

#[test]
fn redirected_output_is_plain() {
    let output = Command::new(env!("CARGO_BIN_EXE_meowfetch"))
        .output()
        .expect("launch meowfetch");
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).expect("UTF-8 output");
    assert!(text.contains("/\\_/\\"));
    assert!(text.contains("OS:"));
    assert!(text.contains("KERNEL:"));
    assert!(text.contains("MEMORY:"));
    assert!(!text.contains('\x1b'));
}

#[test]
fn invalid_argument_fails() {
    let output = Command::new(env!("CARGO_BIN_EXE_meowfetch"))
        .arg("--not-an-option")
        .output()
        .expect("launch meowfetch");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown argument"));
}

#[test]
fn version_is_available() {
    let output = Command::new(env!("CARGO_BIN_EXE_meowfetch"))
        .arg("--version")
        .output()
        .expect("launch meowfetch");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "meowfetch 0.1.0"
    );
}
