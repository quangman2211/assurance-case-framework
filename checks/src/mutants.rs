//! SR-11 (C-18, C-20): mutation testing trên code thực hiện SR. Code thực hiện SR là các
//! tệp `.rs` có trong bảng ánh xạ `checks/sr-map.toml` (SR-18). Mỗi mutant sống phải bị giết
//! bằng test mới, hoặc có trong `checks/mutants.toml` kèm lý do. Lời xác nhận của phiên khác
//! chỉ báo (C-36).

use crate::proof1::{Finding, Level};
use crate::trace::parse_map;
use std::collections::BTreeSet;

/// Các tệp thực hiện SR (`acf mutants files`, C-137): đích của bảng ánh xạ, bỏ phần `#hàm`,
/// mỗi tệp một lần, đường dẫn tính từ gốc repo, không kèm cú pháp của công cụ nào.
pub fn files(sr_map: &str) -> Vec<String> {
    let set: BTreeSet<String> = parse_map(sr_map)
        .into_values()
        .flat_map(|(_, t)| t)
        .map(|t| t.split('#').next().unwrap_or("").to_string())
        .filter(|p| !p.is_empty())
        .collect();
    set.into_iter().collect()
}

/// Đối số `-f` cho cargo-mutants, đường dẫn tính từ `checks/` (gốc của crate).
pub fn file_args(sr_map: &str) -> Vec<String> {
    files(sr_map)
        .into_iter()
        .filter(|p| p.starts_with("checks/") && p.ends_with(".rs"))
        .flat_map(|p| ["-f".to_string(), p["checks/".len()..].to_string()])
        .collect()
}

/// Mutant tương đương đã giải thích: mục `[[equivalent]]` có `mutant = "…"` và `reason = "…"`.
/// Trả về (mutant, có lý do không).
pub fn equivalents(text: &str) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    let value = |l: &str, key: &str| -> Option<String> {
        let rest = l
            .trim()
            .strip_prefix(key)?
            .trim_start()
            .strip_prefix('=')?
            .trim();
        Some(
            rest.strip_prefix('"')?
                .strip_suffix('"')?
                .replace("\\\"", "\""),
        )
    };
    for l in text.lines() {
        if l.trim() == "[[equivalent]]" {
            out.push((String::new(), false));
        } else if let Some(last) = out.last_mut() {
            if let Some(v) = value(l, "mutant") {
                last.0 = v;
            } else if let Some(v) = value(l, "reason") {
                last.1 = !v.trim().is_empty();
            }
        }
    }
    out
}

/// Các mutant sống chưa giải thích (dòng của `missed.txt` không có trong `mutants.toml`
/// kèm lý do).
pub fn unexplained(missed: &str, mutants_toml: &str) -> Vec<String> {
    let ok: BTreeSet<String> = equivalents(mutants_toml)
        .into_iter()
        .filter(|(_, r)| *r)
        .map(|(m, _)| m)
        .collect();
    missed
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !ok.contains(*l))
        .map(String::from)
        .collect()
}

/// SR-11 trong `acf check --mutants <tệp>` (C-138): mỗi mutant sống chưa giải thích là một
/// điều đỏ, chỉ về dòng của nó trong danh sách.
pub fn sr11(path: &str, missed: &str, explained: &str) -> Vec<Finding> {
    let bad = unexplained(missed, explained);
    missed
        .lines()
        .enumerate()
        .filter(|(_, l)| bad.iter().any(|b| b == l.trim()))
        .map(|(i, l)| Finding {
            sr: "SR-11",
            file: path.into(),
            line: i + 1,
            level: Level::Red,
            msg: format!("surviving mutant not explained: {}", l.trim()),
            fix: Some(
                "add a test that kills it, or explain it in the `mutants_explained` file".into(),
            ),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sr11_chi_ve_dong() {
        let ex = "[[equivalent]]\nmutant = \"b\"\nreason = \"r\"\n";
        let f = sr11("m.txt", "a\nb\n\nc\n", ex);
        let got: Vec<_> = f
            .iter()
            .map(|x| (x.line, x.msg.as_str(), x.level))
            .collect();
        assert_eq!(
            got,
            vec![
                (1, "surviving mutant not explained: a", Level::Red),
                (4, "surviving mutant not explained: c", Level::Red)
            ]
        );
        assert_eq!(f[0].file, std::path::PathBuf::from("m.txt"));
        assert!(sr11("m.txt", "", ex).is_empty());
    }

    #[test]
    fn doi_so_tep() {
        let m2 = "[SR-2]\nchecks = [\"docs/x.rs\", \"checks/a.toml\"]\n";
        assert!(file_args(m2).is_empty());
        let m = "[SR-1]\nchecks = [\"checks/src/a.rs#f\", \".github/x.yml\", \"checks/src/a.rs#g\", \"checks/src/b.rs\"]\n";
        assert_eq!(file_args(m), vec!["-f", "src/a.rs", "-f", "src/b.rs"]);
    }

    #[test]
    fn mutant_song() {
        let toml = "[[equivalent]]\nmutant = \"src/a.rs:1: replace f -> bool with true\"\nreason = \"tương đương\"\n\n\
                    [[equivalent]]\nmutant = \"src/a.rs:2: x\"\nreason = \"\"\n";
        let missed = "src/a.rs:1: replace f -> bool with true\nsrc/a.rs:2: x\nsrc/b.rs:3: y\n";
        assert_eq!(
            unexplained(missed, toml),
            vec!["src/a.rs:2: x", "src/b.rs:3: y"]
        );
        assert!(unexplained("", toml).is_empty());
    }
}
