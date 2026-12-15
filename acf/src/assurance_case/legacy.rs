//! SR-62: hồ sơ cũ chỉ được bớt (C-149). Một dự án đã có code giữ tài liệu cũ ở các thư mục
//! khai trong `legacy_records` của `acf.toml`. Dòng mới chỉ viết vào hồ sơ mới; hồ sơ cũ chỉ
//! được xoá dòng hay đổi dòng thành lời trỏ `moved to <mã mới>` khi chuyển. Mỗi điều chỉ ở
//! một chỗ có thẩm quyền.

use crate::assurance_case::proof1::{codes, Dossier, Finding, Level};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Chữ mở đầu lời trỏ.
pub const POINTER: &str = "moved to ";

/// Dòng được phép thêm vào hồ sơ cũ: dòng trống, hay lời trỏ `moved to` kèm ít nhất một mã
/// của hồ sơ mới (`moved to BP-3`).
pub fn allowed(line: &str) -> bool {
    line.trim().is_empty()
        || line
            .find(POINTER)
            .is_some_and(|i| !codes(&line[i + POINTER.len()..]).is_empty())
}

/// Các dòng thêm vào trong một `git diff -U0`: (tệp, số dòng mới, chữ).
pub fn added(diff: &str) -> Vec<(String, usize, String)> {
    let mut out = Vec::new();
    let mut file = String::new();
    let mut n = 0;
    for l in diff.lines() {
        if let Some(f) = l.strip_prefix("+++ ") {
            file = f.strip_prefix("b/").unwrap_or(f).to_string();
        } else if let Some(h) = l.strip_prefix("@@ ") {
            // `@@ -a,b +c,d @@`: dòng mới bắt đầu ở c.
            n = h
                .split_whitespace()
                .find_map(|p| p.strip_prefix('+'))
                .and_then(|p| p.split(',').next())
                .and_then(|p| p.parse().ok())
                .unwrap_or(0);
        } else if let Some(t) = l.strip_prefix('+') {
            out.push((file.clone(), n, t.to_string()));
            n += 1;
        }
    }
    out
}

/// Mỗi dòng thêm vào mà không phải lời trỏ là một lỗi đỏ.
pub fn sr62(added: &[(String, usize, String)]) -> Vec<Finding> {
    added
        .iter()
        .filter(|(_, _, t)| !allowed(t))
        .map(|(f, n, _)| Finding {
            sr: "SR-62",
            file: PathBuf::from(f),
            line: *n,
            level: Level::Red,
            msg: "line added to the old records (`legacy_records`); they may only lose lines".into(),
            fix: Some(
                "write the new row in the assurance case; in the old records, only delete a row or turn it into `moved to <new code>`"
                    .into(),
            ),
        })
        .collect()
}

/// Đường dẫn khai loại `append-only` (sổ chỉ ghi thêm) trong bảng loại tệp của Design
/// (bảng có cột `Path` và `Kind`, C-150), bỏ dấu `` ` `` và `/` cuối.
pub fn append_only(d: &Dossier) -> Vec<String> {
    d.tables
        .iter()
        .filter(|t| t.has_header(&["Path", "Kind"]))
        .flat_map(|t| {
            t.rows
                .iter()
                .filter(|r| t.cell(r, "Kind").trim_matches('`') == "append-only")
                .map(|r| {
                    t.cell(r, "Path")
                        .trim_matches('`')
                        .trim_end_matches('/')
                        .to_string()
                })
                .collect::<Vec<_>>()
        })
        .filter(|p| !p.is_empty())
        .collect()
}

/// `file` nằm dưới một trong `paths` (hay chính là nó).
pub fn under(file: &str, paths: &[String]) -> bool {
    paths
        .iter()
        .any(|p| file == p || file.starts_with(&format!("{p}/")))
}

/// Khoảng của một đầu hunk `@@ -a,b +c,d @@` theo dấu `sign`: (bắt đầu, số dòng; thiếu là 1).
fn range(hunk: &str, sign: char) -> (usize, usize) {
    hunk.split_whitespace()
        .find_map(|p| p.strip_prefix(sign))
        .map(|p| {
            let mut it = p.split(',').map(|x| x.parse::<usize>().unwrap_or(0));
            (it.next().unwrap_or(0), it.next().unwrap_or(1))
        })
        .unwrap_or((0, 0))
}

