//! SR-16, phần tất định (C-40): một dòng bảng ghi "tra" phải có địa chỉ nguồn kiểm được;
//! một dòng ghi "chưa tra" phải có mã ở cột Codes của Unknowns.
//!
//! Dấu "tra" là một mục riêng trong ô (các mục cách nhau bằng `,` hay `;`): đúng chữ "tra",
//! có thể kèm ngày ("tra 11/12/2026", "tra ngày 11/12/2026"). Chữ "tra" trong câu văn
//! ("agent tra hoặc đo") không phải dấu (D-7). Bảng Unknowns không xét: dòng ở đó là việc
//! còn phải tra, cột "Answered by" ghi ai sẽ tra.
//!
//! Phần so câu trích với nguồn qua bộ não chỉ báo (C-40) và không nằm ở đây.

use crate::proof1::{Finding, Level};
use crate::table::{self, Table};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Các tệp `.md` git theo dõi, trừ `drafts/` (SR-16).
pub fn tracked_md(root: &Path) -> Result<Vec<PathBuf>, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z", "--", "*.md"])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter(|p| !p.is_empty() && !p.starts_with("drafts/"))
        .map(PathBuf::from)
        .collect())
}

fn items(cell: &str) -> impl Iterator<Item = String> + '_ {
    cell.split([',', ';']).map(|x| {
        x.trim()
            .trim_matches(|c: char| c == '*' || c == '(' || c == ')' || c.is_whitespace())
            .to_lowercase()
    })
}

/// dd/mm/yyyy, or yyyy-mm-dd (ISO 8601) for English dossiers (C-67).
fn is_date(s: &str) -> bool {
    ['/', '-'].iter().any(|sep| {
        let p: Vec<&str> = s.split(*sep).collect();
        p.len() == 3
            && p.iter()
                .all(|x| !x.is_empty() && x.chars().all(|c| c.is_ascii_digit()))
    })
}

fn is_tra(item: &str) -> bool {
    let w: Vec<&str> = item.split_whitespace().collect();
    match w.as_slice() {
        ["tra"] | ["looked", "up"] => true,
        ["tra", d] | ["looked", "up", d] => is_date(d),
        ["tra", "ngày", d] | ["looked", "up", "on", d] => is_date(d),
        _ => false,
    }
}

/// Địa chỉ trong kho (`isbn-…`/`oreilly-…` kèm "mục N"), hoặc URL kèm câu trích trong ngoặc kép.
fn has_source(line: &str) -> bool {
    let store = ["isbn-", "oreilly-"].iter().any(|p| {
        line.match_indices(p).any(|(i, _)| {
            let before = line[..i].chars().last();
            let after = line[i + p.len()..].chars().next();
            !before.is_some_and(|c| c.is_alphanumeric())
                && after.is_some_and(|c| c.is_ascii_alphanumeric())
        })
    });
    let section = ["mục", "section"].iter().any(|w| {
        line.match_indices(w).any(|(i, _)| {
            line[i + w.len()..]
                .trim_start()
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_digit())
        })
    });
    let url = line.contains("http://") || line.contains("https://");
    // Câu trích: một đoạn từ 3 ký tự trở lên nằm giữa hai dấu ngoặc kép.
    let quote = [('"', '"'), ('“', '”')].iter().any(|(open, close)| {
        line.match_indices(*open).any(|(i, _)| {
            let rest = &line[i + open.len_utf8()..];
            rest.find(*close)
                .is_some_and(|end| rest[..end].chars().count() >= 3)
        })
    });
    (store && section) || (url && quote)
}

fn is_unknowns(t: &Table) -> bool {
    t.header.iter().any(|h| h.contains("Unknown"))
}

/// Các mục ở cột Codes của bảng Unknowns: mã ("K-6") và thuật ngữ ("owner").
pub fn unknown_items(tables: &[Table]) -> BTreeSet<String> {
    tables
        .iter()
        .filter(|t| t.has_header(&["Codes"]) && is_unknowns(t))
        .flat_map(|t| t.rows.iter().map(move |r| t.cell(r, "Codes").to_string()))
        .flat_map(|c| items(&c).collect::<Vec<_>>())
        .filter(|x| !x.is_empty())
        .collect()
}

