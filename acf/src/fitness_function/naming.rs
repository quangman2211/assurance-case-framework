//! SR-14, phần tên (C-17, C-33): tên công khai trong code phải lấy từ ubiquitous language,
//! tức cột prefLabel của Glossary trong `problem-space/requirements.md`.
//!
//! Tên công khai là mục `pub` (không phải `pub(crate)`) trong crate thư viện: crate có
//! `src/lib.rs`. Crate chỉ có tệp chạy không có tên công khai trong code (KL-20). Một tên
//! khớp khi, bỏ một động từ đứng đầu trong `VERBS`, các từ còn lại đúng bằng một prefLabel
//! (D-13). Phần comment đi qua adapter agent và chỉ báo (C-30), không nằm ở đây.

use crate::assurance_case::proof1::{Finding, Level};
use crate::table::Table;
use std::collections::BTreeSet;
use std::path::PathBuf;

/// Động từ được đứng đầu tên hàm (D-13).
const VERBS: &[&str] = &[
    "new", "get", "set", "is", "has", "check", "load", "parse", "run", "make", "find", "list",
    "add", "remove", "update", "from", "to", "into", "as", "with",
];

const ITEMS: &[&str] = &[
    "fn", "struct", "enum", "trait", "type", "mod", "const", "static",
];

/// Các từ của một tên: tách `_` và chỗ đổi chữ thường sang hoa, viết thường.
pub fn words(name: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in name.split('_').filter(|p| !p.is_empty()) {
        let mut cur = String::new();
        let mut prev_lower = false;
        for c in part.chars() {
            if c.is_uppercase() && prev_lower && !cur.is_empty() {
                out.push(cur.to_lowercase());
                cur.clear();
            }
            prev_lower = c.is_lowercase() || c.is_ascii_digit();
            cur.push(c);
        }
        if !cur.is_empty() {
            out.push(cur.to_lowercase());
        }
    }
    out
}

/// Các prefLabel của Glossary, mỗi cái là dãy từ. "Goal (GSN)" thành ["goal"];
/// "public / private, fact / choice" thành bốn nhãn.
pub fn vocabulary(tables: &[Table]) -> BTreeSet<Vec<String>> {
    tables
        .iter()
        .filter(|t| t.col("prefLabel") == Some(0))
        .flat_map(|t| t.rows.iter().map(|r| r.cells[0].clone()))
        .flat_map(|label| {
            let base = label.split('(').next().unwrap_or("").to_string();
            base.split([',', '/'])
                .map(|x| {
                    x.split_whitespace()
                        .map(str::to_lowercase)
                        .collect::<Vec<_>>()
                })
                .filter(|w| !w.is_empty())
                .collect::<Vec<_>>()
        })
        .collect()
}

pub fn allowed(name: &str, vocab: &BTreeSet<Vec<String>>) -> bool {
    let w = words(name);
    if vocab.contains(&w) {
        return true;
    }
    match w.split_first() {
        Some((first, rest)) if VERBS.contains(&first.as_str()) => {
            rest.is_empty() || vocab.contains(rest)
        }
        _ => false,
    }
}

/// Tên công khai trong một tệp Rust: (dòng, tên).
pub fn public_names(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let Some(rest) = line.trim_start().strip_prefix("pub ") else {
            continue;
        };
        let mut toks = rest.split(|c: char| {
            c.is_whitespace() || c == '(' || c == '<' || c == ':' || c == ';' || c == '{'
        });
        let mut kind = toks.next().unwrap_or("");
        while matches!(kind, "async" | "unsafe" | "const" | "extern") {
            match toks.next() {
                Some(next)
                    if ITEMS.contains(&next) || matches!(next, "async" | "unsafe" | "extern") =>
                {
                    kind = next
                }
                Some(next) if kind == "const" => {
                    out.push((i + 1, next.to_string()));
                    kind = "";
                    break;
                }
                _ => break,
            }
        }
        if ITEMS.contains(&kind) && kind != "const" {
            if let Some(name) = toks.find(|t| !t.is_empty()) {
                out.push((i + 1, name.to_string()));
            }
        }
    }
    out
}