/// SR-63: trong sổ chỉ ghi thêm, mỗi lần sửa chỉ được thêm dòng ở cuối tệp. `diff` là
/// `git diff -U0`; `old_len(tệp)` là số dòng của tệp ở điểm rẽ (`None`: tệp mới, không xét).
pub fn sr63(diff: &str, old_len: impl Fn(&str) -> Option<usize>) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut file = String::new();
    for l in diff.lines() {
        if let Some(f) = l.strip_prefix("+++ ") {
            file = f.strip_prefix("b/").unwrap_or(f).to_string();
            continue;
        }
        let Some(h) = l.strip_prefix("@@ ") else {
            continue;
        };
        let ((a, removed), (c, _)) = (range(h, '-'), range(h, '+'));
        let Some(len) = old_len(&file) else {
            continue;
        };
        let msg = if removed > 0 {
            "line changed or deleted in an append-only log"
        } else if a < len {
            "line inserted before the end of an append-only log"
        } else {
            continue;
        };
        out.push(Finding {
            sr: "SR-63",
            file: PathBuf::from(&file),
            line: c,
            level: Level::Red,
            msg: msg.into(),
            fix: Some(
                "an append-only log only gains lines at its end; add a new line that corrects the old one"
                    .into(),
            ),
        });
    }
    out
}

/// Đường dẫn đã có loại (C-150): sổ chỉ ghi thêm trong bảng loại tệp và các thư mục
/// `legacy_records`. Tệp dưới chúng chỉ chịu luật của loại (SR-62, SR-63): SR-7 không bắt
/// truy về R, SR-59 không coi là chưa áp.
pub fn kinded(d: Option<&Dossier>, dirs: &[String]) -> Vec<String> {
    dirs.iter()
        .map(|p| {
            let p = p.replace('\\', "/");
            let p = p.trim_end_matches('/');
            p.strip_prefix("./").unwrap_or(p).to_string()
        })
        .chain(d.map(append_only).unwrap_or_default())
        .collect()
}

/// SR-62 và SR-63 với `--base`: so cây làm việc với điểm rẽ khỏi `base`. Sổ chỉ ghi thêm đọc
/// từ hồ sơ ở `dossier`. SR-62 xét các thư mục `dirs` (`legacy_records`) trừ các sổ; SR-63 xét
/// các sổ.
pub fn sr62_base(
    root: &Path,
    dossier: &Path,
    dirs: &[String],
    base: &str,
) -> Result<Vec<Finding>, String> {
    let logs = Dossier::load(dossier)
        .map(|d| append_only(&d))
        .unwrap_or_default();
    sr62_63(root, dirs, &logs, base)
}