pub fn sr16(tables: &[Table], unknown: &BTreeSet<String>) -> Vec<Finding> {
    sr16_with(tables, unknown, &BTreeSet::new())
}

/// Địa chỉ trong kho cục bộ (SR-16, SR-39): `<mã> section <số>` với mã là tài liệu trong kho.
fn has_local_source(line: &str, local: &BTreeSet<String>) -> bool {
    local.iter().any(|id| {
        line.match_indices(id.as_str()).any(|(i, _)| {
            let before = line[..i].chars().last();
            let rest = &line[i + id.len()..];
            let rest = rest.strip_prefix('`').unwrap_or(rest);
            !before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '-' | '.' | '_'))
                && rest
                    .strip_prefix(" section ")
                    .and_then(|r| r.chars().next())
                    .is_some_and(|c| c.is_ascii_digit())
        })
    })
}

/// SR-16 với các mã của kho cục bộ cũng là địa chỉ kiểm được.
pub fn sr16_with(
    tables: &[Table],
    unknown: &BTreeSet<String>,
    local: &BTreeSet<String>,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for t in tables.iter().filter(|t| !is_unknowns(t)) {
        for r in &t.rows {
            let line_text = r.cells.join(" | ");
            let key = r
                .cells
                .first()
                .map(|c| c.trim().to_string())
                .unwrap_or_default();
            let in_unknowns = items(&key).any(|k| unknown.contains(k.trim_matches('`')));
            let level = if in_unknowns {
                Level::Exempt
            } else {
                Level::Red
            };
            let f = |level, msg: String| Finding {
                sr: "SR-16",
                file: t.file.clone(),
                line: r.line,
                level,
                msg,
                fix: None,
            };
            if r.cells.iter().any(|c| items(c).any(|x| is_tra(&x)))
                && !has_source(&line_text)
                && !has_local_source(&line_text, local)
            {
                out.push(f(
                    level,
                    format!("`{key}` says \"looked up\" without a checkable source address (BP-4)"),
                ));
            }
            if r.cells
                .iter()
                .any(|c| items(c).any(|x| x == "chưa tra" || x == "not looked up"))
            {
                out.push(f(Level::Mark, format!("`{key}` not looked up yet")));
                if !in_unknowns {
                    out.push(f(
                        Level::Red,
                        format!("`{key}` says \"not looked up\" but is not in the Codes column of Unknowns"),
                    ));
                }
            }
        }
    }
    out
}

