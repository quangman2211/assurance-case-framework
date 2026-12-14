//! `guard sr-map <nhánh gốc> [gốc]` (C-55): bảng `checks/sr-map.toml` không còn khoá bằng
//! CODEOWNERS, mà do check này giữ. Thay đổi chỉ siết thì xanh: thêm mục, thêm đích. Bỏ một
//! mục hay một đích thì đỏ, trừ khi một commit trong PR có dòng `Choice: C-n` và C-n có
//! trong `choices.md` (tệp khoá, nên dòng đó đã qua chủ dự án duyệt). Có `acf.toml` thì
//! bảng là khoá `sr_map` và `choices.md` nằm trong `dossier` (SR-51).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

pub const SR_MAP: &str = "checks/sr-map.toml";

/// Mục → các đích. Chỉ đọc dạng mà tệp đang dùng: `[MÃ]` rồi `checks = ["…", "…"]`.
pub fn parse(text: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut cur: Option<String> = None;
    // Dòng chú thích và dòng trống không bắt đầu bằng `[` hay `checks`, nên tự bị bỏ qua.
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            cur = Some(name.trim().to_string());
            out.entry(name.trim().to_string()).or_default();
        } else if let (Some(c), Some(rest)) = (&cur, line.strip_prefix("checks")) {
            let targets = out.entry(c.clone()).or_default();
            for part in rest.split('"').skip(1).step_by(2) {
                targets.insert(part.to_string());
            }
        }
    }
    out
}

/// Những gì bản mới bỏ so với bản cũ: mục mất, hoặc đích mất.
pub fn removed(before: &str, after: &str) -> Vec<String> {
    let (a, b) = (parse(before), parse(after));
    let mut out = Vec::new();
    for (k, ts) in &a {
        match b.get(k) {
            None => out.push(format!("removed entry [{k}]")),
            Some(nt) => {
                for t in ts.difference(nt) {
                    out.push(format!("[{k}] removed target `{t}`"));
                }
            }
        }
    }
    out
}