/// Phần chạy git của `sr62_base`, với danh sách sổ cho sẵn.
pub fn sr62_63(
    root: &Path,
    dirs: &[String],
    logs: &[String],
    base: &str,
) -> Result<Vec<Finding>, String> {
    if dirs.is_empty() && logs.is_empty() {
        return Ok(Vec::new());
    }
    let git = |args: &[&str]| {
        Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .map_err(|e| e.to_string())
    };
    let mb = git(&["merge-base", base, "HEAD"])?;
    if !mb.status.success() {
        return Err(String::from_utf8_lossy(&mb.stderr).trim().to_string());
    }
    let mb = String::from_utf8_lossy(&mb.stdout).trim().to_string();
    let diff_of = |paths: &[String]| -> Result<String, String> {
        let mut args = vec![
            "diff",
            "-U0",
            "--no-color",
            "--no-ext-diff",
            mb.as_str(),
            "--",
        ];
        args.extend(paths.iter().map(String::as_str));
        Ok(String::from_utf8_lossy(&git(&args)?.stdout).to_string())
    };
    let mut out = Vec::new();
    if !dirs.is_empty() {
        let lines: Vec<_> = added(&diff_of(dirs)?)
            .into_iter()
            .filter(|(f, _, _)| !under(f, logs))
            .collect();
        out.extend(sr62(&lines));
    }
    if !logs.is_empty() {
        let old_len = |f: &str| {
            let o = git(&["show", &format!("{mb}:{f}")]).ok()?;
            o.status
                .success()
                .then(|| String::from_utf8_lossy(&o.stdout).lines().count())
        };
        out.extend(sr63(&diff_of(logs)?, old_len));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sr62_loi_tro_va_dong_them() {
        assert!(allowed(""));
        assert!(allowed("   "));
        assert!(allowed("| BR-12 | moved to BP-3 |"));
        assert!(!allowed("| BR-12 | moved to the new place |"));
        assert!(!allowed("| BR-13 | a new rule |"));
        // Mã đứng trước `moved to` không tính: lời trỏ phải trỏ sau chữ ấy.
        assert!(!allowed("| R-1 | moved to the new place |"));
        let diff = "diff --git a/docs/a.md b/docs/a.md\n--- a/docs/a.md\n+++ b/docs/a.md\n@@ -3 +3 @@\n-| BR-12 | old |\n+| BR-12 | moved to BP-3 |\n@@ -9,0 +10,2 @@\n+| BR-13 | new |\n+\n";
        let a = added(diff);
        assert_eq!(
            a,
            [
                (
                    "docs/a.md".to_string(),
                    3,
                    "| BR-12 | moved to BP-3 |".to_string()
                ),
                ("docs/a.md".to_string(), 10, "| BR-13 | new |".to_string()),
                ("docs/a.md".to_string(), 11, String::new()),
            ]
        );
        let f = sr62(&a);
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].file.to_string_lossy().to_string(), f[0].line),
            ("docs/a.md".into(), 10)
        );
    }

    #[test]
    fn sr63_so_chi_ghi_them() {
        let d = Dossier::from_texts(&[(
            "solution-space.md",
            "| Path | Kind | Evidence |\n|---|---|---|\n| `docs/so/` | `append-only` | x |\n| docs/adr | old-records | y |\n| | append-only | z |\n",
        )]);
        assert_eq!(append_only(&d), ["docs/so"]);
        assert!(under("docs/so/a.md", &["docs/so".into()]));
        assert!(under("docs/so", &["docs/so".into()]));
        assert!(!under("docs/sox/a.md", &["docs/so".into()]));
        assert_eq!(range("-4 +4,2 @@", '-'), (4, 1));
        assert_eq!(range("-4 +4,2 @@", '+'), (4, 2));
        let len = |f: &str| (f != "docs/so/new.md").then_some(5);
        // Thêm ở cuối: được. Tệp mới: được.
        assert!(sr63("+++ b/docs/so/a.md\n@@ -5,0 +6,2 @@\n+x\n+y\n", len).is_empty());
        assert!(sr63("+++ b/docs/so/new.md\n@@ -0,0 +1 @@\n+x\n", len).is_empty());
        // Chèn giữa, sửa, xoá: đỏ.
        let f = sr63("+++ b/docs/so/a.md\n@@ -2,0 +3 @@\n+x\n", len);
        assert_eq!((f.len(), f[0].line), (1, 3));
        assert!(f[0].msg.contains("inserted"));
        let f = sr63("+++ b/docs/so/a.md\n@@ -4 +4 @@\n-a\n+b\n", len);
        assert!(f[0].msg.contains("changed or deleted"), "{f:?}");
        let f = sr63("+++ b/docs/so/a.md\n@@ -1,2 +0,0 @@\n-a\n-b\n", len);
        assert_eq!(f.len(), 1);
    }

    #[test]
    fn sr63_so_voi_nhanh_goc() {
        let d = crate::testutil::repo(&[
            ("docs/so/log.md", "| L-1 | a |\n| L-2 | b |\n"),
            ("docs/adr/a.md", "| BR-1 | a |\n"),
        ]);
        let dirs = vec!["docs".to_string()];
        let logs = vec!["docs/so".to_string()];
        // Ghi thêm vào sổ: không đỏ, kể cả SR-62 dù sổ nằm trong `legacy_records`.
        crate::testutil::write(
            &d,
            &[("docs/so/log.md", "| L-1 | a |\n| L-2 | b |\n| L-3 | c |\n")],
        );
        assert!(sr62_63(&d, &dirs, &logs, "base").unwrap().is_empty());
        // Thêm dòng vào hồ sơ cũ ngoài sổ: SR-62 vẫn đỏ.
        crate::testutil::write(&d, &[("docs/adr/a.md", "| BR-1 | a |\n| BR-2 | b |\n")]);
        let f = sr62_63(&d, &dirs, &logs, "base").unwrap();
        assert_eq!(f.iter().map(|x| x.sr).collect::<Vec<_>>(), ["SR-62"]);
        // Sửa dòng cũ của sổ: SR-63 đỏ.
        crate::testutil::write(
            &d,
            &[
                ("docs/so/log.md", "| L-1 | x |\n| L-2 | b |\n"),
                ("docs/adr/a.md", "| BR-1 | a |\n"),
            ],
        );
        let f = sr62_63(&d, &dirs, &logs, "base").unwrap();
        assert_eq!(f.iter().map(|x| x.sr).collect::<Vec<_>>(), ["SR-63"]);
        assert!(sr62_63(&d, &[], &[], "base").unwrap().is_empty());
        assert!(sr62_63(&d, &[], &logs, "nowhere").is_err());
    }

    #[test]
    fn sr62_so_voi_nhanh_goc() {
        let d = crate::testutil::repo(&[
            ("docs/a.md", "| BR-1 | a |\n| BR-2 | b |\n| BR-3 | c |\n"),
            ("other.md", "x\n"),
        ]);
        let dirs = vec!["docs".to_string()];
        assert!(sr62_base(&d, &d, &dirs, "base").unwrap().is_empty());
        // Xoá BR-1, đổi BR-2 thành lời trỏ, thêm BR-4; tệp ngoài hồ sơ cũ thì không xét.
        crate::testutil::write(
            &d,
            &[
                (
                    "docs/a.md",
                    "| BR-2 | moved to BP-1 |\n| BR-3 | c |\n| BR-4 | d |\n",
                ),
                ("other.md", "x\ny\n"),
            ],
        );
        let f = sr62_base(&d, &d, &dirs, "base").unwrap();
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].line, 3);
        assert!(sr62_base(&d, &d, &[], "base").unwrap().is_empty());
        assert!(sr62_base(&d, &d, &dirs, "nowhere").is_err());
    }
}
