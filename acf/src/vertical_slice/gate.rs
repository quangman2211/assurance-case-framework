//! `acf gate`: cổng kế tiếp của lát `open` (C-68) và điều nó còn thiếu. Lệnh chỉ đọc và
//! không chọn phương án: cổng là chỗ chủ dự án quyết.

use crate::assurance_case::proof1::{codes, Dossier};
use crate::vertical_slice::slices::confirmed;
use crate::vertical_slice::status::place;
use std::collections::BTreeMap;

/// Câu hỏi cổng 3 khi lát đã sẵn: ba phương án cố định, khung để agent điền.
fn gate3_question(id: &str) -> Vec<String> {
    vec![
        format!("Question for the owner: close {id}?"),
        "  A: close and release".into(),
        "  B: close, do not release".into(),
        "  C: keep open".into(),
        "Tradeoffs: (agent fills in, with sources)".into(),
        "Recommendation: (agent fills in; the owner chooses)".into(),
        "Run `acf check` too: gate 3 also needs Proof 1 green, and CI Proof 2 green.".into(),
    ]
}

/// Các SR truy về `req`: (mã SR, chỗ của dòng SR).
pub(crate) fn srs_of(dir: &str, d: &Dossier, req: &str) -> Vec<(String, String)> {
    d.tables
        .iter()
        .filter(|t| t.has_header(&["ID", "Trace"]))
        .flat_map(|t| t.rows.iter().map(move |r| (t, r)))
        .filter(|(t, r)| {
            t.cell(r, "ID").starts_with("SR-") && codes(t.cell(r, "Trace")).iter().any(|c| c == req)
        })
        .map(|(t, r)| (t.cell(r, "ID").to_string(), place(dir, t, r)))
        .collect()
}

