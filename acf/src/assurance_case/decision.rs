//! SR-44: bảng quyết định của agent trong Design (C-98, R-10, R-5).
//!
//! Mỗi quyết định kiến trúc ghi bối cảnh, ít nhất hai phương án, được mất của từng phương án,
//! lý do truy về chính dự án, cách giữ và trạng thái (K-21, K-22, K-23). Luật đọc bảng của
//! hồ sơ, không cần mạng; phần so với nhánh đích (SR-46) nằm ở chỗ khác.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::assurance_case::proof1::{at, codes, with_fix, Dossier, Finding, Level};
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
pub fn compliance_ok(root: &Path, srs: &BTreeSet<String>, cell: &str) -> bool {
    let c = cell.trim().trim_matches('`');
    if let Some(reason) = c.strip_prefix("manual:") {
        return !reason.trim().is_empty();
    }
    if srs.contains(c) {
        return true;
    }
    path_exists(root, c)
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

/// Đường dẫn tồn tại như đích của `sr_map` (SR-18): tệp hay thư mục; `tệp#hàm` thì tệp có hàm ấy.
fn path_exists(root: &Path, target: &str) -> bool {
    let (path, name) = match target.split_once('#') {
        Some((p, n)) => (p, Some(n)),
        None => (target, None),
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

/// Các cột bảng Parallel changes phải có (SR-52).
pub const PC_COLS: &[&str] = &["Replacee", "Replacer", "Rationale", "Closes with", "Status"];

fn is_pc_id(s: &str) -> bool {
    s.strip_prefix("PC-")
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// Bảng Parallel changes: trong tệp Design, cột đầu `ID` và có cột Replacee hay dòng `PC-n`.
fn is_pc_table(t: &Table) -> bool {
    is_design_file(t)
        && t.header.first().map(String::as_str) == Some("ID")
        && (t.col("Replacee").is_some()
            || t.rows
                .iter()
                .any(|r| r.cells.first().is_some_and(|c| is_pc_id(c.trim()))))
}

/// Các đường dẫn trong một ô, ngăn bằng `;`.
fn paths(cell: &str) -> Vec<String> {
    cell.split(';')
        .map(|p| p.trim().trim_matches('`').trim().to_string())
        .filter(|p| !blank(p))
        .collect()
}

/// Ô Consequences ghi `no parallel change` kèm ít nhất một chữ lý do (C-134).
fn no_pc_reason(consequences: &str) -> bool {
    consequences
        .split_once("no parallel change")
        .is_some_and(|(_, rest)| rest.chars().any(char::is_alphanumeric))
}

/// Trạng thái của từng lát, theo bảng Slices.
fn slice_status(d: &Dossier) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for t in d
        .tables
        .iter()
        .filter(|t| t.has_header(&["ID", "Slice", "Status"]))
    {
        for r in &t.rows {
            out.insert(
                t.cell(r, "ID").trim().to_string(),
                t.cell(r, "Status").trim().to_lowercase(),
            );
        }
    }
    out
}

fn pc_row_errors(
    root: &Path,
    t: &Table,
    r: &Row,
    defined: &BTreeSet<String>,
    slices: &BTreeMap<String, String>,
) -> Vec<String> {
    let id = t.cell(r, "ID").trim();
    let mut out = Vec::new();
    for col in ["Replacee", "Replacer"] {
        if t.col(col).is_some() && paths(t.cell(r, col)).is_empty() {
            out.push(format!("{id}: {col} is empty"));
        }
    }
    let status = t.cell(r, "Status").trim();
    if t.col("Status").is_some() && status != "open" && status != "closed" {
        out.push(format!(
            "{id}: Status is `{status}`, not `open` or `closed`"
        ));
    }
    if t.col("Rationale").is_some() {
        let cs = codes(t.cell(r, "Rationale"));
        if !cs
            .iter()
            .any(|c| c.starts_with("C-") || c.starts_with("D-"))
        {
            out.push(format!("{id}: Rationale names no C or D code"));
        }
        for c in cs.iter().filter(|c| !defined.contains(*c)) {
            out.push(format!(
                "{id}: Rationale points to {c}, a code that does not exist"
            ));
        }
    }
    if t.col("Closes with").is_some() {
        let sl = t.cell(r, "Closes with").trim();
        match slices.get(sl) {
            None => out.push(format!("{id}: Closes with `{sl}` is not a slice in the Slices table")),
            Some(s) if status == "open" && s == "closed" => out.push(format!(
                "{id} is still open but its slice {sl} is closed: finish the replacement or reopen the slice"
            )),
            Some(_) => {}
        }
    }
    if status == "closed" {
        for p in paths(t.cell(r, "Replacee")) {
            if path_exists(root, &p) {
                out.push(format!(
                    "{id} is closed but its Replacee `{p}` still exists"
                ));
            }
        }
    }
    out
}

/// Đường dẫn Replacee của các dòng PC `open` (SR-53).
pub fn open_replacees(d: &Dossier) -> Vec<String> {
    d.tables
        .iter()
        .filter(|t| is_pc_table(t))
        .flat_map(|t| {
            t.rows
                .iter()
                .filter(|r| t.cell(r, "Status").trim() == "open")
                .flat_map(|r| paths(t.cell(r, "Replacee")))
        })
        .collect()
}

/// SR-52. `root` là thư mục mà đường dẫn Replacee tính từ.
pub fn sr52(root: &Path, d: &Dossier) -> Vec<Finding> {
    let defined = d.defined();
    let slices = slice_status(d);
    let pcs: Vec<&Table> = d.tables.iter().filter(|t| is_pc_table(t)).collect();
    let mut out = Vec::new();
    let mut cited: BTreeSet<String> = BTreeSet::new();
    for t in &pcs {
        let missing: Vec<&str> = PC_COLS
            .iter()
            .copied()
            .filter(|c| t.col(c).is_none())
            .collect();
        if !missing.is_empty() {
            out.push(Finding {
                sr: "SR-52",
                file: t.file.clone(),
                line: t.rows.first().map_or(1, |r| r.line),
                level: Level::Red,
                msg: format!(
                    "Parallel changes table lacks column(s): {}",
                    missing.join(", ")
                ),
                fix: Some(format!(
                    "add the column(s) {} to the Parallel changes table",
                    missing.join(", ")
                )),
            });
        }
        for r in &t.rows {
            cited.extend(codes(t.cell(r, "Rationale")));
            for msg in pc_row_errors(root, t, r, &defined, &slices) {
                out.push(Finding {
                    sr: "SR-52",
                    file: t.file.clone(),
                    line: r.line,
                    level: Level::Red,
                    msg,
                    fix: Some(format!("correct the row at {}", at(t, r))),
                });
            }
        }
    }
    // D-n bị thay mà không có dòng PC (chỉ tính D thay trực tiếp).
    let mut consequences: BTreeMap<String, String> = BTreeMap::new();
    let mut superseded: Vec<(&Table, &Row, String, String)> = Vec::new();
    for t in d.tables.iter().filter(|t| is_decision_table(t)) {
        for r in &t.rows {
            let id = t.cell(r, "ID").trim().to_string();
            consequences.insert(id.clone(), t.cell(r, "Consequences").to_string());
            if let Some(m) = t.cell(r, "Status").trim().strip_prefix("superseded by ") {
                superseded.push((t, r, id, m.trim().to_string()));
            }
        }
    }
    for (t, r, id, m) in superseded {
        if cited.contains(&id) || cited.contains(&m) {
            continue;
        }
        if consequences.get(&m).is_some_and(|c| no_pc_reason(c)) {
            continue;
        }
        // Hồ sơ cũ chưa có bảng Parallel changes thì chỉ đánh dấu (SR-50).
        let level = if pcs.is_empty() {
            Level::Mark
        } else {
            Level::Red
        };
        out.push(Finding {
            sr: "SR-52",
            file: t.file.clone(),
            line: r.line,
            level,
            msg: format!("{id} is superseded by {m} but no Parallel changes row has Rationale {id} or {m}"),
            fix: Some(format!(
                "add a PC row with Rationale {m}, or write `no parallel change` with a reason in the Consequences of {m}"
            )),
        });
    }
    out
}

/// SR-52 với `--base`: dòng PC `open` ở bản trước (`before`) mà bản sau bỏ, hay đổi ô Replacee
/// hoặc Closes with. Đỏ khi không commit nào có `Choice: C-n`.
pub fn sr52_changes(path: &str, before: &str, after: &str) -> Vec<String> {
    let rows = |text: &str| {
        let mut m: BTreeMap<String, (String, String, String)> = BTreeMap::new();
        for t in crate::table::parse(Path::new(path), text) {
            if !is_pc_table(&t) {
                continue;
            }
            for r in &t.rows {
                m.insert(
                    t.cell(r, "ID").trim().to_string(),
                    (
                        t.cell(r, "Status").trim().to_string(),
                        t.cell(r, "Replacee").trim().to_string(),
                        t.cell(r, "Closes with").trim().to_string(),
                    ),
                );
            }
        }
        m
    };
    let (a, b) = (rows(before), rows(after));
    let mut out = Vec::new();
    for (id, (_, rep, sl)) in a.iter().filter(|(_, v)| v.0 == "open") {
        match b.get(id) {
            None => out.push(format!("open {id} was removed")),
            Some((_, rep2, sl2)) => {
                if rep != rep2 {
                    out.push(format!("open {id}: Replacee changed"));
                }
                if sl != sl2 {
                    out.push(format!("open {id}: Closes with changed"));
                }
            }
        }
    }
    out
}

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

    const SL: &str =
        "| ID | Slice | Status |\n|---|---|---|\n| SL-1 | a | open |\n| SL-2 | b | closed |\n";
    const PCH: &str = "| ID | Replacee | Replacer | Rationale | Closes with | Status |\n|---|---|---|---|---|---|\n";
    const DH: &str = "| ID | Context | Options | Decision | Trace | Consequences | Compliance | Status |\n|---|---|---|---|---|---|---|---|\n";

    fn pc(design: &str) -> Vec<String> {
        let root = crate::testutil::dir(&[("src/a.rs", "fn keep() {}\n"), ("old/x.rs", "")]);
        let d = Dossier::from_texts(&[
            ("choices.md", REST),
            ("solution-space/specification.md", SL),
            ("solution-space/design.md", design),
        ]);
        sr52(&root, &d)
            .iter()
            .map(|f| format!("{:?} {}", f.level, f.msg))
            .collect()
    }

    #[test]
    fn sr52_dong_pc() {
        assert!(pc(&format!(
            "{PCH}| PC-1 | old; `src/a.rs#keep` | src/a.rs | C-1 | SL-1 | open |\n"
        ))
        .is_empty());
        assert!(pc(&format!(
            "{PCH}| PC-1 | gone/; src/a.rs#gone | src | C-1 | SL-2 | closed |\n"
        ))
        .is_empty());
        let cases = [
            ("| PC-1 | … | - | C-1 | SL-1 | open |", vec!["Red PC-1: Replacee is empty", "Red PC-1: Replacer is empty"]),
            ("| PC-1 | a | b | C-1 | SL-1 | done |", vec!["Red PC-1: Status is `done`, not `open` or `closed`"]),
            ("| PC-1 | a | b | R-1 | SL-1 | open |", vec!["Red PC-1: Rationale names no C or D code"]),
            ("| PC-1 | a | b | C-9 | SL-1 | open |", vec!["Red PC-1: Rationale points to C-9, a code that does not exist"]),
            ("| PC-1 | a | b | C-1 | SL-9 | open |", vec!["Red PC-1: Closes with `SL-9` is not a slice in the Slices table"]),
            ("| PC-1 | a | b | C-1 | SL-2 | open |", vec!["Red PC-1 is still open but its slice SL-2 is closed: finish the replacement or reopen the slice"]),
            ("| PC-1 | old; src/a.rs#keep; src/a.rs#gone | b | C-1 | SL-1 | closed |", vec!["Red PC-1 is closed but its Replacee `old` still exists", "Red PC-1 is closed but its Replacee `src/a.rs#keep` still exists"]),
        ];
        for (row, want) in cases {
            assert_eq!(pc(&format!("{PCH}{row}\n")), want, "{row}");
        }
    }

    #[test]
    fn sr52_thieu_cot_va_nhan_bang() {
        assert_eq!(
            pc("| ID | Replacee |\n|---|---|\n"),
            vec!["Red Parallel changes table lacks column(s): Replacer, Rationale, Closes with, Status"]
        );
        // Nhận theo dòng PC-n dù không có cột Replacee.
        assert_eq!(pc("| ID | X |\n|---|---|\n| PC-1 | a |\n").len(), 1);
        // Không phải tệp Design, hay cột đầu không phải ID, hay mã lệch: không xét.
        let root = crate::testutil::dir(&[]);
        let d = Dossier::from_texts(&[(
            "solution-space/specification.md",
            &format!("{PCH}| PC-1 | | | | | |\n"),
        )]);
        assert!(sr52(&root, &d).is_empty());
        assert!(pc("| Key | Replacee |\n|---|---|\n").is_empty());
        assert!(pc("| ID | X |\n|---|---|\n| PC- | a |\n| PC-1a | b |\n").is_empty());
        assert!(is_pc_id("PC-3") && !is_pc_id("PC-") && !is_pc_id("PC-x") && !is_pc_id("XPC-1"));
    }

    #[test]
    fn sr52_d_bi_thay_can_dong_pc() {
        let d1 = "| D-1 | c | a; b | A | R-1 | x | SR-1 | superseded by D-2 |\n";
        let d2 = |cons: &str| format!("| D-2 | c | a; b | B | R-1 | {cons} | SR-1 | accepted |\n");
        let pcrow = |rat: &str| format!("{PCH}| PC-1 | a | b | {rat} | SL-1 | open |\n");
        let want = "D-1 is superseded by D-2 but no Parallel changes row has Rationale D-1 or D-2";
        // Không có bảng PC (hồ sơ cũ): chỉ đánh dấu.
        assert_eq!(
            pc(&format!("{DH}{d1}{}", d2("x"))),
            vec![format!("Mark {want}")]
        );
        // Có bảng PC mà không dòng nào trỏ D-1 hay D-2: đỏ.
        assert_eq!(
            pc(&format!("{DH}{d1}{}\n{}", d2("x"), pcrow("C-1"))),
            vec![format!("Red {want}")]
        );
        assert!(pc(&format!("{DH}{d1}{}\n{}", d2("x"), pcrow("D-2"))).is_empty());
        assert!(pc(&format!("{DH}{d1}{}\n{}", d2("x"), pcrow("C-1, D-1"))).is_empty());
        assert!(pc(&format!(
            "{DH}{d1}{}\n{}",
            d2("x; no parallel change: xoá cùng PR"),
            pcrow("C-1")
        ))
        .is_empty());
        assert_eq!(
            pc(&format!(
                "{DH}{d1}{}\n{}",
                d2("`no parallel change`."),
                pcrow("C-1")
            )),
            vec![format!("Red {want}")]
        );
        assert!(
            no_pc_reason("no parallel change — old code deleted")
                && !no_pc_reason("no parallel change: - ")
                && !no_pc_reason("x")
        );
        // D-2 không có thì Consequences không cứu được (chỉ tính D thay trực tiếp).
        assert_eq!(pc(&format!("{DH}{d1}")), vec![format!("Mark {want}")]);
    }

    #[test]
    fn sr52_base() {
        let p = "solution-space/design.md";
        let b = format!(
            "{PCH}| PC-1 | a | b | C-1 | SL-1 | open |\n| PC-2 | c | d | C-1 | SL-1 | closed |\n"
        );
        assert!(sr52_changes(p, &b, &b).is_empty());
        // Đóng dòng, đổi Replacer, bỏ dòng đã closed: được.
        let ok = format!("{PCH}| PC-1 | a | b2 | C-1 | SL-1 | closed |\n");
        assert!(sr52_changes(p, &b, &ok).is_empty());
        assert_eq!(
            sr52_changes(p, &b, &b.replace("| a | b |", "| a2 | b |")),
            vec!["open PC-1: Replacee changed"]
        );
        assert_eq!(
            sr52_changes(p, &b, &b.replace("| SL-1 | open", "| SL-3 | open")),
            vec!["open PC-1: Closes with changed"]
        );
        assert_eq!(sr52_changes(p, &b, PCH), vec!["open PC-1 was removed"]);
        assert!(sr52_changes("solution-space/specification.md", &b, "").is_empty());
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
