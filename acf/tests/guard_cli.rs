//! Chạy thẳng tệp `guard` (SR-2, SR-3, SR-17; AC-1): mã thoát và đầu ra của từng lệnh con.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const OWNERS: &str = "/choices.md @chu\n/problem-space/requirements.md @chu\n/architecture-characteristics.md @chu\n\
/acf/sr-map.toml @chu\n/acf/mutants.toml @chu\n/acf/guard/ @chu\n/acf/Cargo.toml @chu\n/.claude/settings.json @chu\n/.github/ @chu\n";
const PROTECTION: &str = r#"{"required_status_checks": {"contexts": ["unit-tests", "guard", "proof1", "mutants"]}, "enforce_admins": true,
"require_code_owner_reviews": true, "dismiss_stale_reviews": true, "allow_force_pushes": false, "allow_deletions": false}"#;

fn repo(name: &str, owners: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("guard-cli-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join(".github")).unwrap();
    std::fs::write(d.join(".github/CODEOWNERS"), owners).unwrap();
    std::fs::write(d.join(".github/branch-protection.json"), PROTECTION).unwrap();
    std::fs::write(d.join(".github/public-names.txt"), ".github\nchoices.md\n").unwrap();
    std::fs::write(d.join("choices.md"), "x").unwrap();
    let git = |a: &[&str]| {
        assert!(Command::new("git")
            .arg("-C")
            .arg(&d)
            .args(a)
            .output()
            .unwrap()
            .status
            .success())
    };
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    d
}

fn guard(args: &[&str], root: &Path, stdin: &str) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_guard"))
        .args(args)
        .env("CLAUDE_PROJECT_DIR", root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    c.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    let o = c.wait_with_output().unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8_lossy(&o.stdout).into(),
        String::from_utf8_lossy(&o.stderr).into(),
    )
}

#[test]
fn check_xanh_va_do() {
    let ok = repo("ok", OWNERS);
    let (code, out, _) = guard(&["check", ok.to_str().unwrap()], &ok, "");
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("R-2 guard: green"));
    let bad = repo("bad", &OWNERS.replace("/choices.md @chu\n", ""));
    let (code, out, _) = guard(&["check", bad.to_str().unwrap()], &bad, "");
    assert_eq!(code, 1);
    assert!(out.contains("RED   AC-1: `choices.md` is not locked by CODEOWNERS"));
}

#[test]
fn hook_va_write() {
    let d = repo("hook", OWNERS);
    let path = d.join("choices.md").to_string_lossy().replace('\\', "\\\\");
    let (code, out, _) = guard(
        &["hook"],
        &d,
        &format!(r#"{{"tool_input": {{"file_path": "{path}"}}}}"#),
    );
    assert_eq!(code, 0);
    assert!(out.starts_with(r#"{"hookSpecificOutput": {"hookEventName": "PreToolUse", "additionalContext": "Warning (SR-3)"#), "{out}");
    let (code, out, _) = guard(
        &["hook"],
        &d,
        r#"{"tool_input": {"file_path": "README.md"}}"#,
    );
    assert_eq!((code, out.as_str()), (0, ""));
    let (code, _, err) = guard(&["write", d.to_str().unwrap(), "choices.md"], &d, "");
    assert_eq!(code, 0);
    assert!(err.contains("Warning (SR-3): `choices.md`"));
    let (code, _, err) = guard(&["sai"], &d, "");
    assert_eq!(code, 2);
    assert!(err.contains("Usage"));
    // `write` thiếu đường dẫn thì là cách gọi sai, không phải lỗi chạy.
    let (code, _, err) = guard(&["write", d.to_str().unwrap()], &d, "");
    assert_eq!(code, 2);
    assert!(err.contains("Usage"));
}

#[test]
fn sr_map_them_va_bo() {
    let d = repo("srmap", OWNERS);
    let git = |a: &[&str]| {
        assert!(Command::new("git")
            .arg("-C")
            .arg(&d)
            .args(a)
            .output()
            .unwrap()
            .status
            .success())
    };
    std::fs::create_dir_all(d.join("acf")).unwrap();
    std::fs::write(d.join("acf/sr-map.toml"), "[SR-1]\nchecks = [\"a.rs\"]\n").unwrap();
    git(&["-c", "user.email=t@t", "-c", "user.name=t", "add", "-A"]);
    git(&[
        "-c",
        "user.email=t@t",
        "-c",
        "user.name=t",
        "commit",
        "-qm",
        "đầu",
    ]);
    git(&["branch", "base"]);
    let root = d.to_str().unwrap();
    let (code, out, _) = guard(&["sr-map", "base", root], &d, "");
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("sr-map: green"));
    std::fs::write(d.join("acf/sr-map.toml"), "[SR-1]\nchecks = []\n").unwrap();
    git(&[
        "-c",
        "user.email=t@t",
        "-c",
        "user.name=t",
        "commit",
        "-qam",
        "bỏ",
    ]);
    let (code, out, _) = guard(&["sr-map", "base", root], &d, "");
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("RED") && out.contains("a.rs"));
    let (code, _, err) = guard(&["sr-map", "khong-co", root], &d, "");
    assert_eq!(code, 2);
    assert!(err.contains("sr-map:"));
    let (code, _, err) = guard(&["sr-map"], &d, "");
    assert_eq!(code, 2);
    assert!(err.contains("Usage"));
}
