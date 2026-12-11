use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_doccheck"))
}

fn temp_docs_dir(name: &str) -> PathBuf {
    let mut dir = std::env::temp_dir();
    dir.push(format!("doccheck_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("docs")).unwrap();
    dir
}

#[test]
fn help_exits_zero() {
    let out = bin().arg("--help").output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("USAGE:"));
    assert!(stdout.contains("--strict"));
}

#[test]
fn reports_broken_link_and_anchor_with_strict_exit_2() {
    let dir = temp_docs_dir("broken");
    fs::write(
        dir.join("README.md"),
        "# Intro\n\nSee [setup](docs/guide.md#install), [bad anchor](docs/guide.md#missing), and [gone](nope.md).\n",
    )
    .unwrap();
    fs::write(dir.join("docs/guide.md"), "## Install\n\nReady.\n").unwrap();

    let out = bin()
        .args([dir.to_str().unwrap(), "--json", "--strict"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));

    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["files_scanned"], 2);
    assert_eq!(v["links_checked"], 3);
    assert_eq!(v["broken_links"].as_array().unwrap().len(), 2);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn clean_docs_exit_zero_with_strict() {
    let dir = temp_docs_dir("clean");
    fs::write(
        dir.join("README.md"),
        "# Home\n\nJump to [Home](#home) or [Guide](docs/guide.md#usage).\n",
    )
    .unwrap();
    fs::write(dir.join("docs/guide.md"), "## Usage\n\nOk.\n").unwrap();

    let out = bin()
        .args([dir.to_str().unwrap(), "--strict"])
        .output()
        .unwrap();
    assert!(out.status.success());

    let _ = fs::remove_dir_all(&dir);
}