pub fn load(root: &Path) -> Result<Vec<Table>, String> {
    let mut tables = Vec::new();
    for f in tracked_md(root)? {
        let text =
            std::fs::read_to_string(root.join(&f)).map_err(|e| format!("{}: {e}", f.display()))?;
        tables.extend(table::parse(&f, &text));
    }
    Ok(tables)
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNK: &str = "| Codes | Unknown (TBD/TBR) | Answered by |\n|---|---|---|\n| K-6, owner | tra nguồn | agent, tra |\n";

    fn run(text: &str) -> Vec<Finding> {
        let mut tables = table::parse(Path::new("a.md"), text);
        tables.extend(table::parse(Path::new("u.md"), UNK));
        let unk = unknown_items(&tables);
        sr16(&tables, &unk)
    }

    #[test]
    fn dau_tra() {
        assert!(!is_tra("tra 1//2026"));
        assert!(!is_tra("tra a/b/c"));
        assert!(!is_tra("tra 1/2"));
        assert!(is_date("1/12/2026"));
        assert!(!is_date("1/x/2026"));
    }

    #[test]
    fn nguon_kiem_duoc() {
        assert!(has_source("`isbn-978` mục 12"));
        assert!(!has_source("xisbn-978 mục 12"));
        assert!(!has_source("isbn- mục 12"));
        assert!(!has_source("isbn-978 mụcx"));
        assert!(
            !has_source("`isbn-978` 1234mục x"),
            "số phải đứng sau chữ mục"
        );
        assert!(!has_source("isbn-978"));
        assert!(has_source("https://a.b \"abc\""));
        assert!(!has_source("https://a.b \"ab\""));
        assert!(!has_source("\"abc\" không có url"));
    }

    #[test]
    fn doc_tep_git() {
        let d = crate::testutil::repo(&[
            ("a.md", "| ID | X |\n|---|---|\n| K-1 | tra |\n"),
            ("drafts/n.md", "| ID | X |\n|---|---|\n| K-2 | tra |\n"),
        ]);
        let t = load(&d).unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].rows[0].cells[0], "K-1");
    }

    #[test]
    fn dau_tra_cu() {
        assert!(is_tra("tra"));
        assert!(is_tra("tra 11/12/2026"));
        assert!(is_tra("tra ngày 11/12/2026"));
        assert!(is_tra("looked up"));
        assert!(is_tra("looked up 2026-12-12"));
        assert!(is_tra("looked up on 12/12/2026"));
        assert!(!is_tra("looked up on x"));
        assert!(!is_tra("looked"));
        assert!(is_date("2026-12-12"));
        assert!(!is_date("2026-12"));
        assert!(has_source("isbn-978 section 12"));
        assert!(!has_source("isbn-978 section x"));
        assert!(!is_tra("agent tra hoặc đo"));
        assert!(!is_tra("tra cứu"));
    }

    #[test]
    fn tra_co_nguon_thi_xanh() {
        let t = "| ID | Nguồn | Địa chỉ |\n|---|---|---|\n| K-1 | tra | `isbn-978123` mục 64 |\n| G | https://schema.org/X, \"The act of x\", tra 11/12/2026 | |\n";
        assert!(run(t).is_empty());
    }

    #[test]
    fn tra_thieu_nguon_thi_do() {
        let t = "| ID | Nguồn |\n|---|---|\n| K-1 | tra |\n| choice | https://schema.org/X, tra 11/12/2026 |\n| K-2 | `isbn-978123`, tra |\n";
        let f = run(t);
        assert_eq!(f.iter().filter(|x| x.level == Level::Red).count(), 3);
    }

    #[test]
    fn tra_trong_cau_van_khong_tinh() {
        let t = "| ID | Nội dung |\n|---|---|\n| R-3 | Bảng của đoạn được tra vẫn còn; agent tra hoặc đo |\n";
        assert!(run(t).is_empty());
    }

    #[test]
    fn chua_tra_can_unknowns() {
        let t = "| ID | Nguồn |\n|---|---|\n| K-6 | **chưa tra** |\n| actor | chưa tra |\n| owner | coined (x, chưa tra) |\n";
        let f = run(t);
        let red: Vec<_> = f.iter().filter(|x| x.level == Level::Red).collect();
        assert_eq!(red.len(), 1);
        assert!(red[0].msg.contains("actor"));
        assert_eq!(f.iter().filter(|x| x.level == Level::Mark).count(), 3);
    }

    #[test]
    fn not_looked_up_is_marked() {
        let f = run("| ID | Source |\n|---|---|\n| actor | not looked up |\n");
        assert_eq!(f.iter().filter(|x| x.level == Level::Mark).count(), 1);
        assert_eq!(f.iter().filter(|x| x.level == Level::Red).count(), 1);
    }

    #[test]
    fn bang_unknowns_khong_xet() {
        assert!(run("").is_empty());
    }

    #[test]
    fn dia_chi_kho_cuc_bo() {
        let ids: BTreeSet<String> = ["ddd".to_string(), "a.b".into()].into();
        assert!(has_local_source("ddd section 3 paragraph 1", &ids));
        assert!(has_local_source("x `a.b` section 1", &ids));
        assert!(!has_local_source("xddd section 3", &ids));
        assert!(!has_local_source("my-ddd section 3", &ids));
        assert!(!has_local_source("ddd section x", &ids));
        assert!(!has_local_source("ddd mục 3", &ids));
        assert!(!has_local_source("zzz section 3", &ids));
        assert!(!has_local_source("ddd section 3", &BTreeSet::new()));
        let t = crate::table::parse(
            std::path::Path::new("k.md"),
            "| ID | K | Source |\n|---|---|---|\n| K-1 | k | tra; ddd section 2 paragraph 1 |\n",
        );
        assert!(sr16_with(&t, &BTreeSet::new(), &ids).is_empty());
        assert_eq!(sr16(&t, &BTreeSet::new()).len(), 1);
    }
}
