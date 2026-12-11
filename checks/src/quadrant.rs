//! SR-19 (C-52, C-54): mỗi K ghi rõ ô của mô hình 4 ô và có nguồn đúng với ô đó.
//! - ① public fact: Evidence có "tra", "đo" hoặc một mã MS;
//! - ③ private fact: Evidence hoặc Verified by có "chủ dự án" và một ngày dd/mm/yyyy;
//! - ② và ④ là lựa chọn, không ghi thành K.
//!
//! K có mã ở cột Codes của Unknowns thì chỉ báo (C-37).

use crate::proof1::{Dossier, Finding, Level};
use crate::table::Table;

/// Có một ngày dạng dd/mm/yyyy trong chuỗi không.
pub fn has_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.windows(10).any(|w| {
        w[2] == b'/'
            && w[5] == b'/'
            && [0, 1, 3, 4, 6, 7, 8, 9]
                .iter()
                .all(|&i| w[i].is_ascii_digit())
    })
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
            let ok =
                has_word(evidence, "tra") || has_word(evidence, "đo") || evidence.contains("MS-");
            (!ok).then(|| "ô ① cần Evidence có \"tra\", \"đo\" hoặc một MS".to_string())
        }
        "③" => {
            let both = format!("{evidence} {verified}");
            let ok = both.to_lowercase().contains("chủ dự án") && has_date(&both);
            (!ok).then(|| "ô ③ cần \"chủ dự án\" và một ngày dd/mm/yyyy".to_string())
        }
        "②" | "④" => {
            Some("ô ② và ④ là lựa chọn: ghi vào Design hoặc choices.md, không phải K".into())
        }
        "" => Some("thiếu ô (Quadrant)".into()),
        q => Some(format!("ô `{q}` không hợp lệ; chỉ ① hoặc ③")),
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
                Some("bảng K thiếu cột Quadrant".to_string())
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
        assert!(problem("③", "chủ dự án nói", "").is_some());
        assert!(problem("③", "tra", "11/12/2026").is_some());
        assert!(problem("④", "tra", "").unwrap().contains("lựa chọn"));
        assert!(problem("②", "tra", "").unwrap().contains("lựa chọn"));
        assert!(problem("", "tra", "").unwrap().contains("thiếu"));
        assert!(problem("⑤", "tra", "").unwrap().contains("không hợp lệ"));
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
        assert!(f[0].msg.contains("thiếu cột"));
        assert_eq!(f[0].file, std::path::PathBuf::from("k.md"));
    }
}
