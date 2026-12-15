//! Danh sách nợ của dự án đã có code (SR-59, C-147): lỗi có sẵn lúc nhận dự án ghi vào
//! `acf-debt.txt` và không chặn merge; lỗi mới thì chặn; danh sách chỉ được bớt dòng.
//!
//! Khoá của một lỗi là mã SR, tệp và lời báo, không có số dòng: sửa chỗ khác trong tệp làm
//! số dòng xê dịch mà lỗi vẫn là lỗi cũ. Dòng SR-7 (tệp chưa truy về R) là vùng chưa áp của
//! C-147: PR sửa một tệp trong vùng thì phải đưa tệp ấy ra khỏi vùng.

use crate::assurance_case::proof1::{Finding, Level};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const FILE: &str = "acf-debt.txt";
const LEFT_OUT: &[&str] = &["SR-59"];
const UNADOPTED: &str = "SR-7";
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
/// lỗi nào thì thành đỏ. Trả (lỗi còn lại, số lỗi nợ đã bỏ, trong đó số tệp chưa áp).
pub fn apply(findings: Vec<Finding>, text: &str) -> (Vec<Finding>, usize, usize) {
    let mut left: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (n, k) in entries(text) {
        left.entry(k).or_default().push(n);
    }
    let mut out = Vec::new();
    let mut owed = 0;
    let mut unadopted = 0;
    for f in findings {
        if f.level == Level::Red && !LEFT_OUT.contains(&f.sr) {
            if let Some(v) = left.get_mut(&key(&f)) {
                if v.pop().is_some() {
                    owed += 1;
                    unadopted += usize::from(f.sr == UNADOPTED);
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
    (out, owed, unadopted)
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

/// Lỗi của `acf check` sau khi trừ nợ, và (số nợ còn lại, số tệp chưa áp); `None` khi
/// chưa có danh sách.
pub fn settle(root: &Path, findings: Vec<Finding>) -> (Vec<Finding>, Option<(usize, usize)>) {
    match std::fs::read_to_string(root.join(FILE)) {
        Ok(t) => {
            let (f, n, u) = apply(findings, &t);
            (f, Some((n, u)))
        }
        Err(_) => (findings, None),
    }
}

pub fn summary(left: Option<(usize, usize)>) -> String {
    match left {
        Some((n, u)) => {
            format!("debt: {n} findings left in {FILE}, {u} of them files not yet adopted\n")
        }
        None => String::new(),
    }
}

/// Dòng SR-7 của danh sách mà tệp nằm trong `changed`: tệp đã sửa thì phải ra khỏi vùng chưa áp.
pub fn touched(text: &str, changed: &[String]) -> Vec<(usize, String)> {
    entries(text)
        .into_iter()
        .filter(|(_, k)| {
            let mut p = k.split('\t');
            p.next() == Some(UNADOPTED) && p.next().is_some_and(|f| changed.iter().any(|c| c == f))
        })
        .collect()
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

/// Với `--base`: dòng mới thêm vào danh sách so với điểm rẽ là đỏ (nhánh gốc chưa có danh
/// sách thì đây là lần ghi đầu, không xét); tệp đã sửa từ điểm rẽ mà còn dòng SR-7 là đỏ.
pub fn sr59_base(
    root: &Path,
    base: &str,
    kinded: &crate::assurance_case::legacy::Kinded,
) -> Result<Vec<Finding>, String> {
    let git = |args: &[&str]| {
        crate::assurance_case::legacy::git(root)
            .args(args)
            .output()
            .map_err(|e| e.to_string())
    };
    let mb = git(&["merge-base", base, "HEAD"])?;
    if !mb.status.success() {
        return Err(String::from_utf8_lossy(&mb.stderr).trim().to_string());
    }
    let mb = String::from_utf8_lossy(&mb.stdout).trim().to_string();
    let after = std::fs::read_to_string(root.join(FILE)).unwrap_or_default();
    let diff = git(&["diff", "-z", "--name-only", &mb])?;
    let changed: Vec<String> = crate::assurance_case::legacy::names_z(&diff.stdout)
        .into_iter()
        .filter(|f| !kinded.covers(f))
        .collect();
    let finding = |line, msg, fix: &str| Finding {
        sr: "SR-59",
        file: PathBuf::from(FILE),
        line,
        level: Level::Red,
        msg,
        fix: Some(fix.into()),
    };
    let mut out: Vec<Finding> = touched(&after, &changed)
        .into_iter()
        .map(|(n, k)| {
            let file = k.split('\t').nth(1).unwrap_or_default().to_string();
            finding(
                n,
                format!("`{file}` changed in this branch but is not yet adopted"),
                "add a characterization test, trace the file to an R (drafted as observed behaviour, confirmed by the owner), then delete this line",
            )
        })
        .collect();
    let old = git(&["show", &format!("{mb}:{FILE}")])?;
    if old.status.success() {
        let before = String::from_utf8_lossy(&old.stdout).replace("\r\n", "\n");
        out.extend(grown(&before, &after).into_iter().map(|(n, k)| {
            finding(
                n,
                format!(
                    "`{}` was added to the debt list; lines may only be removed",
                    k.replace('\t', " ")
                ),
                "fix the finding instead of listing it",
            )
        }));
    }
    Ok(out)
}

/// Cụm của một tệp: thư mục tới hai cấp (`a/b/c.rs` → `a/b`, `a/x.rs` → `a`, `x.rs` → `.`).
pub fn cluster(file: &str) -> String {
    let parts: Vec<&str> = file.split('/').collect();
    match parts.len() {
        1 => ".".into(),
        2 => parts[0].into(),
        _ => format!("{}/{}", parts[0], parts[1]),
    }
}

/// Tên tệp bỏ đuôi, đủ riêng để tìm trong tệp khác; tên ngắn hay chung chung thì `None`.
pub fn stem(file: &str) -> Option<&str> {
    let name = file.rsplit('/').next().unwrap_or(file);
    let s = name.split('.').next().unwrap_or(name);
    const GENERIC: &[&str] = &[
        "index", "main", "init", "__init__", "test", "tests", "utils", "readme",
    ];
    (s.chars().count() >= 4 && !GENERIC.contains(&s.to_lowercase().as_str())).then_some(s)
}

/// `word` đứng riêng trong `text`: ký tự hai bên không phải chữ, số, `_` hay `-`.
pub fn mentions(text: &str, word: &str) -> bool {
    let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '-');
    text.match_indices(word).any(|(i, _)| {
        !part(text[..i].chars().next_back()) && !part(text[i + word.len()..].chars().next())
    })
}

/// `acf debt plan` (SR-60): các cụm còn tệp chưa áp. Churn là số commit trong `log` chạm ít
/// nhất một tệp chưa áp của cụm; blast radius là số tệp ngoài cụm, cùng đuôi với một tệp chưa
/// áp của cụm, nhắc tên tệp ấy (tệp `.ts` nạp tệp `.ts`; chương sách nhắc chữ trùng tên thì
/// không tính). Xếp theo churn cộng blast radius giảm dần, rồi số tệp chưa áp, rồi tên. `log` là
/// đầu ra của `git log --format=format:@ --name-only`; `all`: (tệp, nội dung) của repo.
pub fn plan(text: &str, log: &str, all: &[(String, Option<String>)]) -> Vec<String> {
    let mut files: BTreeMap<String, usize> = BTreeMap::new();
    let mut of: BTreeMap<String, String> = BTreeMap::new();
    for (_, k) in entries(text) {
        let mut p = k.split('\t');
        if p.next() == Some(UNADOPTED) {
            if let Some(f) = p.next() {
                let c = cluster(f);
                *files.entry(c.clone()).or_default() += 1;
                of.insert(f.to_string(), c);
            }
        }
    }
    let mut churn: BTreeMap<&str, usize> = BTreeMap::new();
    for commit in log.split('@').skip(1) {
        let hit: std::collections::BTreeSet<&str> = commit
            .lines()
            .filter_map(|l| of.get(l.trim()).map(String::as_str))
            .collect();
        for c in hit {
            *churn.entry(c).or_default() += 1;
        }
    }
    let ext = |f: &str| {
        let name = f.rsplit('/').next().unwrap_or(f);
        name.rsplit_once('.').map(|(_, e)| e.to_string())
    };
    let blast = |c: &str| {
        let stems: Vec<(&str, Option<String>)> = of
            .iter()
            .filter(|(_, k)| k.as_str() == c)
            .filter_map(|(f, _)| stem(f).map(|s| (s, ext(f))))
            .collect();
        all.iter()
            .filter(|(p, _)| cluster(p) != c)
            .filter(|(p, t)| {
                t.as_deref().is_some_and(|t| {
                    stems
                        .iter()
                        .any(|(s, e)| e.is_some() && *e == ext(p) && mentions(t, s))
                })
            })
            .count()
    };
    let mut rows: Vec<(usize, usize, usize, &String)> = files
        .iter()
        .map(|(c, n)| (churn.get(c.as_str()).copied().unwrap_or(0), blast(c), *n, c))
        .collect();
    rows.sort_by(|a, b| {
        (b.0 + b.1)
            .cmp(&(a.0 + a.1))
            .then(b.2.cmp(&a.2))
            .then(a.3.cmp(b.3))
    });
    rows.iter()
        .map(|(ch, bl, n, c)| format!("{c}\t{n} files not yet adopted\tchurn {ch}\tblast {bl}"))
        .collect()
}

/// `plan` trên danh sách nợ và lịch sử git của `root`. Trả (lời in, mã thoát).
pub fn plan_at(root: &Path) -> (String, u8) {
    let Ok(text) = std::fs::read_to_string(root.join(FILE)) else {
        return (
            format!("acf debt plan: no {FILE} here; run `acf debt record` first\n"),
            1,
        );
    };
    let log = crate::assurance_case::legacy::git(root)
        .args(["log", "--format=format:@", "--name-only"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    let all = crate::trace::load_files(root).unwrap_or_default();
    let rows = plan(&text, &log, &all);
    if rows.is_empty() {
        return ("every file is adopted\n".into(), 0);
    }
    let mut s = String::new();
    for r in &rows {
        s += r;
        s.push('\n');
    }
    s += &format!(
        "{} clusters; adopt them in this order, one slice each (C-147)\n",
        rows.len()
    );
    (s, 0)
}

/// Dòng của `acf status` (SR-55): số dòng nợ và số tệp chưa áp; `None` khi chưa có danh sách.
pub fn status_line(root: &Path) -> Option<String> {
    let text = std::fs::read_to_string(root.join(FILE)).ok()?;
    let all = entries(&text);
    let u = all
        .iter()
        .filter(|(_, k)| k.split('\t').next() == Some(UNADOPTED))
        .count();
    Some(format!(
        "debt {FILE}: {} findings, {u} of them files not yet adopted (acf debt plan)",
        all.len()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assurance_case::legacy::Kinded;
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
        assert_eq!(entries(&text).len(), 3, "{text}");
        assert!(text.contains("SR-7\tb.rs\tuntraced\n") && !text.contains("SR-16"));
        // Số dòng đổi mà lỗi vẫn là lỗi cũ; một lỗi mới thì còn đỏ.
        let later = vec![
            red("SR-13", "a.md", 7, "link x"),
            red("SR-13", "a.md", 12, "link x"),
            red("SR-13", "a.md", 20, "link y"),
            red("SR-7", "b.rs", 1, "untraced"),
            note,
        ];
        let (f, n, u) = apply(later, &text);
        assert_eq!((n, u), (3, 1));
        let msgs: Vec<_> = f.iter().map(|x| (x.sr, x.msg.as_str())).collect();
        assert_eq!(msgs, [("SR-13", "link y"), ("SR-16", "n")]);
        // Sửa một lỗi mà không xoá dòng của nó thì dòng ấy đỏ.
        let (f, n, u) = apply(
            vec![red("SR-13", "a\\x.md", 1, "link x")],
            "SR-13\ta/x.md\tlink x\nSR-13\ta.md\tlink x\n",
        );
        assert_eq!((n, u), (1, 0));
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].sr, f[0].line), ("SR-59", 2));
        assert!(f[0].msg.contains("SR-13 a.md link x"), "{}", f[0].msg);
        // Lỗi của chính SR-59 không bao giờ được trừ.
        let (f, n, _) = apply(
            vec![red("SR-59", "acf-debt.txt", 1, "u")],
            "SR-59\tacf-debt.txt\tu\n",
        );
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
        assert_eq!(
            summary(Some((3, 1))),
            "debt: 3 findings left in acf-debt.txt, 1 of them files not yet adopted\n"
        );
        let t = "SR-7\ta.rs\tu\nSR-13\tb.md\tl\nSR-7\tc.rs\tu\n";
        let ch = [
            "b.md".to_string(),
            "c.rs".to_string(),
            "a.rs.bak".to_string(),
        ];
        assert_eq!(touched(t, &ch), [(3, "SR-7\tc.rs\tu".to_string())]);
    }

    #[test]
    fn sr59_lenh_record_va_base() {
        let d = testutil::repo(&[("x.md", "x\n")]);
        let (f, n) = settle(&d, vec![red("SR-13", "x.md", 1, "l")]);
        assert_eq!((f.len(), n), (1, None));
        assert!(
            sr59_base(&d, "base", &Kinded::default())
                .unwrap()
                .is_empty(),
            "chưa có danh sách ở nhánh gốc"
        );
        let (out, code) = write_record(&d, &[red("SR-13", "x.md", 1, "l")]);
        assert_eq!(
            (out.as_str(), code),
            ("wrote 1 findings to acf-debt.txt\n", 0)
        );
        let (f, n) = settle(&d, vec![red("SR-13", "x.md", 4, "l")]);
        assert_eq!((f.len(), n), (0, Some((1, 0))));
        let (out, code) = write_record(&d, &[]);
        assert_eq!(code, 1, "{out}");
        assert!(out.contains("already exists"));
        testutil::git(&d, &["add", "-A"]);
        testutil::git(&d, &["commit", "-q", "-m", "nợ"]);
        testutil::git(&d, &["checkout", "-q", "-b", "pr"]);
        std::fs::write(d.join(FILE), "SR-13\tx.md\tl\nSR-13\tx.md\tm\n").unwrap();
        let f = sr59_base(&d, "base", &Kinded::default()).unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].sr, f[0].line, f[0].level), ("SR-59", 2, Level::Red));
        assert!(f[0].msg.contains("SR-13 x.md m"), "{}", f[0].msg);
        assert!(sr59_base(&d, "no-such-branch", &Kinded::default()).is_err());
        // Sửa một tệp còn dòng SR-7 thì đỏ, kể cả khi danh sách không đổi.
        std::fs::write(d.join(FILE), "SR-7\tx.md\tu\n").unwrap();
        testutil::git(&d, &["commit", "-qam", "vùng"]);
        testutil::git(&d, &["branch", "-f", "base"]);
        std::fs::write(d.join("x.md"), "y\n").unwrap();
        let f = sr59_base(&d, "base", &Kinded::default()).unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].sr, f[0].line, f[0].level), ("SR-59", 1, Level::Red));
        assert!(f[0].msg.contains("`x.md` changed"), "{}", f[0].msg);
        assert!(f[0]
            .fix
            .as_deref()
            .unwrap_or("")
            .contains("characterization test"));
        // Tệp đã có loại (sổ, hồ sơ cũ) thì không coi là chưa áp (C-150).
        assert!(sr59_base(
            &d,
            "base",
            &Kinded {
                legacy: vec!["x.md".into()],
                logs: vec![],
                frozen: vec![],
                ..Default::default()
            },
        )
        .unwrap()
        .is_empty());
    }

    #[test]
    fn sr59_ten_tep_la() {
        // Tên tệp có `"` hay tab thì `git diff --name-only` (không `-z`) bọc trong ngoặc kép và
        // thoát ký tự, nên không khớp dòng nợ; đọc bằng `-z` thì khớp.
        let d = testutil::repo(&[("a\"b.rs", "x\n"), (FILE, "SR-7\ta\"b.rs\tu\n")]);
        testutil::git(&d, &["checkout", "-q", "-b", "pr"]);
        std::fs::write(d.join("a\"b.rs"), "y\n").unwrap();
        let f = sr59_base(&d, "base", &Kinded::default()).unwrap();
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(f[0].msg.contains("`a\"b.rs` changed"), "{}", f[0].msg);
    }

    #[test]
    fn sr60_xep_cum_theo_churn() {
        assert_eq!(cluster("x.rs"), ".");
        assert_eq!(cluster("a/x.rs"), "a");
        assert_eq!(cluster("a/b/c/x.rs"), "a/b");
        let t = "SR-7\tsrc/a/x.ts\tu\nSR-7\tsrc/a/y.ts\tu\nSR-7\tsrc/b/z.ts\tu\nSR-7\tREADME.md\tu\nSR-7\tdocs/q.md\tu\nSR-13\tsrc/c/w.ts\tl\n";
        let log = "@\n\nsrc/b/z.ts\nsrc/a/x.ts\n@\n\nsrc/b/z.ts\n@\n\nsrc/a/x.ts\nsrc/a/y.ts\nsrc/c/w.ts\n@\n\nsrc/b/z.ts\n";
        assert_eq!(
            plan(t, log, &[]),
            [
                "src/b\t1 files not yet adopted\tchurn 3\tblast 0",
                "src/a\t2 files not yet adopted\tchurn 2\tblast 0",
                ".\t1 files not yet adopted\tchurn 0\tblast 0",
                "docs\t1 files not yet adopted\tchurn 0\tblast 0",
            ]
        );
        assert!(plan("SR-13\ta\tl\n", log, &[]).is_empty());
        // Blast radius: tệp ngoài cụm nhắc tên tệp của cụm; trong cụm thì không tính.
        let t = "SR-7\tlib/core/ledger.ts\tu\nSR-7\tapp/ui/view.ts\tu\n";
        let all = [
            (
                "app/ui/view.ts".to_string(),
                Some("import { x } from '../../lib/core/ledger'".to_string()),
            ),
            (
                "app/api/h.ts".to_string(),
                Some("ledger.ts and ledgers".to_string()),
            ),
            ("lib/core/other.ts".to_string(), Some("ledger".to_string())),
            ("app/api/n.md".to_string(), Some("ledger".to_string())),
            ("app/api/noext".to_string(), Some("ledger".to_string())),
            (
                "docs/a.md".to_string(),
                Some("sub-ledger, my_ledger".to_string()),
            ),
            ("bin.dat".to_string(), None),
        ];
        assert_eq!(
            plan(t, "", &all),
            [
                "lib/core\t1 files not yet adopted\tchurn 0\tblast 2",
                "app/ui\t1 files not yet adopted\tchurn 0\tblast 0",
            ]
        );
        assert_eq!(stem("a/ledger.test.ts"), Some("ledger"));
        assert_eq!(stem("a/abc.ts"), None);
        assert_eq!(stem("a/Index.ts"), None);
        assert_eq!(stem("main.rs"), None);
        for (text, hit) in [
            ("ledger", true),
            ("(ledger)", true),
            ("my_ledger", false),
            ("sub-ledger", false),
            ("ledger_x", false),
            ("ledger-x", false),
            ("xledger ", false),
            ("ledgerx", false),
            ("ledgers", false),
        ] {
            assert_eq!(mentions(text, "ledger"), hit, "{text}");
        }
        // Tệp khác đuôi không tính, kể cả khi nhắc tên.
        let all = [
            ("r/c/one.ts".to_string(), Some("xray".to_string())),
            ("r/c/two.ts".to_string(), Some("xray".to_string())),
            ("r/c/three.ts".to_string(), Some("xray".to_string())),
            ("r/c/a.md".to_string(), Some("xray".to_string())),
            ("r/c/b.md".to_string(), Some("xray".to_string())),
            ("r/c/c.md".to_string(), Some("xray".to_string())),
            ("r/c/d.md".to_string(), Some("xray".to_string())),
        ];
        // Xếp theo churn cộng blast radius: p/a (0 + 3) trước q/b (2 + 0, nhiều tệp hơn).
        let t = "SR-7\tp/a/xray.ts\tu\nSR-7\tq/b/yoke.ts\tu\nSR-7\tq/b/zeta.ts\tu\n";
        let log = "@\nq/b/yoke.ts\n@\nq/b/zeta.ts\n";
        assert_eq!(
            plan(t, log, &all),
            [
                "p/a\t1 files not yet adopted\tchurn 0\tblast 3",
                "q/b\t2 files not yet adopted\tchurn 2\tblast 0",
            ]
        );
        let d = testutil::repo(&[("s/a/x.rs", "x\n"), ("y.rs", "y\n")]);
        assert_eq!(plan_at(&d).1, 1);
        std::fs::write(d.join(FILE), "SR-7\ts/a/x.rs\tu\n").unwrap();
        let (out, code) = plan_at(&d);
        assert_eq!(code, 0);
        assert_eq!(out, "s/a\t1 files not yet adopted\tchurn 1\tblast 0\n1 clusters; adopt them in this order, one slice each (C-147)\n");
        std::fs::write(d.join(FILE), "SR-13\ty.rs\tl\n").unwrap();
        assert_eq!(plan_at(&d), ("every file is adopted\n".to_string(), 0));
    }

    #[test]
    fn sr55_dong_no() {
        let d = testutil::dir(&[]);
        assert_eq!(status_line(&d), None);
        testutil::write(&d, &[(FILE, "# x\nSR-7\ta\tu\nSR-13\tb\tl\nSR-7\tc\tu\n")]);
        assert_eq!(
            status_line(&d).as_deref(),
            Some("debt acf-debt.txt: 3 findings, 2 of them files not yet adopted (acf debt plan)")
        );
    }
}
