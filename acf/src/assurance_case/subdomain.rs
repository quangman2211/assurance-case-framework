//! Luật của gói `ddd` cho bảng Subdomains.

use std::path::Path;

use crate::assurance_case::method::column_key;
use crate::assurance_case::proof1::{codes, Dossier, Finding, Level};
use crate::table::{Row, Table};
use crate::trace::Graph;

/// Cột bảng Subdomains phải có khi bật `ddd`.
const COLUMNS: [&str; 5] = ["subdomain", "type", "actor", "use case", "entity"];
/// Cột không được để trống.
const REQUIRED: [&str; 4] = ["subdomain", "actor", "use case", "entity"];
const TYPES: [&str; 3] = ["core", "supporting", "generic"];

fn empty(cell: &str) -> bool {
    matches!(cell.trim(), "" | "…" | "-")
}

fn col(t: &Table, key: &str) -> Option<usize> {
    t.header.iter().position(|h| column_key(h) == key)
}

fn cell<'a>(t: &Table, r: &'a Row, key: &str) -> &'a str {
    col(t, key)
        .and_then(|i| r.cells.get(i))
        .map(String::as_str)
        .unwrap_or("")
}

/// Dãy từ (chữ, số liền nhau), viết thường.
pub fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Dãy từ của các tên ở gốc dự án: bỏ đuôi tệp, bỏ tên bắt đầu bằng `.` và `target`; trong
/// repo git bỏ cả tên mà `.gitignore` loại (`trace::project_root_names`).
pub fn root_words(root: &Path) -> Vec<Vec<String>> {
    let kept = crate::trace::project_root_names(root);
    let Ok(it) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut out: Vec<Vec<String>> = it
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name == "target" {
                return None;
            }
            if kept.as_ref().is_some_and(|k| !k.contains(&name)) {
                return None;
            }
            let stem = if e.path().is_file() {
                Path::new(&name)
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or(name)
            } else {
                name
            };
            let w = words(&stem);
            (!w.is_empty()).then_some(w)
        })
        .collect();
    out.sort();
    out
}

