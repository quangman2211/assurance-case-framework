//! SR-65: lưu trữ đóng băng (C-150). Bảng loại tệp của Design khai đường dẫn loại `frozen`:
//! với `acf check --base`, mọi thay đổi dưới đó (thêm, sửa, xoá dòng, thêm hay xoá tệp) đều
//! đỏ, nhờ `acf check` chứ không nhờ CODEOWNERS. Đổi sổ `append-only` thành `frozen` thì
//! được; bỏ loại `frozen` của một đường dẫn (sang loại khác hay xoá dòng khai) thì đỏ.

use crate::assurance_case::legacy::{git, kind_paths, under};
use crate::assurance_case::proof1::{Dossier, Finding, Level};
use std::path::{Path, PathBuf};

/// Tệp đổi trong nhánh mà nằm dưới một đường dẫn đóng băng.
pub fn sr65(changed: &[String], frozen: &[String]) -> Vec<Finding> {
    changed
        .iter()
        .filter(|f| under(f, frozen))
        .map(|f| Finding {
            sr: "SR-65",
            file: PathBuf::from(f),
            line: 1,
            level: Level::Red,
            msg: "file changed in a frozen archive".into(),
            fix: Some("a frozen archive never changes; revert this file, and write anything new elsewhere".into()),
        })
        .collect()
}

/// Đường dẫn đóng băng ở nhánh gốc mà nay không còn đóng băng (không đường dẫn `frozen` nào
/// của bản sau bao nó).
pub fn unfrozen(before: &[String], after: &[String]) -> Vec<String> {
    before
        .iter()
        .filter(|p| !under(p, after))
        .cloned()
        .collect()
}

/// Đường dẫn `frozen` của hồ sơ ở commit `rev`, thư mục hồ sơ `dossier` (tương đối với gốc).
fn frozen_at(root: &Path, rev: &str, dossier: &str) -> Vec<String> {
    let run = |args: &[&str]| {
        git(root)
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default()
    };
    let list = run(&["ls-tree", "-r", "--name-only", rev, "--", dossier]);
    let texts: Vec<(String, String)> = list
        .lines()
        .filter(|p| p.ends_with(".md"))
        .map(|p| (p.to_string(), run(&["show", &format!("{rev}:{p}")])))
        .collect();
    let refs: Vec<(&str, &str)> = texts
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    kind_paths(&Dossier::from_texts(&refs), "frozen")
}

