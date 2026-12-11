use std::process::Command;

#[test]
fn help_exits_zero() {
    let out = Command::new(env!("CARGO_BIN_EXE_bountyfind"))
        .arg("--help")
        .output()
        .expect("run bountyfind --help");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("bountyfind"));
    assert!(stdout.contains("--min-usd"));
}

#[test]
fn invalid_flag_exits_nonzero() {
    let out = Command::new(env!("CARGO_BIN_EXE_bountyfind"))
        .arg("--unknown-flag")
        .output()
        .expect("run bountyfind --unknown-flag");
    assert!(!out.status.success());
}

#[test]
fn invalid_source_exits_nonzero() {
    let out = Command::new(env!("CARGO_BIN_EXE_bountyfind"))
        .args(["--source", "invalid_src"])
        .output()
        .expect("run bountyfind --source invalid_src");
    assert!(!out.status.success());
}
