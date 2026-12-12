//! Project corpus (SR-22, C-65, C-66): look up the owner's dossier the way the
//! reference corpus is looked up, but straight from the repo's own files, so it
//! also runs in CI. A source is one table row whose first cell is a code; its
//! address is `file#code` (for example `choices.md#C-59`).

use crate::proof1::Dossier;
use crate::table::{Row, Table};
use std::collections::BTreeMap;

/// The address of a row: `file#code`, with `/` as separator on every OS.
pub fn address(t: &Table, r: &Row) -> String {
    let file = t.file.to_string_lossy().replace('\\', "/");
    format!(
        "{file}#{}",
        r.cells.first().map(String::as_str).unwrap_or("")
    )
}

/// The row text as one line: `Header: value` pairs, empty cells left out.
pub fn text(t: &Table, r: &Row) -> String {
    t.header
        .iter()
        .zip(&r.cells)
        .filter(|(_, v)| !v.is_empty())
        .map(|(h, v)| format!("{h}: {v}"))
        .collect::<Vec<_>>()
        .join(" | ")
}

/// Every row whose first cell is exactly `code`: its definition, and for an R
/// also its Argument row.
pub fn rows<'a>(d: &'a Dossier, code: &str) -> Vec<(&'a Table, &'a Row)> {
    d.tables
        .iter()
        .flat_map(|t| t.rows.iter().map(move |r| (t, r)))
        .filter(|(_, r)| r.cells.first().is_some_and(|c| c == code))
        .collect()
}

/// The checks behind a code: for an SR, its own entry in `sr-map.toml`; for any
/// other code (an R above all), the entries of the SRs its rows name. This is the
/// SR → function link.
pub fn checks(
    d: &Dossier,
    map: &BTreeMap<String, (usize, Vec<String>)>,
    code: &str,
) -> Vec<String> {
    let srs: Vec<String> = if code.starts_with("SR-") {
        vec![code.to_string()]
    } else {
        rows(d, code)
            .iter()
            .flat_map(|(_, r)| r.cells.iter().skip(1))
            .flat_map(|c| crate::proof1::codes(c))
            .filter(|c| c.starts_with("SR-"))
            .collect()
    };
    let mut out = Vec::new();
    for sr in srs {
        for target in map.get(&sr).map(|e| e.1.as_slice()).unwrap_or(&[]) {
            let line = format!("{sr} → {target}");
            if !out.contains(&line) {
                out.push(line);
            }
        }
    }
    out
}

/// `doc <code>`: each row with its address, then the checks behind it.
pub fn doc(d: &Dossier, map: &BTreeMap<String, (usize, Vec<String>)>, code: &str) -> Vec<String> {
    let mut out: Vec<String> = rows(d, code)
        .iter()
        .map(|(t, r)| format!("{}\n  {}", address(t, r), text(t, r)))
        .collect();
    let links = checks(d, map, code);
    if !links.is_empty() {
        out.push(format!("checked by:\n  {}", links.join("\n  ")));
    }
    out
}

/// `search "<words>"`: rows that contain every word, case ignored.
pub fn search(d: &Dossier, words: &str) -> Vec<String> {
    let terms: Vec<String> = words.split_whitespace().map(str::to_lowercase).collect();
    if terms.is_empty() {
        return Vec::new();
    }
    d.tables
        .iter()
        .flat_map(|t| t.rows.iter().map(move |r| (t, r)))
        .filter(|(t, r)| {
            let body = text(t, r).to_lowercase();
            terms.iter().all(|w| body.contains(w.as_str()))
        })
        .map(|(t, r)| address(t, r))
        .collect()
}

/// Result of `verify`, named like the reference corpus's `kiem_doan`.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Match,
    NoMatch,
    NoAddress,
}

