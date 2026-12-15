//! SR-65: lưu trữ đóng băng (C-150). Bảng loại tệp của Design khai đường dẫn loại `frozen`:
//! với `acf check --base`, mọi thay đổi dưới đó (thêm, sửa, xoá dòng, thêm hay xoá tệp) đều
//! đỏ, nhờ `acf check` chứ không nhờ CODEOWNERS. Đổi sổ `append-only` thành `frozen` thì
//! được; bỏ loại `frozen` của một đường dẫn (sang loại khác hay xoá dòng khai) thì đỏ.

use crate::assurance_case::legacy::{at_rev, git, kind_paths, names_z, under};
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
    let before = kind_paths(&at_rev(root, &mb)?.1, "frozen");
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
    // Đường dẫn khai mà không có thật (sai chính tả, dạng glob) thì không giữ được gì.
    res.extend(
        now.iter()
            .filter(|p| !root.join(p).exists())
            .map(|p| Finding {
                sr: "SR-65",
                file: PathBuf::from(dossier),
                line: 1,
                level: Level::Red,
                msg: format!("frozen path `{p}` does not exist"),
                fix: Some(
                    "write the exact path of a file or folder in the File kinds table".into(),
                ),
            }),
    );
    let all: Vec<String> = before.iter().chain(&now).cloned().collect();
    if all.is_empty() {
        return Ok(res);
    }
    let mut args = vec![
        "diff",
        "-z",
        "--name-only",
        "--no-renames",
        mb.as_str(),
        "--",
    ];
    args.extend(all.iter().map(String::as_str));
    let o = out(&args)?;
    if !o.status.success() {
        return Err(String::from_utf8_lossy(&o.stderr).trim().to_string());
    }
    let changed = names_z(&o.stdout);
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
            ("acf.toml", "dossier = \"ac\"\n"),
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
            assert!(
                f.iter()
                    .any(|x| x.sr == "SR-65" && x.msg == "file changed in a frozen archive"),
                "{c:?}: {f:?}"
            );
            // Xoá tệp: thêm lời "không có thật" cho đường dẫn khai; còn lại chỉ một lỗi.
            assert_eq!(f.len(), if c.is_none() { 2 } else { 1 }, "{c:?}: {f:?}");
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
            ("acf.toml", "dossier = \"ac\"\n"),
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

    #[test]
    fn sr65_khong_ne_duoc() {
        let kinds = |rows: &str| format!("{KINDS}{rows}");
        let d = repo(&[
            ("acf.toml", "dossier = \"ac\"\n"),
            ("ac/choices.md", "x\n"),
            ("ac/problem-space.md", "x\n"),
            (
                "ac/solution-space.md",
                &kinds("| `docs/so` | frozen | x |\n"),
            ),
            // Bảng `Path | Kind` ngoài tập tệp của `Dossier::load`: không tính.
            (
                "ac/evidence/survey.md",
                &kinds("| `docs/x.md` | frozen | x |\n"),
            ),
            ("docs/so/log.md", "a\nb\n"),
        ]);
        g(&d, &["checkout", "-q", "-b", "pr"]);
        assert!(sr65_base(&d, "ac", "base").unwrap().is_empty());
        // Tên có ngoặc kép: git vẫn đặt trong ngoặc nếu không có `-z`.
        write(&d, &[("docs/so/a\"b.md", "n\n")]);
        g(&d, &["add", "-A"]);
        let f = sr65_base(&d, "ac", "base").unwrap();
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].file, PathBuf::from("docs/so/a\"b.md"));
        g(&d, &["rm", "-q", "-f", "docs/so/a\"b.md"]);
        // Đổi `dossier` sang thư mục mới, bỏ dòng khai, sửa sổ: vẫn đỏ, vì bản ở điểm rẽ đọc
        // theo `acf.toml` của điểm rẽ.
        g(&d, &["mv", "ac", "ac2"]);
        write(
            &d,
            &[
                ("acf.toml", "dossier = \"ac2\"\n"),
                ("ac2/solution-space.md", KINDS),
                ("docs/so/log.md", "a\n"),
            ],
        );
        let f = sr65_base(&d, "ac2", "base").unwrap();
        let msgs: Vec<&str> = f.iter().map(|x| x.msg.as_str()).collect();
        assert!(
            msgs.contains(&"`docs/so` was frozen; a frozen archive stays frozen"),
            "{msgs:?}"
        );
        assert!(
            msgs.contains(&"file changed in a frozen archive"),
            "{msgs:?}"
        );
        // Đường dẫn khai không có thật: đỏ.
        write(
            &d,
            &[(
                "ac2/solution-space.md",
                &kinds("| `docs/so` | frozen | x |\n| `docs/s*` | frozen | x |\n"),
            )],
        );
        let f = sr65_base(&d, "ac2", "base").unwrap();
        assert!(
            f.iter()
                .any(|x| x.msg == "frozen path `docs/s*` does not exist"),
            "{f:?}"
        );
    }

    #[test]
    fn sr65_chi_mien_tep_van_ban() {
        use crate::assurance_case::legacy::Kinded;
        let k = Kinded {
            legacy: vec![],
            logs: vec![],
            frozen: vec!["src".into()],
            ..Default::default()
        };
        assert!(k.covers("src/notes.md"));
        assert!(!k.covers("src/main.rs"));
    }

    #[test]
    fn sr65_ho_so_o_goc() {
        // Không có `acf.toml`: hồ sơ ở gốc (`.`), bản ở điểm rẽ vẫn đọc đúng.
        let d = repo(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            (
                "solution-space.md",
                &format!("{KINDS}| `docs/so` | frozen | x |\n"),
            ),
            ("docs/so/log.md", "a\n"),
        ]);
        g(&d, &["checkout", "-q", "-b", "pr"]);
        write(&d, &[("solution-space.md", KINDS)]);
        let f = sr65_base(&d, ".", "base").unwrap();
        assert!(
            f.iter()
                .any(|x| x.msg == "`docs/so` was frozen; a frozen archive stays frozen"),
            "{f:?}"
        );
        // `dossier = "."` khai rõ: như trên.
        write(&d, &[("acf.toml", "dossier = \".\"\n")]);
        g(&d, &["add", "-A"]);
        g(&d, &["commit", "-qm", "toml"]);
        g(&d, &["branch", "-f", "base"]);
        write(
            &d,
            &[(
                "solution-space.md",
                &format!("{KINDS}| `docs/so` | frozen | x |\n"),
            )],
        );
        g(&d, &["commit", "-qam", "khai"]);
        g(&d, &["branch", "-f", "base"]);
        write(&d, &[("docs/so/log.md", "a\nb\n")]);
        let f = sr65_base(&d, ".", "base").unwrap();
        assert!(
            f.iter()
                .any(|x| x.msg == "file changed in a frozen archive"),
            "{f:?}"
        );
        // `acf.toml` ở điểm rẽ không đọc được: báo lỗi, không lặng lẽ bỏ bảng loại tệp cũ.
        write(&d, &[("acf.toml", "khoa_la = 1\n")]);
        g(&d, &["commit", "-qam", "hỏng"]);
        g(&d, &["branch", "-f", "base"]);
        assert!(sr65_base(&d, ".", "base").is_err());
    }
}
