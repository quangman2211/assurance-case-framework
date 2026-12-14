//! `acf status`: tình hình mà máy giữ, đọc từ hồ sơ và bảng SR → check, để không câu tài
//! liệu nào phải chép lại tình hình.

use crate::assurance_case::proof1::Dossier;
use crate::table::{Row, Table};
use std::collections::BTreeMap;
use std::path::Path;

/// Chỗ của một dòng, tương đối với gốc repo, dấu `/`. Đường dẫn bảng tương đối với thư mục
/// hồ sơ `dir`.
pub(crate) fn place(dir: &str, t: &Table, r: &Row) -> String {
    let p = match dir.trim_matches('/') {
        "" | "." => t.file.clone(),
        d => Path::new(d).join(&t.file),
    };
    format!("{}:{}", p.to_string_lossy().replace('\\', "/"), r.line)
}

/// Mỗi mục một dòng: lát `open`, lát `planned` theo Order, SR chưa có check, dòng Unknowns
/// ô ④, dòng PC còn `open`.
pub fn status(
    dir: &str,
    d: &Dossier,
    map_path: &str,
    map: &BTreeMap<String, (usize, Vec<String>)>,
) -> Vec<String> {
    let mut open = Vec::new();
    let mut planned = Vec::new();
    let mut owner = Vec::new();
    let mut pc = Vec::new();
    for t in &d.tables {
        let slices = t.has_header(&["ID", "Slice", "Requirements", "Order", "Status"]);
        let unknowns = t.has_header(&["Codes", "Quadrant"]);
        let changes = t.has_header(&["ID", "Replacee", "Replacer", "Status"]);
        for r in &t.rows {
            let id = t.cell(r, "ID");
            let at = place(dir, t, r);
            if slices {
                let reqs = t.cell(r, "Requirements");
                match t.cell(r, "Status").trim() {
                    "open" => open.push(format!("open slice {at} {id} ({reqs})")),
                    "planned" => {
                        let n: u32 = t.cell(r, "Order").trim().parse().unwrap_or(u32::MAX);
                        planned.push((n, format!("planned slice {at} {id} ({reqs})")));
                    }
                    _ => {}
                }
            } else if unknowns && t.cell(r, "Quadrant").contains('④') {
                owner.push(format!("waits for the owner {at} {}", t.cell(r, "Codes")));
            } else if changes && t.cell(r, "Status").trim() == "open" {
                pc.push(format!("open parallel change {at} {id}"));
            }
        }
    }
    planned.sort();
    let no_check = map
        .iter()
        .filter(|(_, (_, c))| c.is_empty())
        .map(|(sr, (l, _))| format!("no check {map_path}:{l} {sr}"));
    let mut out = open;
    out.extend(planned.into_iter().map(|(_, l)| l));
    out.extend(no_check);
    out.extend(owner);
    out.extend(pc);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: &str = "| ID | Slice | Requirements | Competency questions | Order | Status | Trace |\n|---|---|---|---|---|---|---|\n| SL-1 | a | R-1 | | 1 | closed | C-1 |\n| SL-3 | c | R-3 | | 3 | planned | C-1 |\n| SL-2 | b | R-2 | | 2 | open | C-1 |\n| SL-4 | d | R-4 | | 2b | planned | C-1 |\n| SL-5 | e | R-1 | | 1 | planned | C-1 |\n";
    const DK: &str = "| Codes | Unknown (TBD/TBR) | Quadrant | Why this quadrant | Answered by |\n|---|---|---|---|---|\n| C-9 | x | ④ | y | owner |\n| SR-1 | z | ② | w | agent |\n";
    const PC: &str = "| ID | Replacee | Replacer | Rationale | Closes with | Status |\n|---|---|---|---|---|---|\n| PC-1 | a | b | c | SL-2 | open |\n| PC-2 | a | b | c | SL-1 | closed |\n";

    #[test]
    fn sr55_tinh_hinh() {
        let d = Dossier::from_texts(&[("spec.md", SPEC), ("dk.md", DK), ("design.md", PC)]);
        let map = crate::trace::parse_map("[SR-1]\nchecks = [\"a.rs#f\"]\n\n[SR-2]\nchecks = []\n");
        let out = status("assurance-case", &d, "m.toml", &map);
        assert_eq!(
            out,
            vec![
                "open slice assurance-case/spec.md:5 SL-2 (R-2)",
                "planned slice assurance-case/spec.md:7 SL-5 (R-1)",
                "planned slice assurance-case/spec.md:4 SL-3 (R-3)",
                "planned slice assurance-case/spec.md:6 SL-4 (R-4)",
                "no check m.toml:4 SR-2",
                "waits for the owner assurance-case/dk.md:3 C-9",
                "open parallel change assurance-case/design.md:3 PC-1",
            ]
        );
    }

    #[test]
    fn ho_so_trong() {
        let d = Dossier::from_texts(&[]);
        assert!(status(".", &d, "m.toml", &BTreeMap::new()).is_empty());
    }
}