fn contains_seq(hay: &[String], needle: &[String]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

/// Mã ở cột Codes của Unknowns, kể cả mã SD.
fn exempt_ids(d: &Dossier) -> Vec<String> {
    d.tables
        .iter()
        .filter(|t| t.col("Codes").is_some() && t.col("Unknown (TBD/TBR)").is_some())
        .flat_map(|t| t.rows.iter().map(move |r| t.cell(r, "Codes").to_string()))
        .flat_map(|c| {
            c.split(|ch: char| !(ch.is_alphanumeric() || ch == '-'))
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

pub fn sr37(d: &Dossier, g: &Graph, root_words: &[Vec<String>]) -> Vec<Finding> {
    let exempt = exempt_ids(d);
    let level = |id: &str| {
        if exempt.iter().any(|e| e == id || e == "SR-37") {
            Level::Exempt
        } else {
            Level::Red
        }
    };
    let mut out = Vec::new();
    // Bảng Subdomains thuộc problem space; bảng Design cũng có thể có cột Subdomain.
    let in_problem = |t: &Table| {
        t.file
            .to_string_lossy()
            .replace('\\', "/")
            .contains("problem-space")
    };
    for t in d
        .tables
        .iter()
        .filter(|t| in_problem(t) && col(t, "subdomain").is_some())
    {
        let mk = |line: usize, level: Level, msg: String| Finding {
            sr: "SR-37",
            file: t.file.clone(),
            line,
            level,
            msg,
            fix: None,
        };
        let head_line = t.rows.first().map_or(1, |r| r.line.saturating_sub(2));
        for c in COLUMNS.iter().filter(|c| col(t, c).is_none()) {
            out.push(mk(
                head_line,
                level(""),
                format!("Subdomains table has no `{c}` column (method pack ddd)"),
            ));
        }
        for r in &t.rows {
            let id = r.cells.first().map(|s| s.trim()).unwrap_or("");
            for c in REQUIRED.iter().filter(|c| col(t, c).is_some()) {
                if empty(cell(t, r, c)) {
                    out.push(mk(r.line, level(id), format!("{id}: `{c}` is empty")));
                }
            }
            let ty = cell(t, r, "type");
            if col(t, "type").is_some() {
                if empty(ty) {
                    out.push(mk(
                        r.line,
                        Level::Mark,
                        format!("{id}: type not settled yet; the owner settles it at gate 1"),
                    ));
                } else if !TYPES.contains(&ty.trim().to_lowercase().as_str()) {
                    out.push(mk(
                        r.line,
                        level(id),
                        format!(
                            "{id}: type `{}` is not core, supporting or generic",
                            ty.trim()
                        ),
                    ));
                }
            }
            let traced = r
                .cells
                .iter()
                .flat_map(|c| codes(c))
                .any(|c| g.reaches_goal(&c));
            if !traced {
                out.push(mk(
                    r.line,
                    level(id),
                    format!("{id}: traces to no R or Goal"),
                ));
            }
            let name = cell(t, r, "subdomain");
            let nw = words(name);
            if name.contains('`') {
                out.push(mk(
                    r.line,
                    Level::Mark,
                    format!(
                        "{id}: name holds a code span; name the business work, not the software"
                    ),
                ));
            } else if let Some(hit) = root_words.iter().find(|rw| contains_seq(&nw, rw)) {
                out.push(mk(
                    r.line,
                    Level::Mark,
                    format!(
                        "{id}: name holds `{}`, a name at the project root; name the business work, not the software",
                        hit.join(" ")
                    ),
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table;

    fn dossier(sd: &str, unknown: &str) -> Dossier {
        let text = format!(
            "| ID | Requirement |\n|---|---|\n| R-1 | r |\n\n{sd}\n\n| Codes | Unknown (TBD/TBR) | Answered by |\n|---|---|---|\n| {unknown} | x | y |\n"
        );
        Dossier {
            tables: table::parse(Path::new("problem-space/domain-knowledge.md"), &text),
        }
    }

    const HEAD: &str = "| ID | Subdomain | Actor | Use case (what) | Entity | Type (core, supporting, generic) | Source |\n|---|---|---|---|---|---|---|\n";

    fn run(rows: &str, unknown: &str, roots: &[&[&str]]) -> Vec<(Level, String)> {
        let d = dossier(&format!("{HEAD}{rows}"), unknown);
        let rw: Vec<Vec<String>> = roots
            .iter()
            .map(|r| r.iter().map(|s| s.to_string()).collect())
            .collect();
        sr37(&d, &Graph::new(&d), &rw)
            .into_iter()
            .map(|f| (f.level, f.msg))
            .collect()
    }

    #[test]
    fn dong_day_du_thi_xanh() {
        assert!(run(
            "| SD-1 | Ticket sales | Buyer | Buy a ticket | Ticket | core | R-1 |\n",
            "",
            &[]
        )
        .is_empty());
        assert!(run(
            "| SD-1 | Ticket sales | Buyer | Buy | Ticket | Supporting | R-1 |\n",
            "",
            &[]
        )
        .is_empty());
        assert!(run(
            "| SD-1 | Ticket sales | Buyer | Buy | Ticket | GENERIC | R-1 |\n",
            "",
            &[]
        )
        .is_empty());
    }

    #[test]
    fn o_trong_va_loai_sai() {
        let f = run("| SD-1 | Sales | … | - |  | core | R-1 |\n", "", &[]);
        assert_eq!(
            f,
            vec![
                (Level::Red, "SD-1: `actor` is empty".into()),
                (Level::Red, "SD-1: `use case` is empty".into()),
                (Level::Red, "SD-1: `entity` is empty".into()),
            ]
        );
        let f = run("|  | | a | b | c | gold | R-1 |\n", "", &[]);
        assert_eq!(
            f,
            vec![
                (Level::Red, ": `subdomain` is empty".into()),
                (
                    Level::Red,
                    ": type `gold` is not core, supporting or generic".into()
                ),
            ]
        );
        let f = run("| SD-1 | Sales | a | b | c | … | R-1 |\n", "", &[]);
        assert_eq!(
            f,
            vec![(
                Level::Mark,
                "SD-1: type not settled yet; the owner settles it at gate 1".into()
            )]
        );
    }

    #[test]
    fn truy_ve_r() {
        assert_eq!(
            run("| SD-1 | Sales | a | b | c | core | C-9 |\n", "", &[]),
            vec![(Level::Red, "SD-1: traces to no R or Goal".into())]
        );
        // Qua một dòng trung gian: K-1 dùng cho R-1.
        let d = dossier(
            &format!("{HEAD}| SD-1 | Sales | a | b | c | core | K-1 |\n\n| ID | K | Used by |\n|---|---|---|\n| K-1 | k | R-1 |"),
            "",
        );
        assert!(sr37(&d, &Graph::new(&d), &[]).is_empty());
    }

    #[test]
    fn mien_qua_unknowns() {
        let f = run("| SD-1 | Sales | | b | c | gold | C-9 |\n", "SD-1", &[]);
        assert!(f.iter().all(|(l, _)| *l == Level::Exempt), "{f:?}");
        assert_eq!(f.len(), 3);
        let f = run(
            "| SD-1 | Sales | | b | c | core | R-1 |\n",
            "SD-2, SR-37",
            &[],
        );
        assert_eq!(f, vec![(Level::Exempt, "SD-1: `actor` is empty".into())]);
        let f = run("| SD-1 | Sales | | b | c | core | R-1 |\n", "SD-11", &[]);
        assert_eq!(f[0].0, Level::Red);
    }

    #[test]
    fn thieu_cot() {
        let d = dossier(
            "| ID | subdomain (name) | Type |\n|---|---|---|\n| SD-1 | Sales | core |",
            "",
        );
        let f = sr37(&d, &Graph::new(&d), &[]);
        let msgs: Vec<_> = f
            .iter()
            .filter(|f| f.msg.contains("column"))
            .map(|f| (f.level, f.line, f.msg.clone()))
            .collect();
        assert_eq!(
            msgs,
            vec![
                (
                    Level::Red,
                    5,
                    "Subdomains table has no `actor` column (method pack ddd)".into()
                ),
                (
                    Level::Red,
                    5,
                    "Subdomains table has no `use case` column (method pack ddd)".into()
                ),
                (
                    Level::Red,
                    5,
                    "Subdomains table has no `entity` column (method pack ddd)".into()
                ),
            ]
        );
        let d = dossier(
            "| ID | Subdomain | Actor | Use case | Entity |\n|---|---|---|---|---|",
            "SR-37",
        );
        assert_eq!(
            sr37(&d, &Graph::new(&d), &[])
                .iter()
                .map(|f| (f.level, f.line))
                .collect::<Vec<_>>(),
            vec![(Level::Exempt, 1)]
        );
        // Bảng Design có cột Subdomain thì không xét.
        let mut d = dossier("", "");
        d.tables.extend(table::parse(
            Path::new("solution-space/design.md"),
            "| Bounded context | Subdomain |\n|---|---|\n| a | |\n",
        ));
        assert!(sr37(&d, &Graph::new(&d), &[]).is_empty());
        let mut d = dossier("", "");
        d.tables.extend(table::parse(
            Path::new("problem-space.md"),
            "| ID | Subdomain |\n|---|---|\n",
        ));
        assert_eq!(
            sr37(&d, &Graph::new(&d), &[]).len(),
            4,
            "single-file dossier is checked"
        );
        // Bảng không có cột Subdomain thì không xét.
        let d = dossier("| ID | Name |\n|---|---|\n| X-1 | a |", "");
        assert!(sr37(&d, &Graph::new(&d), &[]).is_empty());
    }

    #[test]
    fn luat_ten() {
        let f = run(
            "| SD-1 | The `acf` tool | a | b | c | core | R-1 |\n",
            "",
            &[],
        );
        assert_eq!(
            f,
            vec![(
                Level::Mark,
                "SD-1: name holds a code span; name the business work, not the software".into()
            )]
        );
        let f = run(
            "| SD-1 | Domain knowledge editing | a | b | c | core | R-1 |\n",
            "",
            &[&["checks"], &["domain", "knowledge"]],
        );
        assert_eq!(f, vec![(Level::Mark, "SD-1: name holds `domain knowledge`, a name at the project root; name the business work, not the software".into())]);
        assert!(run(
            "| SD-1 | Domain editing knowledge | a | b | c | core | R-1 |\n",
            "",
            &[&["domain", "knowledge"]]
        )
        .is_empty());
        assert!(run(
            "| SD-1 | Checkse | a | b | c | core | R-1 |\n",
            "",
            &[&["checks"]]
        )
        .is_empty());
    }

    #[test]
    fn tu_va_ten_goc() {
        assert_eq!(words("Use-case: A1 b"), vec!["use", "case", "a1", "b"]);
        assert!(!contains_seq(&words("a b"), &[]));
        let d = std::env::temp_dir().join(format!("acf-sr37-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("domain-model")).unwrap();
        std::fs::create_dir_all(d.join("target")).unwrap();
        std::fs::create_dir_all(d.join(".git")).unwrap();
        std::fs::write(d.join("README.md"), "x").unwrap();
        std::fs::write(d.join(".env"), "x").unwrap();
        assert_eq!(
            root_words(&d),
            vec![
                vec!["domain".to_string(), "model".into()],
                vec!["readme".into()]
            ]
        );
        assert!(root_words(&d.join("none")).is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }
}