/// SR-65 với `--base`: so cây làm việc với điểm rẽ khỏi `base`.
pub fn sr65_base(root: &Path, dossier: &str, base: &str) -> Result<Vec<Finding>, String> {
    let out = |args: &[&str]| git(root).args(args).output().map_err(|e| e.to_string());
    let mb = out(&["merge-base", base, "HEAD"])?;
    if !mb.status.success() {
        return Err(String::from_utf8_lossy(&mb.stderr).trim().to_string());
    }
    let mb = String::from_utf8_lossy(&mb.stdout).trim().to_string();
    let now = Dossier::load(&root.join(dossier))
        .map(|d| kind_paths(&d, "frozen"))
        .unwrap_or_default();
    let before = frozen_at(root, &mb, dossier);
    let mut res: Vec<Finding> = unfrozen(&before, &now)
        .into_iter()
        .map(|p| Finding {
            sr: "SR-65",
            file: PathBuf::from(dossier),
            line: 1,
            level: Level::Red,
            msg: format!("`{p}` was frozen; a frozen archive stays frozen"),
            fix: Some(format!(
                "keep the `| {p} | frozen | … |` row in the File kinds table"
            )),
        })
        .collect();
    let all: Vec<String> = before.iter().chain(&now).cloned().collect();
    if all.is_empty() {
        return Ok(res);
    }
    let mut args = vec!["diff", "--name-only", "--no-renames", mb.as_str(), "--"];
    args.extend(all.iter().map(String::as_str));
    let o = out(&args)?;
    if !o.status.success() {
        return Err(String::from_utf8_lossy(&o.stderr).trim().to_string());
    }
    let changed: Vec<String> = String::from_utf8_lossy(&o.stdout)
        .lines()
        .map(str::to_string)
        .collect();
    res.extend(sr65(&changed, &all));
    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{git as g, repo, write};

    const KINDS: &str = "| Path | Kind | Evidence |\n|---|---|---|\n";

    #[test]
    fn sr65_ham_thuan() {
        let fz = vec!["docs/so".to_string()];
        let f = sr65(
            &["docs/so/a.md".into(), "docs/x.md".into(), "docs/sox".into()],
            &fz,
        );
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].file, PathBuf::from("docs/so/a.md"));
        assert_eq!(unfrozen(&fz, &fz), Vec::<String>::new());
        assert_eq!(
            unfrozen(&["docs/so/a.md".into()], &fz),
            Vec::<String>::new()
        );
        assert_eq!(unfrozen(&fz, &[]), fz);
    }

    #[test]
    fn sr65_bon_kieu_doi() {
        let design = |kind: &str| format!("{KINDS}| `docs/so/log.md` | {kind} | x |\n");
        let d = repo(&[
            ("ac/choices.md", "x\n"),
            ("ac/problem-space.md", "x\n"),
            ("ac/solution-space.md", &design("frozen")),
            ("docs/so/log.md", "a\nb\nc\n"),
        ]);
        g(&d, &["checkout", "-q", "-b", "pr"]);
        let run = |content: Option<&str>| {
            match content {
                Some(t) => write(&d, &[("docs/so/log.md", t)]),
                None => std::fs::remove_file(d.join("docs/so/log.md")).unwrap(),
            }
            let f = sr65_base(&d, "ac", "base").unwrap();
            write(&d, &[("docs/so/log.md", "a\nb\nc\n")]);
            f
        };
        assert!(sr65_base(&d, "ac", "base").unwrap().is_empty());
        // Thêm cuối, sửa, xoá dòng, xoá tệp: đều đỏ.
        for c in [
            Some("a\nb\nc\nd\n"),
            Some("a\nX\nc\n"),
            Some("a\nc\n"),
            None,
        ] {
            let f = run(c);
            assert_eq!(f.len(), 1, "{c:?}: {f:?}");
            assert_eq!(
                (f[0].sr, f[0].msg.as_str()),
                ("SR-65", "file changed in a frozen archive")
            );
        }
        // Bỏ loại frozen (về append-only): đỏ.
        write(&d, &[("ac/solution-space.md", &design("append-only"))]);
        let f = sr65_base(&d, "ac", "base").unwrap();
        assert!(
            f.iter()
                .any(|x| x.msg == "`docs/so/log.md` was frozen; a frozen archive stays frozen"),
            "{f:?}"
        );
        assert!(sr65_base(&d, "ac", "nowhere").is_err());
    }

    #[test]
    fn sr65_so_thanh_dong_bang() {
        // Sổ append-only đổi thành frozen trong nhánh: được, nếu sổ không đổi.
        let design = |kind: &str| format!("{KINDS}| `docs/so/log.md` | {kind} | x |\n");
        let d = repo(&[
            ("ac/choices.md", "x\n"),
            ("ac/problem-space.md", "x\n"),
            ("ac/solution-space.md", &design("append-only")),
            ("docs/so/log.md", "a\n"),
        ]);
        write(&d, &[("ac/solution-space.md", &design("frozen"))]);
        assert!(sr65_base(&d, "ac", "base").unwrap().is_empty());
        // Tệp mới dưới đường dẫn đóng băng: đỏ.
        write(
            &d,
            &[(
                "ac/solution-space.md",
                &format!("{KINDS}| `docs/so` | frozen | x |\n"),
            )],
        );
        write(&d, &[("docs/so/new.md", "n\n")]);
        g(&d, &["add", "-A"]);
        let f = sr65_base(&d, "ac", "base").unwrap();
        assert_eq!(
            f.iter()
                .map(|x| x.file.display().to_string())
                .collect::<Vec<_>>(),
            ["docs/so/new.md"]
        );
    }
}
