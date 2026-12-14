//! `acf slice show <SL-n>`: một lát, R của nó, và SR truy về từng R kèm check. Lệnh chỉ đọc:
//! đổi Status là việc ở cổng.

use crate::assurance_case::proof1::{codes, Dossier};
use crate::vertical_slice::gate::srs_of;
use crate::vertical_slice::status::place;
use std::collections::BTreeMap;

/// (chữ in ra, mã thoát): 1 khi không có lát `id`.
pub fn show(
    dir: &str,
    d: &Dossier,
    map_path: &str,
    map: &BTreeMap<String, (usize, Vec<String>)>,
    id: &str,
) -> (Vec<String>, u8) {
    let found = d
        .tables
        .iter()
        .filter(|t| t.has_header(&["ID", "Slice", "Requirements", "Status", "Trace"]))
        .flat_map(|t| t.rows.iter().map(move |r| (t, r)))
        .find(|(t, r)| t.cell(r, "ID") == id);
    let Some((t, r)) = found else {
        return (vec![format!("{id}: no such slice")], 1);
    };
    let mut out = vec![
        format!("slice {} {id}: {}", place(dir, t, r), t.cell(r, "Slice")),
        format!(
            "status {}, order {}, trace {}",
            t.cell(r, "Status"),
            t.cell(r, "Order"),
            t.cell(r, "Trace")
        ),
    ];
    for req in codes(t.cell(r, "Requirements"))
        .into_iter()
        .filter(|c| c.starts_with("R-"))
    {
        let srs = srs_of(dir, d, &req);
        if srs.is_empty() {
            out.push(format!("{req}: no SR traces to it"));
        }
        for (sr, at) in srs {
            out.push(match map.get(&sr) {
                Some((l, c)) if !c.is_empty() => {
                    format!("{req} {sr} {at}: {} checks ({map_path}:{l})", c.len())
                }
                Some((l, _)) => format!("{req} {sr} {at}: no check ({map_path}:{l})"),
                None => format!("{req} {sr} {at}: not in {map_path}"),
            });
        }
    }
    (out, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: &str = "| ID | Slice | Requirements | Competency questions | Order | Status | Trace |\n|---|---|---|---|---|---|---|\n| SL-1 | first | R-1, R-2, CQ-1 | | 1 | open | C-7 |\n| SL-2 | b | R-3 | | 2 | planned | C-7 |\n\n| ID | System requirement | Phenomena | Trace | Check |\n|---|---|---|---|---|\n| SR-1 | a | | R-1; C-1 | |\n| SR-2 | b | | R-1 | |\n| SR-3 | c | | R-1 | |\n| SR-4 | d | | R-3 | |\n| KL-1 | e | | R-2 | |\n";
    const MAP: &str = "[SR-1]\nchecks = [\"a.rs#f\", \"a.rs#g\"]\n\n[SR-2]\nchecks = []\n";

    fn run(id: &str) -> (Vec<String>, u8) {
        let d = Dossier::from_texts(&[("spec.md", SPEC)]);
        show("ac", &d, "m.toml", &crate::trace::parse_map(MAP), id)
    }

    #[test]
    fn sr57_in_mot_lat() {
        let (out, code) = run("SL-1");
        assert_eq!(code, 0);
        assert_eq!(
            out,
            vec![
                "slice ac/spec.md:3 SL-1: first",
                "status open, order 1, trace C-7",
                "R-1 SR-1 ac/spec.md:8: 2 checks (m.toml:1)",
                "R-1 SR-2 ac/spec.md:9: no check (m.toml:4)",
                "R-1 SR-3 ac/spec.md:10: not in m.toml",
                "R-2: no SR traces to it",
            ]
        );
    }

    #[test]
    fn sr57_khong_co_lat() {
        assert_eq!(run("SL-9"), (vec!["SL-9: no such slice".to_string()], 1));
    }
}
