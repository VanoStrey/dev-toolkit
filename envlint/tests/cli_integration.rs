use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_envlint"))
}

fn temp_project_dir(name: &str) -> PathBuf {
    let mut dir = std::env::temp_dir();
    dir.push(format!("envlint_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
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
fn detects_drift_and_secret_leak_with_strict_exit_2() {
    let dir = temp_project_dir("drift_leak");
    fs::write(dir.join(".env"), "DATABASE_URL=postgres://localhost/app\nUNUSED_VAR=1\n").unwrap();
    fs::write(
        dir.join(".env.example"),
        "DATABASE_URL=postgres://localhost/app\nAPI_KEY=changeme\n",
    )
    .unwrap();
    fs::write(
        dir.join("src/index.ts"),
        "const db = process.env.DATABASE_URL;\nconst key = process.env.API_KEY;\nconst gh = \"ghp_1234567890abcdef1234567890abcdef1234\";\n",
    )
    .unwrap();

    let out = bin()
        .args([dir.to_str().unwrap(), "--json", "--strict"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["missing_in_env"], serde_json::json!(["API_KEY"]));
    assert_eq!(v["unused_in_code"], serde_json::json!(["UNUSED_VAR"]));
    assert_eq!(v["secret_findings"].as_array().unwrap().len(), 1);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn clean_project_exits_zero_with_strict() {
    let dir = temp_project_dir("clean");
    fs::write(dir.join(".env"), "PORT=8080\n").unwrap();
    fs::write(dir.join(".env.example"), "PORT=8080\n").unwrap();
    fs::write(
        dir.join("src/main.rs"),
        "fn main() { let _ = std::env::var(\"PORT\"); }\n",
    )
    .unwrap();

    let out = bin()
        .args([dir.to_str().unwrap(), "--strict"])
        .output()
        .unwrap();
    assert!(out.status.success());

    let _ = fs::remove_dir_all(&dir);
}