/// `verify <file#code> "<quote>"`: the quote lies whole inside one cell of that row.
pub fn verify(d: &Dossier, addr: &str, quote: &str) -> Verdict {
    let found: Vec<_> = d
        .tables
        .iter()
        .flat_map(|t| t.rows.iter().map(move |r| (t, r)))
        .filter(|(t, r)| address(t, r) == addr)
        .collect();
    if found.is_empty() {
        return Verdict::NoAddress;
    }
    if !quote.is_empty()
        && found
            .iter()
            .any(|(_, r)| r.cells.iter().any(|c| c.contains(quote)))
    {
        Verdict::Match
    } else {
        Verdict::NoMatch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace::parse_map;

    const CH: &str = "| ID | Choice | Type |\n|---|---|---|\n| C-1 | Giữ tên | Goal |\n| C-2 | Đổi mẫu, thêm cột | |\n";
    const SPEC: &str = "| ID | Framework phải | Trace |\n|---|---|---|\n| SR-1 | Chặn merge | R-1 |\n| SR-2 | Báo đỏ | R-1 |\n\n| R | System requirements | Domain knowledge |\n|---|---|---|\n| R-1 | SR-1, SR-2 | K-1 |\n";
    const REQ: &str = "| ID | Requirement |\n|---|---|\n| R-1 | Không mất quyền quyết |\n";
    const MAP: &str = "[SR-1]\nchecks = [\"a.rs#f\"]\n[SR-2]\nchecks = [\"b.rs#g\", \"a.rs#f\"]\n";

    fn d() -> Dossier {
        Dossier::from_texts(&[
            ("choices.md", CH),
            ("solution-space/spec.md", SPEC),
            ("problem-space/req.md", REQ),
        ])
    }

    #[test]
    fn address_and_text() {
        let d = d();
        let (t, r) = rows(&d, "C-2")[0];
        assert_eq!(address(t, r), "choices.md#C-2");
        assert_eq!(text(t, r), "ID: C-2 | Choice: Đổi mẫu, thêm cột");
    }

    #[test]
    fn address_uses_forward_slash() {
        let d = Dossier::from_texts(&[("a\\b.md", CH)]);
        let (t, r) = rows(&d, "C-1")[0];
        assert_eq!(address(t, r), "a/b.md#C-1");
    }

    #[test]
    fn rows_of_r_are_definition_and_argument() {
        let d = d();
        let found: Vec<String> = rows(&d, "R-1").iter().map(|(t, r)| address(t, r)).collect();
        assert_eq!(
            found,
            ["solution-space/spec.md#R-1", "problem-space/req.md#R-1"]
        );
        assert!(rows(&d, "R-9").is_empty());
    }

    #[test]
    fn checks_for_sr_and_r() {
        let (d, map) = (d(), parse_map(MAP));
        assert_eq!(checks(&d, &map, "SR-1"), ["SR-1 → a.rs#f"]);
        assert_eq!(
            checks(&d, &map, "R-1"),
            ["SR-1 → a.rs#f", "SR-2 → b.rs#g", "SR-2 → a.rs#f"]
        );
        assert!(checks(&d, &map, "C-1").is_empty());
        assert!(checks(&d, &map, "SR-9").is_empty());
    }

    #[test]
    fn checks_do_not_repeat() {
        let d = Dossier::from_texts(&[(
            "s.md",
            "| R | S | T |\n|---|---|---|\n| R-1 | SR-1 | SR-1 |\n",
        )]);
        assert_eq!(checks(&d, &parse_map(MAP), "R-1"), ["SR-1 → a.rs#f"]);
    }

    #[test]
    fn doc_lists_rows_then_links() {
        let (d, map) = (d(), parse_map(MAP));
        let out = doc(&d, &map, "SR-1");
        assert_eq!(
            out,
            [
                "solution-space/spec.md#SR-1\n  ID: SR-1 | Framework phải: Chặn merge | Trace: R-1",
                "checked by:\n  SR-1 → a.rs#f",
            ]
        );
        assert_eq!(
            doc(&d, &map, "C-1"),
            ["choices.md#C-1\n  ID: C-1 | Choice: Giữ tên | Type: Goal"]
        );
        assert!(doc(&d, &map, "C-9").is_empty());
    }

    #[test]
    fn search_needs_every_word() {
        let d = d();
        assert_eq!(search(&d, "đổi CỘT"), ["choices.md#C-2"]);
        assert_eq!(search(&d, "merge"), ["solution-space/spec.md#SR-1"]);
        assert!(search(&d, "đổi tên").is_empty());
        assert!(search(&d, "  ").is_empty());
    }

    #[test]
    fn verify_verdicts() {
        let d = d();
        assert_eq!(verify(&d, "choices.md#C-2", "thêm cột"), Verdict::Match);
        assert_eq!(verify(&d, "choices.md#C-2", "thêm  cột"), Verdict::NoMatch);
        assert_eq!(verify(&d, "choices.md#C-2", ""), Verdict::NoMatch);
        // A quote across two cells is not whole inside one cell.
        assert_eq!(
            verify(&d, "choices.md#C-1", "Giữ tên | Goal"),
            Verdict::NoMatch
        );
        assert_eq!(verify(&d, "choices.md#C-9", "x"), Verdict::NoAddress);
        assert_eq!(verify(&d, "other.md#C-1", "Giữ"), Verdict::NoAddress);
    }
}
