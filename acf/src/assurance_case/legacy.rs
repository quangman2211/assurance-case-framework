//! SR-62: hồ sơ cũ chỉ được bớt (C-149). Một dự án đã có code giữ tài liệu cũ ở các thư mục
//! khai trong `legacy_records` của `acf.toml`. Dòng mới chỉ viết vào hồ sơ mới; hồ sơ cũ chỉ
//! được xoá dòng hay đổi dòng thành lời trỏ `moved to <mã mới>` khi chuyển. Mỗi điều chỉ ở
//! một chỗ có thẩm quyền.

use crate::assurance_case::proof1::{codes, Finding, Level};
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

/// SR-62 với `--base`: so cây làm việc với điểm rẽ khỏi `base`, trong các thư mục `dirs`.
pub fn sr62_base(root: &Path, dirs: &[String], base: &str) -> Result<Vec<Finding>, String> {
    if dirs.is_empty() {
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
    let mut args = vec![
        "diff",
        "-U0",
        "--no-color",
        "--no-ext-diff",
        mb.as_str(),
        "--",
    ];
    args.extend(dirs.iter().map(String::as_str));
    let diff = git(&args)?;
    Ok(sr62(&added(&String::from_utf8_lossy(&diff.stdout))))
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
    fn sr62_so_voi_nhanh_goc() {
        let d = crate::testutil::repo(&[
            ("docs/a.md", "| BR-1 | a |\n| BR-2 | b |\n| BR-3 | c |\n"),
            ("other.md", "x\n"),
        ]);
        let dirs = vec!["docs".to_string()];
        assert!(sr62_base(&d, &dirs, "base").unwrap().is_empty());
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
        let f = sr62_base(&d, &dirs, "base").unwrap();
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].line, 3);
        assert!(sr62_base(&d, &[], "base").unwrap().is_empty());
        assert!(sr62_base(&d, &dirs, "nowhere").is_err());
    }
}
