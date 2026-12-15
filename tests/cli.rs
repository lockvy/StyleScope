use std::{
    fs,
    process::{Command, Output},
};
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_stylescope"))
        .args(args)
        .output()
        .unwrap()
}
const FIXTURE: &str = "tests/fixtures/upstream.css";
#[test]
fn json() {
    let out = run(&[FIXTURE, "-f", "json"]);
    let r: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(r["metrics"]["selectors"], 11);
}
#[test]
fn difference() {
    let o = run(&["tests/fixtures", "--before", FIXTURE, "-f", "csv"]);
    assert!(String::from_utf8(o.stdout).unwrap().contains("rules,12,+0"))
}
#[test]
fn invalid() {
    assert_eq!(run(&["missing-file.css"]).status.code(), Some(1))
}
#[test]
fn html() {
    let out = run(&[FIXTURE, "-f", "html"]);
    assert!(out.stdout.starts_with(b"<!doctype html>"))
}
#[test]
fn pdf() {
    let out = run(&[FIXTURE, "-f", "pdf"]);
    assert!(out.stdout.starts_with(b"%PDF-1.4"));
    assert!(out.stdout.ends_with(b"%%EOF\n"))
}
#[test]
fn snapshot_cache_budget() {
    let root = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!(
            "stylescope-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
    fs::create_dir(&root).unwrap();
    fs::write(root.join("style.css"), "b{color:red}").unwrap();
    fs::write(root.join("limits.json"), r#"{"rules":0}"#).unwrap();
    let invoke = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_stylescope"))
            .current_dir(&root)
            .args(args)
            .output()
            .inspect(|o| eprintln!("{}", String::from_utf8_lossy(&o.stderr)))
            .unwrap()
    };
    assert_eq!(
        invoke(&[".", "--cache", "--save", "old", "--budget", "limits.json"])
            .status
            .code(),
        Some(2)
    );
    assert!(
        String::from_utf8(invoke(&["--history"]).stdout)
            .unwrap()
            .contains("old.json")
    );
    assert!(
        invoke(&[".", "--cache", "--before", ".stylescope/history/old.json"])
            .status
            .success()
    );
    assert!(!invoke(&[".", "--save", "old"]).status.success());
    fs::remove_dir_all(root).unwrap();
}
