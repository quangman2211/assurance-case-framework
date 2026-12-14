//! SR-44: bảng quyết định của agent trong Design (C-98, R-10, R-5).
//!
//! Mỗi quyết định kiến trúc ghi bối cảnh, ít nhất hai phương án, được mất của từng phương án,
//! lý do truy về chính dự án, cách giữ và trạng thái (K-21, K-22, K-23). Luật đọc bảng của
//! hồ sơ, không cần mạng; phần so với nhánh đích (SR-46) nằm ở chỗ khác.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::proof1::{at, codes, with_fix, Dossier, Finding, Level};
use crate::table::{Row, Table};

/// Các cột bảng quyết định phải có (SR-44).
pub const DECISION_COLS: &[&str] = &[
    "Context",
    "Options",
    "Decision",
    "Trace",
    "Consequences",
    "Compliance",
    "Status",
];

/// "Trống" theo SR-37: ô rỗng, `…` hay `-`.
pub fn blank(s: &str) -> bool {
    matches!(s.trim(), "" | "…" | "-")
}

/// Số phương án (SR-44): số phần khác rỗng, khác nhau (không phân biệt hoa thường) sau khi
/// tách theo `;` nằm ngoài code span.
pub fn option_count(s: &str) -> usize {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut in_code = false;
    for ch in s.chars() {
        match ch {
            '`' => {
                in_code = !in_code;
                cur.push(ch);
            }
            ';' if !in_code => parts.push(std::mem::take(&mut cur)),
            _ => cur.push(ch),
        }
    }
    parts.push(cur);
    parts
        .iter()
        .map(|p| p.trim().to_lowercase())
        .filter(|p| !blank(p))
        .collect::<BTreeSet<_>>()
        .len()
}

/// Tệp Design: tên có chữ `design`, hoặc tầng solution space viết một tệp.
fn is_design_file(t: &Table) -> bool {
    let name = t
        .file
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    name.contains("design") || name == "solution-space.md"
}

