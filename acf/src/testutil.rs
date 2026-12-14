//! Tiện ích cho test (AC-2, SR-11): thư mục tạm và repo git tạm.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static N: AtomicUsize = AtomicUsize::new(0);

/// Một thư mục tạm mới, có các tệp cho trước.
pub fn dir(files: &[(&str, &str)]) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "checks-test-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    write(&d, files);
    d
}

pub fn write(root: &Path, files: &[(&str, &str)]) {
    for (p, t) in files {
        let f = root.join(p);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, t).unwrap();
    }
}

pub fn git(root: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?}");
}

/// Repo git tạm với một commit đầu chứa các tệp cho trước.
pub fn repo(files: &[(&str, &str)]) -> PathBuf {
    let d = dir(files);
    git(&d, &["init", "-q", "-b", "base"]);
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "đầu"]);
    d
}
