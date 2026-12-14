//! SR-19 (C-52, C-54): mỗi K ghi rõ ô của mô hình 4 ô và có nguồn đúng với ô đó.
//! - ① public fact: Evidence có "tra", "đo" hoặc một mã MS;
//! - ③ private fact: Evidence hoặc Verified by có "chủ dự án" và một ngày dd/mm/yyyy;
//! - ② và ④ là lựa chọn, không ghi thành K.
//!
//! K có mã ở cột Codes của Unknowns thì chỉ báo (C-37).
//!
//! SR-20 (C-52): bảng Unknowns là bản đồ khoảng trống. Mỗi dòng ghi ô và lý do; ô ③, ④
//! do chủ dự án trả lời, ô ①, ② do agent.

use crate::assurance_case::proof1::{Dossier, Finding, Level};
use crate::table::Table;

/// Có một ngày dạng dd/mm/yyyy hoặc yyyy-mm-dd (ISO 8601, cho mẫu tiếng Anh, C-67)
/// trong chuỗi không.
pub fn has_date(s: &str) -> bool {
    let b = s.as_bytes();
    let digits = |w: &[u8], at: &[usize]| at.iter().all(|&i| w[i].is_ascii_digit());
    b.windows(10).any(|w| {
        (w[2] == b'/' && w[5] == b'/' && digits(w, &[0, 1, 3, 4, 6, 7, 8, 9]))
            || (w[4] == b'-' && w[7] == b'-' && digits(w, &[0, 1, 2, 3, 5, 6, 8, 9]))
    })
}

/// Chủ dự án, viết tiếng Việt hay bằng prefLabel `owner` (C-67).
fn names_owner(s: &str) -> bool {
    s.to_lowercase().contains("chủ dự án") || has_word(s, "owner")
}