fn is_decision_id(s: &str) -> bool {
    s.strip_prefix("D-")
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// Bảng quyết định: cột đầu `ID` và một trong Decision, Options, Consequences; hoặc có dòng `D-n`.
fn is_decision_table(t: &Table) -> bool {
    if !is_design_file(t) || t.header.first().map(String::as_str) != Some("ID") {
        return false;
    }
    ["Decision", "Options", "Consequences"]
        .iter()
        .any(|c| t.col(c).is_some())
        || t.rows
            .iter()
            .any(|r| r.cells.first().is_some_and(|c| is_decision_id(c.trim())))
}

fn red(t: &Table, r: &Row, msg: String, fix: String) -> Finding {
    with_fix(
        Finding {
            sr: "SR-44",
            file: t.file.clone(),
            line: r.line,
            level: Level::Red,
            msg,
            fix: None,
        },
        fix,
    )
}

/// Ô Compliance hợp lệ: mã SR có thật, đường dẫn tồn tại như đích của `sr_map`, hay `manual: `
/// kèm ít nhất một chữ.
fn compliance_ok(root: &Path, srs: &BTreeSet<String>, cell: &str) -> bool {
    let c = cell.trim().trim_matches('`');
    if let Some(reason) = c.strip_prefix("manual:") {
        return !reason.trim().is_empty();
    }
    if srs.contains(c) {
        return true;
    }
    let (path, name) = match c.split_once('#') {
        Some((p, n)) => (p, Some(n)),
        None => (c, None),
    };
    if path.is_empty() {
        return false;
    }
    let full = root.join(path);
    match name {
        None => full.exists(),
        Some(n) => std::fs::read_to_string(full).is_ok_and(|text| {
            text.contains(&format!("fn {n}(")) || text.contains(&format!("def {n}("))
        }),
    }
}

/// Lỗi của ô Status, nếu có.
fn status_error(id: &str, status: &str, ids: &BTreeSet<String>) -> Option<String> {
    let s = status.trim();
    if s == "accepted" {
        return None;
    }
    match s.strip_prefix("superseded by ") {
        Some(m) if is_decision_id(m) && m != id && ids.contains(m) => None,
        Some(m) if m == id => Some(format!("{id}: Status says it is superseded by itself")),
        Some(m) => Some(format!(
            "{id}: Status names {m}, which is not a decision row"
        )),
        None => Some(format!(
            "{id}: Status is `{s}`, not `accepted` or `superseded by D-m`"
        )),
    }
}

/// Lỗi của một dòng quyết định (trừ Status và mã trùng, xét theo cả bảng).
fn row_errors(
    root: &Path,
    t: &Table,
    r: &Row,
    defined: &BTreeSet<String>,
    srs: &BTreeSet<String>,
) -> Vec<(String, String)> {
    let id = t.cell(r, "ID").trim();
    let mut out = Vec::new();
    for col in ["Context", "Decision", "Consequences"] {
        if t.col(col).is_some() && blank(t.cell(r, col)) {
            out.push((
                format!("{id}: {col} is empty"),
                format!("fill the {col} cell of the {id} row"),
            ));
        }
    }
    if t.col("Options").is_some() && option_count(t.cell(r, "Options")) < 2 {
        out.push((
            format!("{id}: Options has fewer than two options"),
            format!(
                "list at least two options separated by `;` in the Options cell of the {id} row"
            ),
        ));
    }
    if t.col("Trace").is_some() {
        let ok = codes(t.cell(r, "Trace")).iter().any(|c| {
            defined.contains(c)
                && (c.starts_with("R-") || c.starts_with("AC-") || c.starts_with("C-"))
        });
        if !ok {
            out.push((
                format!("{id}: Trace names no R, AC or C row of the dossier"),
                format!("write in the Trace cell of the {id} row the R, AC or C code the decision serves"),
            ));
        }
    }
    if t.col("Compliance").is_some() && !compliance_ok(root, srs, t.cell(r, "Compliance")) {
        out.push((
            format!("{id}: Compliance is not an SR, an existing path, or `manual: <reason>`"),
            format!("write in the Compliance cell of the {id} row an SR code, a path such as `file#function`, or `manual: <reason>`"),
        ));
    }
    out
}

/// SR-46: mục của một dòng D-n mà bản sau không được bỏ hay đổi: dòng còn, ô Decision, và ô
/// Status khi nó đã là `superseded by D-m`. Khoá là mã D-n.
fn kept_items(path: &str, text: &str) -> BTreeMap<String, (String, Option<String>)> {
    let mut out = BTreeMap::new();
    for t in crate::table::parse(Path::new(path), text) {
        if !is_decision_table(&t) {
            continue;
        }
        for r in &t.rows {
            let id = t.cell(r, "ID").trim();
            if is_decision_id(id) {
                let status = t.cell(r, "Status").trim();
                let sup = status
                    .starts_with("superseded by")
                    .then(|| status.to_string());
                out.insert(
                    id.to_string(),
                    (t.cell(r, "Decision").trim().to_string(), sup),
                );
            }
        }
    }
    out
}

/// SR-46: các thay đổi bị cấm giữa bản ở merge-base (`before`) và bản đang xét (`after`) của
/// một tệp Design. Gọi nơi có `--base`; đỏ khi không commit nào có `Choice: C-n`.
pub fn sr46_changes(path: &str, before: &str, after: &str) -> Vec<String> {
    let (a, b) = (kept_items(path, before), kept_items(path, after));
    let mut out = Vec::new();
    for (id, (dec, sup)) in &a {
        match b.get(id) {
            None => out.push(format!("{id} was removed (old decisions are kept, K-23)")),
            Some((dec2, sup2)) => {
                if dec != dec2 {
                    out.push(format!(
                        "{id}: Decision was rewritten; add a new D-m and mark {id} `superseded by D-m`"
                    ));
                }
                if sup.is_some() && sup != sup2 {
                    out.push(format!("{id}: Status `superseded by` was changed"));
                }
            }
        }
    }
    out
}

/// Tệp Design mà SR-46 so, tính từ thư mục hồ sơ.
pub const DESIGN_FILES: &[&str] = &["solution-space/design.md", "solution-space.md"];

/// SR-44. `root` là thư mục mà đường dẫn trong ô Compliance tính từ.
pub fn sr44(root: &Path, d: &Dossier) -> Vec<Finding> {
    let defined = d.defined();
    let srs: BTreeSet<String> = defined
        .iter()
        .filter(|c| c.starts_with("SR-"))
        .cloned()
        .collect();
    let tables: Vec<&Table> = d.tables.iter().filter(|t| is_decision_table(t)).collect();
    let ids: BTreeSet<String> = tables
        .iter()
        .flat_map(|t| t.rows.iter().map(|r| t.cell(r, "ID").trim().to_string()))
        .filter(|s| is_decision_id(s))
        .collect();
    let mut out = Vec::new();
    let mut seen: BTreeMap<String, String> = BTreeMap::new();
    let mut manual = 0;
    for t in &tables {
        let missing: Vec<&str> = DECISION_COLS
            .iter()
            .copied()
            .filter(|c| t.col(c).is_none())
            .collect();
        if !missing.is_empty() {
            let line = t
                .rows
                .first()
                .map_or(1, |r| r.line.saturating_sub(2).max(1));
            out.push(with_fix(
                Finding {
                    sr: "SR-44",
                    file: t.file.clone(),
                    line,
                    level: Level::Red,
                    msg: format!("decision table lacks column(s): {}", missing.join(", ")),
                    fix: None,
                },
                format!(
                    "add the column(s) {} to the decision table",
                    missing.join(", ")
                ),
            ));
        }
        for r in &t.rows {
            let id = t.cell(r, "ID").trim().to_string();
            if let Some(first) = seen.insert(id.clone(), at(t, r)) {
                out.push(red(
                    t,
                    r,
                    format!("{id}: two rows have this code (first at {first})"),
                    format!("give the row at {} a new code", at(t, r)),
                ));
            }
            for (msg, fix) in row_errors(root, t, r, &defined, &srs) {
                out.push(red(t, r, msg, format!("{fix} ({})", at(t, r))));
            }
            if t.col("Status").is_some() {
                if let Some(msg) = status_error(&id, t.cell(r, "Status"), &ids) {
                    out.push(red(
                        t,
                        r,
                        msg,
                        format!(
                            "write `accepted` or `superseded by D-m` in the Status cell ({})",
                            at(t, r)
                        ),
                    ));
                }
            }
            let comp = t.cell(r, "Compliance");
            if comp.trim().trim_matches('`').starts_with("manual:")
                && compliance_ok(root, &srs, comp)
            {
                manual += 1;
            }
        }
    }
    if manual > 0 {
        let t = tables[0];
        out.push(Finding {
            sr: "SR-44",
            file: t.file.clone(),
            line: t.rows.first().map_or(1, |r| r.line),
            level: Level::Exempt,
            msg: format!("{manual} decision(s) kept by `manual:` Compliance, which no check verifies (KL-46)"),
            fix: Some("none needed now; replace `manual:` with an SR or a check when one can keep the decision".into()),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "| ID | Context | Options | Decision | Trace | Consequences | Compliance | Status |\n|---|---|---|---|---|---|---|---|\n";
    const REST: &str =
        "| ID | X |\n|---|---|\n| R-1 | r |\n| C-1 | c |\n| SR-1 | s |\n| K-1 | k |\n";

    fn run(rows: &str) -> Vec<String> {
        run_in("solution-space/design.md", &format!("{HEAD}{rows}"))
    }

    fn run_in(file: &str, text: &str) -> Vec<String> {
        let root = crate::testutil::dir(&[("src/a.rs", "fn keep() {}\n")]);
        let d = Dossier::from_texts(&[("choices.md", REST), (file, text)]);
        sr44(&root, &d)
            .iter()
            .map(|f| format!("{:?} {}", f.level, f.msg))
            .collect()
    }

    const OK: &str = "| D-1 | ctx | a; b | a | R-1 | a: x. b: y | SR-1 | accepted |\n";

    #[test]
    fn dong_du_thi_xanh() {
        assert!(run(OK).is_empty());
        assert!(run("| D-1 | c | a; b | a | C-1, K-1 | x | src/a.rs | accepted |\n").is_empty());
        assert!(run("| D-1 | c | a; b | a | R-1 | x | src/a.rs#keep | accepted |\n").is_empty());
    }

    #[test]
    fn o_trong_thi_do() {
        let got = run("| D-1 | … | a; b | - | R-1 |  | SR-1 | accepted |\n");
        assert_eq!(
            got,
            vec![
                "Red D-1: Context is empty",
                "Red D-1: Decision is empty",
                "Red D-1: Consequences is empty",
            ]
        );
    }

    #[test]
    fn dem_phuong_an() {
        assert_eq!(option_count("a; b"), 2);
        assert_eq!(option_count("a; A ; "), 1);
        assert_eq!(option_count("`x; y`"), 1);
        assert_eq!(option_count("`x; y`; z"), 2);
        assert_eq!(option_count("a; …; -"), 1);
        assert_eq!(option_count(""), 0);
        let got = run("| D-1 | c | a; a | a | R-1 | x | SR-1 | accepted |\n");
        assert_eq!(got, vec!["Red D-1: Options has fewer than two options"]);
    }

    #[test]
    fn trace_phai_la_r_ac_c_co_that() {
        for t in ["K-1", "R-9", "SR-1", ""] {
            let got = run(&format!(
                "| D-1 | c | a; b | a | {t} | x | SR-1 | accepted |\n"
            ));
            assert_eq!(
                got,
                vec!["Red D-1: Trace names no R, AC or C row of the dossier"],
                "{t}"
            );
        }
    }

    #[test]
    fn compliance() {
        for c in [
            "manual: lý do",
            "`manual: x`",
            "SR-1",
            "src/a.rs",
            "src",
            "src/a.rs#keep",
        ] {
            assert!(
                run(&format!(
                    "| D-1 | c | a; b | a | R-1 | x | {c} | accepted |\n"
                ))
                .iter()
                .all(|m| !m.starts_with("Red")),
                "{c}"
            );
        }
        for c in [
            "manual:",
            "manual:  ",
            "SR-9",
            "src/b.rs",
            "src/a.rs#gone",
            "#keep",
            "",
        ] {
            let got = run(&format!(
                "| D-1 | c | a; b | a | R-1 | x | {c} | accepted |\n"
            ));
            assert_eq!(
                got,
                vec!["Red D-1: Compliance is not an SR, an existing path, or `manual: <reason>`"],
                "{c}"
            );
        }
    }

    #[test]
    fn note_dem_manual() {
        let got = run("| D-1 | c | a; b | a | R-1 | x | manual: m | accepted |\n| D-2 | c | a; b | a | R-1 | x | manual: n | accepted |\n");
        assert_eq!(
            got,
            vec!["Exempt 2 decision(s) kept by `manual:` Compliance, which no check verifies (KL-46)"]
        );
    }

    #[test]
    fn status() {
        let two = "| D-2 | c | a; b | a | R-1 | x | SR-1 | accepted |\n";
        assert!(run(&format!(
            "| D-1 | c | a; b | a | R-1 | x | SR-1 | superseded by D-2 |\n{two}"
        ))
        .is_empty());
        let cases = [
            (
                "Accepted",
                "Red D-1: Status is `Accepted`, not `accepted` or `superseded by D-m`",
            ),
            (
                "",
                "Red D-1: Status is ``, not `accepted` or `superseded by D-m`",
            ),
            (
                "superseded by D-1",
                "Red D-1: Status says it is superseded by itself",
            ),
            (
                "superseded by D-9",
                "Red D-1: Status names D-9, which is not a decision row",
            ),
            (
                "superseded by C-1",
                "Red D-1: Status names C-1, which is not a decision row",
            ),
        ];
        for (s, want) in cases {
            let got = run(&format!(
                "| D-1 | c | a; b | a | R-1 | x | SR-1 | {s} |\n{two}"
            ));
            assert_eq!(got, vec![want], "{s}");
        }
    }

    #[test]
    fn ma_trung_thi_do() {
        let got = run(&format!("{OK}{OK}"));
        assert_eq!(got.len(), 1);
        assert!(got[0]
            .starts_with("Red D-1: two rows have this code (first at solution-space/design.md:3)"));
    }

    #[test]
    fn thieu_cot() {
        let got = run_in(
            "solution-space/design.md",
            "| ID | Decision | Rationale |\n|---|---|---|\n| D-1 | a | b |\n",
        );
        assert_eq!(
            got,
            vec!["Red decision table lacks column(s): Context, Options, Trace, Consequences, Compliance, Status"]
        );
        // Nhận bảng theo dòng D-n dù không có cột đặc trưng nào.
        let got = run_in(
            "solution-space/design.md",
            "| ID | X |\n|---|---|\n| D-1 | a |\n",
        );
        assert_eq!(got.len(), 1);
        assert!(
            got[0].starts_with("Red decision table lacks column(s): Context, Options, Decision")
        );
        // Bảng rỗng chỉ có tiêu đề (như mẫu) cũng phải đủ cột.
        let got = run_in(
            "solution-space.md",
            "| ID | Context | Options | Decision |\n|---|---|---|---|\n",
        );
        assert_eq!(
            got,
            vec!["Red decision table lacks column(s): Trace, Consequences, Compliance, Status"]
        );
    }

    #[test]
    fn chi_xet_bang_quyet_dinh_trong_design() {
        // Không phải tệp Design.
        assert!(run_in(
            "solution-space/specification.md",
            &format!("{HEAD}| D-1 | | | | | | | |\n")
        )
        .is_empty());
        assert!(run_in(
            "problem-space/x.md",
            "| ID | Decision |\n|---|---|\n| D-1 | a |\n"
        )
        .is_empty());
        // Tệp Design nhưng không phải bảng quyết định.
        assert!(run_in(
            "solution-space/design.md",
            "| ID | Design constraint |\n|---|---|\n| CO-1 | a |\n"
        )
        .is_empty());
        assert!(run_in(
            "solution-space/design.md",
            "| Key | Decision |\n|---|---|\n| D-1 | a |\n"
        )
        .is_empty());
        assert!(run_in(
            "solution-space/design.md",
            "| ID | X |\n|---|---|\n| D-x | a |\n| D- | b |\n"
        )
        .is_empty());
        // Nhận theo từng cột đặc trưng.
        for c in ["Decision", "Options", "Consequences"] {
            let got = run_in(
                "solution-space/Design.md",
                &format!("| ID | {c} |\n|---|---|\n"),
            );
            assert_eq!(got.len(), 1, "{c}");
        }
    }

    const D2: &str = "| ID | Context | Options | Decision | Trace | Consequences | Compliance | Status |\n|---|---|---|---|---|---|---|---|\n| D-1 | c | a; b | dùng A | R-1 | x | SR-1 | superseded by D-2 |\n| D-2 | c | a; b | dùng B | R-1 | x | SR-1 | accepted |\n";
    const P: &str = "solution-space/design.md";

    #[test]
    fn sr46_giu_quyet_dinh_cu() {
        assert!(sr46_changes(P, D2, D2).is_empty());
        // Sửa ô khác (viết bù) và thêm dòng mới thì được.
        let more = format!(
            "{}| D-3 | c | a; b | dùng C | R-1 | x | SR-1 | accepted |\n",
            D2.replace("| c | a; b | dùng A", "| ctx mới | a; b; c | dùng A")
        );
        assert!(sr46_changes(P, D2, &more).is_empty());
        // D-2 còn `accepted` nên đổi Status của nó được.
        assert!(sr46_changes(
            P,
            D2,
            &D2.replace(
                "dùng B | R-1 | x | SR-1 | accepted",
                "dùng B | R-1 | x | SR-1 | superseded by D-1"
            )
        )
        .is_empty());
        assert_eq!(
            sr46_changes(P, D2, &D2.replace("dùng A", "dùng Z")),
            vec!["D-1: Decision was rewritten; add a new D-m and mark D-1 `superseded by D-m`"]
        );
        assert_eq!(
            sr46_changes(P, D2, &D2.replace("superseded by D-2", "accepted")),
            vec!["D-1: Status `superseded by` was changed"]
        );
        let gone = D2.replace(
            "| D-2 | c | a; b | dùng B | R-1 | x | SR-1 | accepted |\n",
            "",
        );
        assert_eq!(
            sr46_changes(P, D2, &gone),
            vec!["D-2 was removed (old decisions are kept, K-23)"]
        );
        // Không phải tệp Design thì không so; bản trước rỗng (tệp mới) thì không có gì để giữ.
        assert!(sr46_changes("solution-space/specification.md", D2, "").is_empty());
        assert!(sr46_changes(P, "", D2).is_empty());
        assert_eq!(
            DESIGN_FILES,
            ["solution-space/design.md", "solution-space.md"]
        );
    }

    #[test]
    fn blank_va_id() {
        assert!(blank(" … ") && blank("-") && blank(" ") && !blank("a"));
        assert!(
            is_decision_id("D-12")
                && !is_decision_id("D-")
                && !is_decision_id("D-1a")
                && !is_decision_id("CD-1")
        );
    }
}
