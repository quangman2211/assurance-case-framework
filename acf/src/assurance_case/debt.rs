//! Danh sách nợ của dự án đã có code (SR-59, C-147): lỗi có sẵn lúc nhận dự án ghi vào
//! `acf-debt.txt` và không chặn merge; lỗi mới thì chặn; danh sách chỉ được bớt dòng.
//!
//! Khoá của một lỗi là mã SR, tệp và lời báo, không có số dòng: sửa chỗ khác trong tệp làm
//! số dòng xê dịch mà lỗi vẫn là lỗi cũ. SR-7 không vào danh sách: tệp chưa truy về R thuộc
//! vùng chưa áp, một việc riêng của C-147.

use crate::assurance_case::proof1::{Finding, Level};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const FILE: &str = "acf-debt.txt";
const LEFT_OUT: &[&str] = &["SR-7", "SR-59"];
const HEADER: &str = "# acf debt list (SR-59): findings that existed when acf was adopted.\n# They do not block a merge. Lines may only be removed: fix a finding, then delete its line.\n";

pub fn key(f: &Finding) -> String {
    let file = f.file.display().to_string().replace('\\', "/");
    format!("{}\t{file}\t{}", f.sr, f.msg)
}

/// Các dòng không trống, không chú thích: (số dòng, khoá).
fn entries(text: &str) -> Vec<(usize, String)> {
    text.lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l.trim_end_matches('\r').to_string()))
        .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'))
        .collect()
}

/// Nội dung danh sách cho các lỗi đỏ hiện có, xếp theo khoá.
pub fn record(findings: &[Finding]) -> String {
    let mut keys: Vec<String> = findings
        .iter()
        .filter(|f| f.level == Level::Red && !LEFT_OUT.contains(&f.sr))
        .map(key)
        .collect();
    keys.sort();
    let mut s = HEADER.to_string();
    for k in keys {
        s += &k;
        s.push('\n');
    }
    s
}

/// Bỏ các lỗi đỏ có trong danh sách (đếm cả số lần lặp); dòng danh sách không còn khớp
/// lỗi nào thì thành đỏ. Trả (lỗi còn lại, số lỗi nợ đã bỏ).
pub fn apply(findings: Vec<Finding>, text: &str) -> (Vec<Finding>, usize) {
    let mut left: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (n, k) in entries(text) {
        left.entry(k).or_default().push(n);
    }
    let mut out = Vec::new();
    let mut owed = 0;
    for f in findings {
        if f.level == Level::Red && !LEFT_OUT.contains(&f.sr) {
            if let Some(v) = left.get_mut(&key(&f)) {
                if v.pop().is_some() {
                    owed += 1;
                    continue;
                }
            }
        }
        out.push(f);
    }
    for (k, lines) in left {
        for n in lines {
            out.push(Finding {
                sr: "SR-59",
                file: PathBuf::from(FILE),
                line: n,
                level: Level::Red,
                msg: format!("`{}` no longer happens", k.replace('\t', " ")),
                fix: Some("delete this line from the debt list".into()),
            });
        }
    }
    (out, owed)
}

/// Dòng có ở bản sau mà không có ở bản trước, tính cả số lần lặp.
pub fn grown(before: &str, after: &str) -> Vec<(usize, String)> {
    let mut have: BTreeMap<String, usize> = BTreeMap::new();
    for (_, k) in entries(before) {
        *have.entry(k).or_default() += 1;
    }
    entries(after)
        .into_iter()
        .filter(|(_, k)| match have.get_mut(k) {
            Some(c) if *c > 0 => {
                *c -= 1;
                false
            }
            _ => true,
        })
        .collect()
}

/// Lỗi của `acf check` sau khi trừ nợ, và số nợ còn lại (`None` khi chưa có danh sách).
pub fn settle(root: &Path, findings: Vec<Finding>) -> (Vec<Finding>, Option<usize>) {
    match std::fs::read_to_string(root.join(FILE)) {
        Ok(t) => {
            let (f, n) = apply(findings, &t);
            (f, Some(n))
        }
        Err(_) => (findings, None),
    }
}

pub fn summary(left: Option<usize>) -> String {
    match left {
        Some(n) => format!("debt: {n} findings left in {FILE}\n"),
        None => String::new(),
    }
}

/// `acf debt record`: ghi danh sách lần đầu; đã có thì không ghi. Trả (lời in, mã thoát).
pub fn write_record(root: &Path, findings: &[Finding]) -> (String, u8) {
    let p = root.join(FILE);
    if p.exists() {
        return (
            format!("acf debt record: {FILE} already exists, nothing written; lines may only be removed (SR-59)\n"),
            1,
        );
    }
    let text = record(findings);
    match std::fs::write(&p, &text) {
        Ok(()) => (
            format!("wrote {} findings to {FILE}\n", entries(&text).len()),
            0,
        ),
        Err(e) => (format!("acf debt record: {FILE}: {e}\n"), 2),
    }
}

