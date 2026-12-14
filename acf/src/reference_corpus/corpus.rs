//! Project corpus (SR-22, C-65, C-66): look up the owner's dossier the way the
//! reference corpus is looked up, but straight from the repo's own files, so it
//! also runs in CI. A source is one table row whose first cell is a code; its
//! address is `file#code` (for example `choices.md#C-59`).

use crate::assurance_case::proof1::{Dossier, Finding, Level};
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
            .flat_map(|c| crate::assurance_case::proof1::codes(c))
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

/// Citations of the owner's words in one text: `"quote" (file.md#CODE)`, straight
/// or curly quotes, one line each, outside inline code. Returns (line, quote, address).
pub fn citations(text: &str) -> Vec<(usize, String, String)> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let mut from = 0;
        // The nearest closing quote, straight or curly, followed by ` (`.
        while let Some(k) = ["\" (", "\u{201d} ("]
            .iter()
            .filter_map(|m| line[from..].find(m))
            .min()
            .map(|k| k + from)
        {
            let curly = line[k..].starts_with('\u{201d}');
            let open = if curly { '\u{201c}' } else { '"' };
            let close_len = if curly { '\u{201d}'.len_utf8() } else { 1 };
            let addr_start = k + close_len + 2;
            from = addr_start;
            let Some(end) = line[addr_start..].find(')') else {
                break;
            };
            let addr = &line[addr_start..addr_start + end];
            let Some(q) = line[..k].rfind(open) else {
                continue;
            };
            // Inside inline code it is an example of the syntax, not a citation.
            let in_code = line[..k].matches('`').count() % 2 == 1;
            if !in_code && addr.contains(".md#") && !addr.contains(' ') {
                let quote = &line[q + open.len_utf8()..k];
                out.push((i + 1, quote.to_string(), addr.to_string()));
            }
        }
    }
    out
}

/// SR-23: every citation of the owner's words in a tracked `.md` file lies whole
/// in a cell of the row it names. Runs in the proof1 job (D-16).
pub fn sr23(d: &Dossier, files: &[(String, Option<String>)]) -> Vec<Finding> {
    let mut out = Vec::new();
    for (path, text) in files {
        let Some(text) = text.as_deref().filter(|_| path.ends_with(".md")) else {
            continue;
        };
        for (line, quote, addr) in citations(text) {
            let why = match verify(d, &addr, &quote) {
                Verdict::Match => continue,
                Verdict::NoMatch => format!("\"{quote}\" is not in {addr}"),
                Verdict::NoAddress => format!("{addr} does not exist"),
            };
            out.push(Finding {
                sr: "SR-23",
                file: path.into(),
                line,
                level: Level::Red,
                msg: why,
                fix: None,
            });
        }
    }
    out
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

    #[test]
    fn citations_found() {
        let t = "a \"Giữ tên\" (choices.md#C-1) và \u{201c}thêm cột\u{201d} (choices.md#C-2).\nx \"y\" (tệp#mã)\n\"z\" (a.md#C-1 b)\n\"w\" (a.md#C-1";
        assert_eq!(
            citations(t),
            [
                (1, "Giữ tên".to_string(), "choices.md#C-1".to_string()),
                (1, "thêm cột".to_string(), "choices.md#C-2".to_string()),
            ]
        );
        assert!(citations("no (choices.md#C-1) quote\n").is_empty());
        assert!(citations("viết `\"câu\" (tệp.md#mã)` như vậy").is_empty());
        assert_eq!(citations("`a` \"b\" (x.md#C-1)").len(), 1);
        assert_eq!(
            citations("\u{201c}a\u{201d} (x.md#C-1), \"b\" (y.md#C-2)"),
            [
                (1, "a".to_string(), "x.md#C-1".to_string()),
                (1, "b".to_string(), "y.md#C-2".to_string()),
            ]
        );
    }

    #[test]
    fn sr23_reds() {
        let d = d();
        let files = vec![
            ("a.md".to_string(), Some("\"Giữ tên\" (choices.md#C-1)\n\"Đổi tên\" (choices.md#C-1)\n\"x\" (choices.md#C-9)\n".to_string())),
            ("b.rs".to_string(), Some("\"Đổi tên\" (choices.md#C-1)\n".to_string())),
            ("c.md".to_string(), None),
        ];
        let f = sr23(&d, &files);
        let got: Vec<(usize, &str)> = f.iter().map(|x| (x.line, x.msg.as_str())).collect();
        assert_eq!(
            got,
            [
                (2, "\"Đổi tên\" is not in choices.md#C-1"),
                (3, "choices.md#C-9 does not exist"),
            ]
        );
        assert!(f
            .iter()
            .all(|x| x.sr == "SR-23" && x.level == Level::Red && x.file.to_str() == Some("a.md")));
    }
}