/// Các mã C trong dòng `Choice:` của log mà có trong `choices.md`.
pub fn cited_choices(log: &str, choices: &str) -> BTreeSet<String> {
    let rows: BTreeSet<&str> = choices
        .lines()
        .filter_map(|l| l.strip_prefix('|'))
        .filter_map(|l| l.split('|').next())
        .map(str::trim)
        .collect();
    log.lines()
        .filter_map(|l| l.trim().strip_prefix("Choice:"))
        .flat_map(|s| s.split([',', ' ']))
        .map(str::trim)
        .filter(|c| c.starts_with("C-") && rows.contains(c))
        .map(str::to_string)
        .collect()
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Đỏ của PR `base..HEAD` với `sr-map.toml`.
pub fn sr_map(root: &Path, base: &str) -> Result<Vec<String>, String> {
    let cfg = crate::acftoml::load(root)?;
    let map = cfg
        .as_ref()
        .and_then(|c| c.sr_map.clone())
        .unwrap_or_else(|| SR_MAP.to_string());
    let choices_md = cfg
        .as_ref()
        .map(|c| c.in_dossier("choices.md"))
        .unwrap_or_else(|| "choices.md".to_string());
    let mb = git(root, &["merge-base", base, "HEAD"])?.trim().to_string();
    let before = git(root, &["show", &format!("{mb}:{map}")]).unwrap_or_default();
    let after = std::fs::read_to_string(root.join(&map)).unwrap_or_default();
    let gone = removed(&before, &after);
    if gone.is_empty() {
        return Ok(Vec::new());
    }
    let log = git(root, &["log", "--format=%B", &format!("{mb}..HEAD")])?;
    let choices = std::fs::read_to_string(root.join(&choices_md)).unwrap_or_default();
    if !cited_choices(&log, &choices).is_empty() {
        return Ok(Vec::new());
    }
    Ok(gone
        .into_iter()
        .map(|g| {
            format!("{map}: {g} but no commit has a `Choice: C-n` that is in {choices_md} (C-55)")
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str =
        "# chú thích [X]\n[SR-1]\nchecks = [\"a.rs#f\", \"b.rs\"]\n\n[SR-2]\nchecks = []\n";

    #[test]
    fn doc_bang() {
        let m = parse(A);
        assert_eq!(m.len(), 2);
        assert_eq!(m["SR-1"].len(), 2);
        assert!(m["SR-1"].contains("a.rs#f"));
        assert!(m["SR-2"].is_empty());
    }

    #[test]
    fn chi_them_thi_xanh() {
        let b = format!("{A}\n[SR-3]\nchecks = [\"c.rs\"]\n")
            .replace("checks = []", "checks = [\"d.rs\"]");
        assert!(removed(A, &b).is_empty());
        assert!(removed(A, A).is_empty());
    }

    #[test]
    fn bo_thi_do() {
        let b = A.replace(", \"b.rs\"", "");
        assert_eq!(removed(A, &b), vec!["[SR-1] removed target `b.rs`"]);
        let c = "[SR-1]\nchecks = [\"a.rs#f\", \"b.rs\"]\n";
        assert_eq!(removed(A, c), vec!["removed entry [SR-2]"]);
    }

    #[test]
    fn lua_chon_co_that() {
        let ch = "| ID | Choice |\n|---|---|\n| C-1 | x |\n";
        assert_eq!(cited_choices("a\n\nChoice: C-1\n", ch).len(), 1);
        assert!(cited_choices("Choice: C-9\n", ch).is_empty());
        assert!(cited_choices("C-1\n", ch).is_empty());
        assert_eq!(cited_choices(" Choice: C-2, C-1", ch).len(), 1);
    }

    fn repo(after: &str, msg: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!(
            "guard-srmap-{}-{}",
            std::process::id(),
            msg.len() + after.len()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("checks")).unwrap();
        let g = |a: &[&str]| {
            assert!(Command::new("git")
                .arg("-C")
                .arg(&d)
                .args(a)
                .output()
                .unwrap()
                .status
                .success())
        };
        g(&["init", "-q", "-b", "base"]);
        g(&["config", "user.email", "t@t"]);
        g(&["config", "user.name", "t"]);
        std::fs::write(d.join(SR_MAP), A).unwrap();
        std::fs::write(d.join("choices.md"), "| ID | x |\n|---|---|\n| C-1 | y |\n").unwrap();
        g(&["add", "-A"]);
        g(&["commit", "-qm", "đầu"]);
        g(&["checkout", "-qb", "pr"]);
        std::fs::write(d.join(SR_MAP), after).unwrap();
        g(&["commit", "-qam", msg]);
        d
    }

    #[test]
    fn doc_acf_toml() {
        let d = std::env::temp_dir().join(format!("guard-srmap-acf-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("docs")).unwrap();
        let g = |a: &[&str]| {
            assert!(Command::new("git")
                .arg("-C")
                .arg(&d)
                .args(a)
                .output()
                .unwrap()
                .status
                .success())
        };
        g(&["init", "-q", "-b", "base"]);
        g(&["config", "user.email", "t@t"]);
        g(&["config", "user.name", "t"]);
        std::fs::write(
            d.join("acf.toml"),
            "dossier = \"docs\"\nsr_map = \"m.toml\"\n",
        )
        .unwrap();
        std::fs::write(d.join("m.toml"), A).unwrap();
        std::fs::write(
            d.join("docs/choices.md"),
            "| ID | x |\n|---|---|\n| C-4 | y |\n",
        )
        .unwrap();
        g(&["add", "-A"]);
        g(&["commit", "-qm", "đầu"]);
        g(&["checkout", "-qb", "pr"]);
        std::fs::write(d.join("m.toml"), A.replace(", \"b.rs\"", "")).unwrap();
        g(&["commit", "-qam", "bỏ"]);
        let red = sr_map(&d, "base").unwrap();
        assert_eq!(red.len(), 1, "{red:?}");
        assert!(red[0].starts_with("m.toml:") && red[0].contains("docs/choices.md"));
        g(&["commit", "-q", "--allow-empty", "-m", "x\n\nChoice: C-4"]);
        assert!(sr_map(&d, "base").unwrap().is_empty());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn tren_repo() {
        let more = format!("{A}[SR-3]\nchecks = [\"c.rs\"]\n");
        assert!(sr_map(&repo(&more, "thêm"), "base").unwrap().is_empty());
        let less = A.replace(", \"b.rs\"", "");
        let red = sr_map(&repo(&less, "bỏ"), "base").unwrap();
        assert_eq!(red.len(), 1);
        assert!(red[0].contains("b.rs"));
        assert!(sr_map(&repo(&less, "bỏ\n\nChoice: C-1"), "base")
            .unwrap()
            .is_empty());
        assert!(
            sr_map(&repo(&less, "bỏ\n\nChoice: C-7"), "base")
                .unwrap()
                .len()
                == 1
        );
    }
}
