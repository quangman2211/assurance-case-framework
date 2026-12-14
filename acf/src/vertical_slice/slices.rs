//! SR-24, theo C-68 và C-69: bảng Slices của Specification. Lát chỉ chứa R đã được chủ dự án
//! xác nhận ở cổng 1 (cột "Confirmed by, date" có chữ), Trace của lát trỏ về dòng C đã chốt
//! nó ở cổng 2, và trạng thái là một trong planned, open, closed.

use crate::assurance_case::proof1::{codes, Dossier, Finding, Level};
use std::collections::BTreeSet;

const STATUSES: &[&str] = &["planned", "open", "closed"];

/// R đã xác nhận: dòng R có cột "Confirmed by, date" không trống.
pub(crate) fn confirmed(d: &Dossier) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for t in d
        .tables
        .iter()
        .filter(|t| t.has_header(&["ID", "Requirement", "Confirmed by, date"]))
    {
        for r in &t.rows {
            if !t.cell(r, "Confirmed by, date").trim().is_empty() {
                set.insert(t.cell(r, "ID").to_string());
            }
        }
    }
    set
}

/// Lỗi của một dòng lát, hoặc rỗng khi dòng đúng luật.
fn problems(reqs: &str, trace: &str, status: &str, ok: &BTreeSet<String>) -> Vec<String> {
    let mut out = Vec::new();
    for c in codes(reqs).into_iter().filter(|c| c.starts_with("R-")) {
        if !ok.contains(&c) {
            out.push(format!("{c} is not confirmed at gate 1 (Confirmed by, date is empty or the R does not exist)"));
        }
    }
    if !codes(trace).iter().any(|c| c.starts_with("C-")) {
        out.push("Trace has no C row; the owner settles slices at gate 2".to_string());
    }
    if !STATUSES.contains(&status.trim()) {
        out.push(format!(
            "Status {:?} is not one of planned, open, closed",
            status.trim()
        ));
    }
    out
}

pub fn sr24(d: &Dossier) -> Vec<Finding> {
    let ok = confirmed(d);
    let mut out = Vec::new();
    for t in d
        .tables
        .iter()
        .filter(|t| t.has_header(&["ID", "Slice", "Requirements", "Status", "Trace"]))
    {
        for r in &t.rows {
            for m in problems(
                t.cell(r, "Requirements"),
                t.cell(r, "Trace"),
                t.cell(r, "Status"),
                &ok,
            ) {
                out.push(Finding {
                    sr: "SR-24",
                    file: t.file.clone(),
                    line: r.line,
                    level: Level::Red,
                    msg: format!("slice {}: {m}", t.cell(r, "ID")),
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

    const REQ: &str = "| ID | Requirement | Confirmed by, date |\n|---|---|---|\n| R-1 | a | owner, 12/12/2026 |\n| R-2 | b | |\n";
    const HEAD: &str = "| ID | Slice | Requirements | Competency questions | Order | Status | Trace |\n|---|---|---|---|---|---|---|\n";

    fn run(rows: &str) -> Vec<Finding> {
        let spec = format!("{HEAD}{rows}");
        sr24(&Dossier::from_texts(&[("req.md", REQ), ("spec.md", &spec)]))
    }

    #[test]
    fn lat_dung_luat() {
        assert!(run("| SL-1 | first | R-1 | CQ-1 | 1 | open | C-69 |\n").is_empty());
    }

    #[test]
    fn r_chua_xac_nhan() {
        let f = run("| SL-1 | first | R-1, R-2, R-9 | | 1 | planned | C-69 |\n");
        assert_eq!(f.len(), 2);
        assert!(f[0].msg.contains("R-2"));
        assert!(f[1].msg.contains("R-9"));
        assert_eq!(f[0].sr, "SR-24");
        assert_eq!(f[0].line, 3);
    }

    #[test]
    fn chi_xet_ma_r() {
        assert!(run("| SL-1 | first | R-1, CQ-7 | | 1 | closed | C-69 |\n").is_empty());
    }

    #[test]
    fn thieu_dong_c() {
        let f = run("| SL-1 | first | R-1 | | 1 | open | R-1 |\n");
        assert_eq!(f.len(), 1);
        assert!(f[0].msg.contains("no C row"));
    }

    #[test]
    fn trang_thai_la() {
        let f = run("| SL-1 | first | R-1 | | 1 | done | C-69 |\n");
        assert_eq!(f.len(), 1);
        assert!(f[0].msg.contains("\"done\""));
    }

    #[test]
    fn bang_khac_khong_xet() {
        let d = Dossier::from_texts(&[("x.md", "| ID | Slice |\n|---|---|\n| SL-1 | R-2 |\n")]);
        assert!(sr24(&d).is_empty());
    }
}