/// (chữ in ra, mã thoát): 0 khi cổng 3 sẵn, 1 khi còn thiếu hay không có lát `open`.
pub fn gate(
    dir: &str,
    d: &Dossier,
    map_path: &str,
    map: &BTreeMap<String, (usize, Vec<String>)>,
) -> (Vec<String>, u8) {
    let slice = d
        .tables
        .iter()
        .filter(|t| t.has_header(&["ID", "Slice", "Requirements", "Status", "Trace"]))
        .flat_map(|t| t.rows.iter().map(move |r| (t, r)))
        .find(|(t, r)| t.cell(r, "Status").trim() == "open");
    let Some((t, r)) = slice else {
        return (vec!["no open slice".into()], 1);
    };
    let id = t.cell(r, "ID");
    let at = place(dir, t, r);
    let reqs: Vec<String> = codes(t.cell(r, "Requirements"))
        .into_iter()
        .filter(|c| c.starts_with("R-"))
        .collect();
    let ok = confirmed(d);
    let gate1: Vec<String> = reqs
        .iter()
        .filter(|c| !ok.contains(*c))
        .map(|c| format!("missing {at} {c} has no \"Confirmed by, date\""))
        .collect();
    if !gate1.is_empty() {
        let mut out = vec![format!("gate 1 of {id}: not passed")];
        out.extend(gate1);
        return (out, 1);
    }
    if !codes(t.cell(r, "Trace"))
        .iter()
        .any(|c| c.starts_with("C-"))
    {
        let m = format!("missing {at} {id}: Trace has no C row");
        return (vec![format!("gate 2 of {id}: not passed"), m], 1);
    }
    let mut missing = Vec::new();
    for req in &reqs {
        let srs = srs_of(dir, d, req);
        if srs.is_empty() {
            missing.push(format!("missing {at} {req}: no SR traces to it"));
        }
        for (sr, sr_at) in srs {
            match map.get(&sr) {
                Some((_, c)) if !c.is_empty() => {}
                Some((l, _)) => missing.push(format!("missing {map_path}:{l} {sr}: no check")),
                None => missing.push(format!("missing {sr_at} {sr}: not in {map_path}")),
            }
        }
    }
    if !missing.is_empty() {
        let mut out = vec![format!("gate 3 of {id}: not ready")];
        out.extend(missing);
        return (out, 1);
    }
    let mut out = vec![format!("gate 3 of {id} ({}): ready", reqs.join(", "))];
    out.extend(gate3_question(id));
    (out, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const REQ: &str = "| ID | Requirement | Confirmed by, date |\n|---|---|---|\n| R-1 | a | owner, 12/12/2026 |\n| R-2 | b | |\n";
    const HEAD: &str = "| ID | Slice | Requirements | Competency questions | Order | Status | Trace |\n|---|---|---|---|---|---|---|\n";
    const SR: &str = "| ID | System requirement | Phenomena | Trace | Check |\n|---|---|---|---|---|\n| SR-1 | a | | R-1; C-1 | |\n| SR-2 | b | | R-1 | |\n| SR-3 | c | | R-2 | |\n";

    fn run(slice: &str, map: &str) -> (Vec<String>, u8) {
        let spec = format!("{HEAD}{slice}\n\n{SR}");
        let d = Dossier::from_texts(&[("req.md", REQ), ("spec.md", &spec)]);
        gate("ac", &d, "m.toml", &crate::trace::parse_map(map))
    }

    const FULL: &str = "[SR-1]\nchecks = [\"a.rs#f\"]\n\n[SR-2]\nchecks = [\"a.rs#g\"]\n";

    #[test]
    fn sr56_cong3_san() {
        let (out, code) = run("| SL-1 | a | R-1 | | 1 | open | C-1 |", FULL);
        assert_eq!(code, 0);
        assert_eq!(out[0], "gate 3 of SL-1 (R-1): ready");
        assert_eq!(out[1], "Question for the owner: close SL-1?");
        assert_eq!(out.len(), 8);
    }

    #[test]
    fn sr56_cong3_thieu_check() {
        let (out, code) = run(
            "| SL-1 | a | R-1 | | 1 | open | C-1 |",
            "[SR-1]\nchecks = [\"a.rs#f\"]\n\n[SR-2]\nchecks = []\n",
        );
        assert_eq!(code, 1);
        assert_eq!(
            out,
            vec![
                "gate 3 of SL-1: not ready",
                "missing m.toml:4 SR-2: no check"
            ]
        );
        let (out, _) = run(
            "| SL-1 | a | R-1 | | 1 | open | C-1 |",
            "[SR-1]\nchecks = [\"x\"]\n",
        );
        assert_eq!(out[1], "missing ac/spec.md:8 SR-2: not in m.toml");
    }

    #[test]
    fn sr56_r_khong_co_sr() {
        let req = REQ.replace("| R-2 | b | |", "| R-2 | b | owner, 1/1/2027 |");
        let spec = format!("{HEAD}| SL-1 | a | R-2 | | 1 | open | C-1 |\n");
        let d = Dossier::from_texts(&[("req.md", &req), ("spec.md", &spec)]);
        let (out, code) = gate("ac", &d, "m.toml", &BTreeMap::new());
        assert_eq!(code, 1);
        assert_eq!(out[1], "missing ac/spec.md:3 R-2: no SR traces to it");
    }

    #[test]
    fn sr56_cong1_cong2() {
        let (out, code) = run("| SL-1 | a | R-1, R-2 | | 1 | open | C-1 |", FULL);
        assert_eq!(code, 1);
        assert_eq!(
            out,
            vec![
                "gate 1 of SL-1: not passed",
                "missing ac/spec.md:3 R-2 has no \"Confirmed by, date\""
            ]
        );
        let (out, code) = run("| SL-1 | a | R-1 | | 1 | open | R-1 |", FULL);
        assert_eq!(code, 1);
        assert_eq!(out[0], "gate 2 of SL-1: not passed");
        assert_eq!(out[1], "missing ac/spec.md:3 SL-1: Trace has no C row");
    }

    #[test]
    fn sr56_khong_co_lat_mo() {
        let (out, code) = run("| SL-1 | a | R-1 | | 1 | closed | C-1 |", FULL);
        assert_eq!((out, code), (vec!["no open slice".to_string()], 1));
    }
}