/// `files`: (đường dẫn, nội dung) của mọi tệp git theo dõi.
pub fn sr14(files: &[(String, Option<String>)], tables: &[Table]) -> Vec<Finding> {
    let vocab = vocabulary(tables);
    let libs: Vec<String> = files
        .iter()
        .filter_map(|(p, _)| p.strip_suffix("src/lib.rs").map(|c| format!("{c}src/")))
        .collect();
    let mut out = Vec::new();
    for (p, text) in files {
        if !p.ends_with(".rs") || !libs.iter().any(|l| p.starts_with(l.as_str())) {
            continue;
        }
        for (line, name) in public_names(text.as_deref().unwrap_or("")) {
            if !allowed(&name, &vocab) {
                out.push(Finding {
                    sr: "SR-14",
                    file: PathBuf::from(p),
                    line,
                    level: Level::Red,
                    msg: format!(
                        "public name `{name}` is not in the Glossary (ubiquitous language)"
                    ),
                    fix: None,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table;
    use std::path::Path;

    const GLOSSARY: &str = "| prefLabel | altLabel |\n|---|---|\n| assurance case | x |\n| Goal (GSN) | y |\n| owner | z |\n| public / private, fact / choice | w |\n\n| ID | X |\n|---|---|\n| R-1 | a |\n";

    fn vocab() -> BTreeSet<Vec<String>> {
        vocabulary(&table::parse(Path::new("r.md"), GLOSSARY))
    }

    #[test]
    fn tu_cua_ten() {
        assert_eq!(words("AssuranceCase"), vec!["assurance", "case"]);
        assert_eq!(
            words("load_assurance_case"),
            vec!["load", "assurance", "case"]
        );
        assert_eq!(words("HTTPServer2"), vec!["httpserver2"]);
        assert_eq!(words("__x__y"), vec!["x", "y"]);
    }

    #[test]
    fn tu_vung() {
        let v = vocab();
        assert!(v.contains(&vec!["goal".to_string()]));
        assert!(v.contains(&vec!["fact".to_string()]));
        assert_eq!(v.len(), 7);
    }

    #[test]
    fn ten_duoc_phep() {
        let v = vocab();
        assert!(allowed("AssuranceCase", &v));
        assert!(allowed("load_assurance_case", &v));
        assert!(allowed("new", &v));
        assert!(!allowed("Dossier", &v));
        assert!(!allowed("assurance", &v));
        assert!(!allowed("owner_check", &v));
        assert!(!allowed("frobnicate_owner", &v));
    }

    #[test]
    fn ten_cong_khai() {
        let src = "pub fn load_owner() {}\npub(crate) fn x() {}\n    pub struct Goal<T> {}\npub async fn run() {}\npub const fn owner() {}\npub const MAX: u8 = 1;\nfn y() {}\npub use a::b;\npub mod choice;\n";
        let n: Vec<String> = public_names(src).into_iter().map(|(_, n)| n).collect();
        assert_eq!(
            n,
            vec!["load_owner", "Goal", "run", "owner", "MAX", "choice"]
        );
        let lines: Vec<usize> = public_names(src).into_iter().map(|(l, _)| l).collect();
        assert_eq!(lines, vec![1, 3, 4, 5, 6, 9]);
        assert!(public_names("pub unsafe impl Send for X {}\npub extern \"C\" {}\n").is_empty());
    }

    #[test]
    fn chi_xet_crate_thu_vien() {
        let tables = table::parse(Path::new("r.md"), GLOSSARY);
        let f = |p: &str, t: &str| (p.to_string(), Some(t.to_string()));
        let files = vec![
            f("lib/src/lib.rs", "pub mod owner;\npub fn Dossier() {}\n"),
            f("lib/src/owner.rs", "pub struct Goal;\npub struct Bad;\n"),
            f("bin/src/main.rs", "pub fn bad() {}\n"),
        ];
        let out = sr14(&files, &tables);
        let got: Vec<(String, usize)> = out
            .iter()
            .map(|x| (x.file.display().to_string(), x.line))
            .collect();
        assert_eq!(
            got,
            vec![
                ("lib/src/lib.rs".to_string(), 2),
                ("lib/src/owner.rs".to_string(), 2)
            ]
        );
    }
}