/// Từ đứng riêng (không nằm trong chữ khác), so không phân biệt hoa thường.
fn has_word(s: &str, w: &str) -> bool {
    let s = s.to_lowercase();
    s.match_indices(w).any(|(i, _)| {
        let before = s[..i].chars().next_back();
        let after = s[i + w.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

/// Lỗi của một dòng K, hoặc None nếu đúng.
pub fn problem(quadrant: &str, evidence: &str, verified: &str) -> Option<String> {
    match quadrant.trim() {
        "①" => {
            let ok = ["tra", "đo", "looked up", "measured"]
                .iter()
                .any(|w| has_word(evidence, w))
                || evidence.contains("MS-");
            (!ok).then(|| "quadrant ① needs Evidence with \"looked up\", \"measured\" (or \"tra\", \"đo\") or an MS".to_string())
        }
        "③" => {
            let both = format!("{evidence} {verified}");
            let ok = names_owner(&both) && has_date(&both);
            (!ok).then(|| "quadrant ③ needs \"owner\" (or \"chủ dự án\") and a date (dd/mm/yyyy or yyyy-mm-dd)".to_string())
        }
        "②" | "④" => Some(
            "quadrants ② and ④ are choices: record them in the Design or choices.md, not as K"
                .into(),
        ),
        "" => Some("missing quadrant (Quadrant)".into()),
        q => Some(format!("quadrant `{q}` is invalid; only ① or ③")),
    }
}

fn is_k_table(t: &Table) -> bool {
    t.has_header(&["ID", "Verified by, date", "Re-verification"])
}

pub fn sr19(d: &Dossier) -> Vec<Finding> {
    let unknown = d.unknown_codes();
    let mut out = Vec::new();
    for t in d.tables.iter().filter(|t| is_k_table(t)) {
        for r in &t.rows {
            let kid = t.cell(r, "ID");
            let msg = if t.col("Quadrant").is_none() {
                Some("the K table lacks the Quadrant column".to_string())
            } else {
                problem(
                    t.cell(r, "Quadrant"),
                    t.cell(r, "Evidence"),
                    t.cell(r, "Verified by, date"),
                )
            };
            if let Some(m) = msg {
                let level = if unknown.contains(kid) {
                    Level::Exempt
                } else {
                    Level::Red
                };
                out.push(Finding {
                    sr: "SR-19",
                    file: t.file.clone(),
                    line: r.line,
                    level,
                    msg: format!("{kid}: {m}"),
                    fix: None,
                });
            }
        }
    }
    out
}

/// Lỗi của một dòng Unknowns, hoặc None nếu đúng.
pub fn gap_problem(quadrant: &str, why: &str, by: &str) -> Option<String> {
    let (who, ok) = match quadrant.trim() {
        "①" | "②" => ("agent", by.to_lowercase().contains("agent")),
        "③" | "④" => ("owner", names_owner(by)),
        "" => return Some("missing quadrant (Quadrant)".into()),
        q => return Some(format!("quadrant `{q}` is invalid")),
    };
    if why.trim().is_empty() {
        Some("missing reason (Why this quadrant)".into())
    } else if !ok {
        Some(format!(
            "quadrant {} must be answered by {who}",
            quadrant.trim()
        ))
    } else {
        None
    }
}

/// SR-43: cách sửa cho một lỗi của dòng Unknowns.
fn gap_fix(problem: &str, quadrant: &str, loc: &str) -> String {
    if problem.starts_with("the Unknowns table lacks") {
        format!("add the Quadrant and Why this quadrant columns to the header of the Unknowns table above {loc}")
    } else if problem.starts_with("missing quadrant") {
        format!("write ①, ②, ③ or ④ in the Quadrant cell of the Unknowns row at {loc}")
    } else if problem.ends_with("is invalid") {
        format!("replace `{quadrant}` with ①, ②, ③ or ④ in the Quadrant cell of the Unknowns row at {loc}")
    } else if problem.starts_with("missing reason") {
        format!("fill the Why this quadrant cell of the Unknowns row at {loc}")
    } else if problem.ends_with("by owner") {
        format!("write \"owner\" or \"chủ dự án\" in the Answered by cell of the Unknowns row at {loc}, or move the row to ① or ② if the agent can answer it")
    } else {
        format!("write \"agent\" in the Answered by cell of the Unknowns row at {loc}, or move the row to ③ or ④ if only the owner can answer it")
    }
}

pub fn sr20(d: &Dossier) -> Vec<Finding> {
    let mut out = Vec::new();
    for t in d
        .tables
        .iter()
        .filter(|t| t.has_header(&["Unknown (TBD/TBR)"]))
    {
        for r in &t.rows {
            let msg = if t.col("Quadrant").is_none() {
                Some("the Unknowns table lacks the Quadrant column".to_string())
            } else {
                gap_problem(
                    t.cell(r, "Quadrant"),
                    t.cell(r, "Why this quadrant"),
                    t.cell(r, "Answered by"),
                )
            };
            if let Some(m) = msg {
                let loc = crate::assurance_case::proof1::at(t, r);
                let fix = gap_fix(&m, t.cell(r, "Quadrant").trim(), &loc);
                out.push(Finding {
                    sr: "SR-20",
                    file: t.file.clone(),
                    line: r.line,
                    level: Level::Red,
                    msg: format!("Unknowns: {m}"),
                    fix: Some(fix),
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ngay() {
        assert!(has_date("chủ dự án nói 11/12/2026"));
        assert!(has_date("owner said 2026-12-12"));
        assert!(!has_date("2026-1-12x"));
        assert!(!has_date("2026/12/12"));
        assert!(!has_date("20a6-12-12"));
        assert!(!has_date("2026-12-1a"));
        assert!(!has_date("11/12/26"));
        assert!(!has_date("1a/12/2026"));
        assert!(!has_date("11-12-2026"));
        assert!(!has_date("11/1x/2026"));
        assert!(!has_date("11/12/202x"));
    }

    #[test]
    fn tu_rieng() {
        assert!(has_word("MS-2; tra", "tra"));
        assert!(has_word("Tra", "tra"));
        assert!(!has_word("trang 3", "tra"));
        assert!(!has_word("ntra", "tra"));
        assert!(has_word("đo", "đo"));
    }

    #[test]
    fn tung_o() {
        assert_eq!(problem("①", "tra", ""), None);
        assert_eq!(problem("①", "lộ ra; đo", ""), None);
        assert_eq!(problem("①", "MS-3", ""), None);
        assert!(problem("①", "chủ dự án nói", "").is_some());
        assert_eq!(problem("③", "chủ dự án nói", "11/12/2026"), None);
        assert_eq!(problem("③", "Owner said", "2026-12-12"), None);
        assert!(problem("③", "owners said", "2026-12-12").is_some());
        assert_eq!(problem("①", "looked up isbn-1 section 2", ""), None);
        assert_eq!(problem("①", "Measured", ""), None);
        assert!(problem("①", "lookup", "").is_some());
        assert!(problem("③", "chủ dự án nói", "").is_some());
        assert!(problem("③", "tra", "11/12/2026").is_some());
        assert!(problem("④", "tra", "").unwrap().contains("choices"));
        assert!(problem("②", "tra", "").unwrap().contains("choices"));
        assert!(problem("", "tra", "").unwrap().contains("missing"));
        assert!(problem("⑤", "tra", "").unwrap().contains("invalid"));
    }

    const UNK: &str =
        "| Codes | Unknown (TBD/TBR) | Answered by |\n|---|---|---|\n| K-3 | x | y |\n";

    #[test]
    fn bang_k() {
        let k = "| ID | Domain knowledge | Quadrant | Evidence | Verified by, date | Used by R | Re-verification |\n|---|---|---|---|---|---|---|\n\
| K-1 | a | ① | tra | x | R-1 | y |\n| K-2 | a | ③ | chủ dự án | | R-1 | y |\n| K-3 | a | ④ | | | R-1 | y |\n";
        let d = Dossier::from_texts(&[("k.md", k), ("u.md", UNK)]);
        let f = sr19(&d);
        assert_eq!(f.len(), 2);
        assert_eq!((f[0].level, f[0].line), (Level::Red, 4));
        assert!(f[0].msg.starts_with("K-2"));
        assert_eq!(f[1].level, Level::Exempt);
        assert_eq!(f[1].sr, "SR-19");
    }

    #[test]
    fn thieu_cot() {
        let k = "| ID | Verified by, date | Re-verification |\n|---|---|---|\n| K-1 | x | y |\n";
        let f = sr19(&Dossier::from_texts(&[("k.md", k)]));
        assert_eq!(f.len(), 1);
        assert!(f[0].msg.contains("lacks the Quadrant column"));
        assert_eq!(f[0].file, std::path::PathBuf::from("k.md"));
    }

    #[test]
    fn ban_do_khoang_trong() {
        assert_eq!(gap_problem("④", "chạm R-1", "chủ dự án"), None);
        assert_eq!(gap_problem("③", "touches R-1", "Owner"), None);
        assert_eq!(gap_problem("①", "x", "Agent, look up"), None);
        assert_eq!(gap_problem("③", "x", "Chủ dự án"), None);
        assert_eq!(gap_problem("①", "x", "agent, tra"), None);
        assert_eq!(gap_problem("②", "x", "agent đề xuất"), None);
        assert!(gap_problem("④", "x", "agent").unwrap().contains("owner"));
        assert!(gap_problem("①", "x", "chủ dự án")
            .unwrap()
            .contains("agent"));
        assert!(gap_problem("④", " ", "chủ dự án")
            .unwrap()
            .contains("reason"));
        assert!(gap_problem("", "x", "agent")
            .unwrap()
            .contains("missing quadrant"));
        assert!(gap_problem("⑤", "x", "agent").unwrap().contains("invalid"));
    }

    #[test]
    fn bang_unknowns() {
        let u = "| Codes | Unknown (TBD/TBR) | Quadrant | Why this quadrant | Answered by |\n|---|---|---|---|---|\n\
| R-1 | a | ④ | chạm R-1 | chủ dự án |\n| K-1 | b | ① | | agent |\n";
        let f = sr20(&Dossier::from_texts(&[("u.md", u)]));
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].sr, f[0].level, f[0].line), ("SR-20", Level::Red, 4));
        assert_eq!(f[0].file, std::path::PathBuf::from("u.md"));
        let old = "| Codes | Unknown (TBD/TBR) | Answered by |\n|---|---|---|\n| R-1 | a | b |\n";
        let f = sr20(&Dossier::from_texts(&[("u.md", old)]));
        assert!(f[0].msg.contains("lacks the Quadrant column"));
    }

    #[test]
    fn sr43_fix_sr20() {
        let d = Dossier::from_texts(&[
            (
                "u.md",
                "| Unknown (TBD/TBR) | Quadrant | Why this quadrant | Answered by |\n|---|---|---|---|\n| a |  | y | agent |\n| b | ⑤ | y | agent |\n| c | ① |  | agent |\n| d | ④ | y | agent |\n| e | ① | y | chủ dự án |\n",
            ),
            ("v.md", "| Unknown (TBD/TBR) | Answered by |\n|---|---|\n| f | agent |\n"),
        ]);
        let got: Vec<String> = sr20(&d).into_iter().filter_map(|f| f.fix).collect();
        assert_eq!(
            got,
            [
                "write ①, ②, ③ or ④ in the Quadrant cell of the Unknowns row at u.md:3",
                "replace `⑤` with ①, ②, ③ or ④ in the Quadrant cell of the Unknowns row at u.md:4",
                "fill the Why this quadrant cell of the Unknowns row at u.md:5",
                "write \"owner\" or \"chủ dự án\" in the Answered by cell of the Unknowns row at u.md:6, or move the row to ① or ② if the agent can answer it",
                "write \"agent\" in the Answered by cell of the Unknowns row at u.md:7, or move the row to ③ or ④ if only the owner can answer it",
                "add the Quadrant and Why this quadrant columns to the header of the Unknowns table above v.md:3",
            ]
        );
    }
}