/// Với `--base`: dòng mới thêm vào danh sách so với điểm rẽ là đỏ. Nhánh gốc chưa có danh
/// sách thì đây là lần ghi đầu, không xét.
pub fn sr59_base(root: &Path, base: &str) -> Result<Vec<Finding>, String> {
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
    let old = git(&["show", &format!("{mb}:{FILE}")])?;
    if !old.status.success() {
        return Ok(Vec::new());
    }
    let before = String::from_utf8_lossy(&old.stdout).replace("\r\n", "\n");
    let after = std::fs::read_to_string(root.join(FILE)).unwrap_or_default();
    Ok(grown(&before, &after)
        .into_iter()
        .map(|(n, k)| Finding {
            sr: "SR-59",
            file: PathBuf::from(FILE),
            line: n,
            level: Level::Red,
            msg: format!(
                "`{}` was added to the debt list; lines may only be removed",
                k.replace('\t', " ")
            ),
            fix: Some("fix the finding instead of listing it".into()),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil;

    fn red(sr: &'static str, file: &str, line: usize, msg: &str) -> Finding {
        Finding {
            sr,
            file: PathBuf::from(file),
            line,
            level: Level::Red,
            msg: msg.into(),
            fix: None,
        }
    }

    #[test]
    fn sr59_ghi_va_tru_no() {
        let mut note = red("SR-16", "a.md", 3, "n");
        note.level = Level::Exempt;
        let now = vec![
            red("SR-13", "a.md", 5, "link x"),
            red("SR-13", "a.md", 9, "link x"),
            red("SR-7", "b.rs", 1, "untraced"),
            note.clone(),
        ];
        let text = record(&now);
        assert!(text.starts_with("# acf debt list"));
        assert_eq!(entries(&text).len(), 2, "{text}");
        assert!(!text.contains("SR-7") && !text.contains("SR-16"));
        // Số dòng đổi mà lỗi vẫn là lỗi cũ; một lỗi mới thì còn đỏ.
        let later = vec![
            red("SR-13", "a.md", 7, "link x"),
            red("SR-13", "a.md", 12, "link x"),
            red("SR-13", "a.md", 20, "link y"),
            red("SR-7", "b.rs", 1, "untraced"),
            note,
        ];
        let (f, n) = apply(later, &text);
        assert_eq!(n, 2);
        let msgs: Vec<_> = f.iter().map(|x| (x.sr, x.msg.as_str())).collect();
        assert_eq!(
            msgs,
            [("SR-13", "link y"), ("SR-7", "untraced"), ("SR-16", "n")]
        );
        // Sửa một lỗi mà không xoá dòng của nó thì dòng ấy đỏ.
        let (f, n) = apply(
            vec![red("SR-13", "a\\x.md", 1, "link x")],
            "SR-13\ta/x.md\tlink x\nSR-13\ta.md\tlink x\n",
        );
        assert_eq!(n, 1);
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].sr, f[0].line), ("SR-59", 2));
        assert!(f[0].msg.contains("SR-13 a.md link x"), "{}", f[0].msg);
        // SR-7 không bao giờ được trừ, kể cả khi ai đó ghi nó vào danh sách.
        let (f, n) = apply(vec![red("SR-7", "b.rs", 1, "u")], "SR-7\tb.rs\tu\n");
        assert_eq!(n, 0);
        assert_eq!(f.len(), 2);
    }

    #[test]
    fn sr59_chi_duoc_bot() {
        assert!(grown("a\nb\n", "a\n").is_empty());
        assert!(grown("# x\na\n", "a\n\n# y\n").is_empty());
        assert_eq!(
            grown("a\n", "a\na\nb\n"),
            [(2, "a".into()), (3, "b".into())]
        );
        assert_eq!(summary(None), "");
        assert_eq!(summary(Some(3)), "debt: 3 findings left in acf-debt.txt\n");
    }

    #[test]
    fn sr59_lenh_record_va_base() {
        let d = testutil::repo(&[("x.md", "x\n")]);
        let (f, n) = settle(&d, vec![red("SR-13", "x.md", 1, "l")]);
        assert_eq!((f.len(), n), (1, None));
        assert!(
            sr59_base(&d, "base").unwrap().is_empty(),
            "chưa có danh sách ở nhánh gốc"
        );
        let (out, code) = write_record(&d, &[red("SR-13", "x.md", 1, "l")]);
        assert_eq!(
            (out.as_str(), code),
            ("wrote 1 findings to acf-debt.txt\n", 0)
        );
        let (f, n) = settle(&d, vec![red("SR-13", "x.md", 4, "l")]);
        assert_eq!((f.len(), n), (0, Some(1)));
        let (out, code) = write_record(&d, &[]);
        assert_eq!(code, 1, "{out}");
        assert!(out.contains("already exists"));
        testutil::git(&d, &["add", "-A"]);
        testutil::git(&d, &["commit", "-q", "-m", "nợ"]);
        testutil::git(&d, &["checkout", "-q", "-b", "pr"]);
        std::fs::write(d.join(FILE), "SR-13\tx.md\tl\nSR-13\tx.md\tm\n").unwrap();
        let f = sr59_base(&d, "base").unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].sr, f[0].line, f[0].level), ("SR-59", 2, Level::Red));
        assert!(f[0].msg.contains("SR-13 x.md m"), "{}", f[0].msg);
        assert!(sr59_base(&d, "no-such-branch").is_err());
    }
}
