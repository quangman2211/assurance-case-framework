//! Sổ lời và các cột của `choices.md` thêm ở SL-2d: SR-48 (sổ lời), SR-49 (cột Statement),
//! SR-45 (số phương án; Context, Compliance của dòng `Design Constraint`).
//! Phần so với nhánh đích nằm ở chỗ khác.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::proof1::{at, codes, with_fix, Dossier, Finding, Level};
use crate::table::{Row, Table};

/// Cột của sổ lời (C-129).
pub const ST_COLS: &[&str] = &["ID", "Date", "Attributed to", "Type", "Text", "Parent item"];

/// Ô Text của dòng gom các lựa chọn có trước sổ lời (SR-49).
pub const NOT_COPIED: &str = "(chưa chép)";

/// Mã `ST-n`.
pub fn is_st_id(s: &str) -> bool {
    s.strip_prefix("ST-")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
}

/// Mọi mã `ST-n` trong một ô.
pub fn st_codes(s: &str) -> Vec<String> {
    s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|w| is_st_id(w))
        .map(str::to_string)
        .collect()
}

/// Một dòng sổ lời đã đọc.
#[derive(Debug, Clone, PartialEq)]
pub struct Statement {
    pub owner: bool,
    pub approval: bool,
    pub not_copied: bool,
}

fn ledger_tables(d: &Dossier) -> impl Iterator<Item = &Table> {
    d.tables.iter().filter(|t| t.has_header(ST_COLS))
}

/// Các dòng sổ lời, theo mã.
pub fn ledger(d: &Dossier) -> BTreeMap<String, Statement> {
    let mut out = BTreeMap::new();
    for t in ledger_tables(d) {
        for r in t.rows.iter().filter(|r| is_st_id(t.cell(r, "ID").trim())) {
            out.insert(
                t.cell(r, "ID").trim().to_string(),
                Statement {
                    owner: t.cell(r, "Attributed to").trim() == "owner",
                    approval: t.cell(r, "Type").trim() == "approval",
                    not_copied: t.cell(r, "Text").trim() == NOT_COPIED,
                },
            );
        }
    }
    out
}

fn red(sr: &'static str, t: &Table, r: &Row, msg: String, fix: String) -> Finding {
    with_fix(
        Finding {
            sr,
            file: t.file.clone(),
            line: r.line,
            level: Level::Red,
            msg,
            fix: None,
        },
        format!("{fix} ({})", at(t, r)),
    )
}

/// SR-48: mỗi dòng sổ lời đủ ô, Type đúng, `approval` có Parent item.
pub fn sr48(d: &Dossier) -> Vec<Finding> {
    let mut out = Vec::new();
    for t in ledger_tables(d) {
        for r in t.rows.iter().filter(|r| is_st_id(t.cell(r, "ID").trim())) {
            let id = t.cell(r, "ID").trim();
            for col in ["Date", "Attributed to", "Text"] {
                if crate::decision::blank(t.cell(r, col)) {
                    out.push(red(
                        "SR-48",
                        t,
                        r,
                        format!("{id}: missing {col}"),
                        format!("fill the {col} cell of {id}"),
                    ));
                }
            }
            let ty = t.cell(r, "Type").trim();
            if ty != "proposal" && ty != "approval" {
                out.push(red(
                    "SR-48",
                    t,
                    r,
                    format!("{id}: Type `{ty}` is neither `proposal` nor `approval`"),
                    format!("write `proposal` or `approval` in the Type cell of {id}"),
                ));
            } else if ty == "approval" && crate::decision::blank(t.cell(r, "Parent item")) {
                out.push(red(
                    "SR-48",
                    t,
                    r,
                    format!("{id}: an `approval` names no Parent item"),
                    format!("write the C code, gate or PR this approval settles in the Parent item cell of {id}"),
                ));
            }
        }
    }
    out
}

/// Bảng của `choices.md` có cột ID: các dòng có ô ID là đúng một mã C-n.
fn choice_rows(d: &Dossier) -> Vec<(&Table, &Row, String)> {
    let mut out = Vec::new();
    for t in d
        .tables
        .iter()
        .filter(|t| t.has_header(&["ID", "Type", "`actionOption`"]))
    {
        for r in &t.rows {
            let id = t.cell(r, "ID").trim();
            if codes(id) == [id] && id.starts_with("C-") {
                out.push((t, r, id.to_string()));
            }
        }
    }
    out
}

fn mark(sr: &'static str, file: &Path, line: usize, msg: String) -> Finding {
    Finding {
        sr,
        file: file.to_path_buf(),
        line,
        level: Level::Mark,
        msg,
        fix: None,
    }
}

/// SR-49: mỗi dòng `choices.md` trỏ về ít nhất một dòng sổ lời của chủ dự án. `old` là các mã
/// C-n đã có ở nhánh đích (`--base`); `None` khi không so nhánh.
pub fn sr49(d: &Dossier, old: Option<&BTreeSet<String>>) -> Vec<Finding> {
    let st = ledger(d);
    let rows = choice_rows(d);
    let mut out = Vec::new();
    let mut not_copied = Vec::new();
    for (t, r, id) in &rows {
        if t.col("Statement").is_none() {
            continue;
        }
        let cs = st_codes(t.cell(r, "Statement"));
        if cs.is_empty() {
            out.push(red(
                "SR-49",
                t,
                r,
                format!("{id}: Statement names no ST-n row"),
                format!(
                    "write the ST-n code(s) of the statement(s) behind {id} in its Statement cell"
                ),
            ));
            continue;
        }
        let missing: Vec<&String> = cs.iter().filter(|c| !st.contains_key(*c)).collect();
        for c in &missing {
            out.push(red(
                "SR-49",
                t,
                r,
                format!("{id}: Statement points to {c}, which is not in the statement ledger"),
                format!("add {c} to problem-space/stakeholder-statements.md, or correct the code"),
            ));
        }
        let found: Vec<&Statement> = cs.iter().filter_map(|c| st.get(c)).collect();
        if !missing.is_empty() {
            continue;
        }
        if !found.iter().any(|s| s.owner) {
            out.push(red(
                "SR-49",
                t,
                r,
                format!("{id}: no statement it points to is the owner's (BP-1)"),
                format!("point {id} to a statement attributed to `owner`"),
            ));
            continue;
        }
        if found.iter().all(|s| s.not_copied) {
            match old {
                Some(o) if o.contains(id) => {}
                Some(_) => out.push(red(
                    "SR-49",
                    t,
                    r,
                    format!("{id}: a new choice points only to a `{NOT_COPIED}` statement"),
                    format!(
                        "add the owner's words for {id} to the statement ledger and point to them"
                    ),
                )),
                None => not_copied.push((t, r)),
            }
        }
    }
    let no_col: Vec<_> = rows
        .iter()
        .filter(|(t, _, _)| t.col("Statement").is_none())
        .collect();
    if let Some((t, r, _)) = no_col.first() {
        out.push(mark(
            "SR-49",
            &t.file,
            r.line,
            format!(
                "{} choice row(s) have no Statement column yet (SL-2d)",
                no_col.len()
            ),
        ));
    }
    if let Some((t, r)) = not_copied.first() {
        out.push(mark("SR-49", &t.file, r.line, format!("{} choice row(s) point only to a `{NOT_COPIED}` statement; allowed only for rows already on the target branch (`--base`)", not_copied.len())));
    }
    out
}

/// Dòng cũ ghi lời chủ dự án tự nêu, chưa chuyển sang sổ lời (SR-45).
fn owner_stated(s: &str) -> bool {
    let s = s.trim().to_lowercase();
    s.starts_with("do chủ dự án nêu") || s.starts_with("owner-stated")
}

/// SR-45 (phần không cần nhánh đích): ít nhất hai phương án, trừ lời chủ dự án tự nêu đã có
/// `approval`; dòng `Design Constraint` có Context và Compliance hợp lệ.
pub fn sr45(root: &Path, d: &Dossier, old: Option<&BTreeSet<String>>) -> Vec<Finding> {
    let st = ledger(d);
    let srs: BTreeSet<String> = d
        .defined()
        .into_iter()
        .filter(|c| c.starts_with("SR-"))
        .collect();
    let mut out = Vec::new();
    let mut lacking = BTreeSet::new();
    for (t, r, id) in choice_rows(d) {
        let ao = t.cell(r, "`actionOption`");
        let n = crate::decision::option_count(ao);
        let approved = st_codes(t.cell(r, "Statement"))
            .iter()
            .filter_map(|c| st.get(c))
            .any(|s| s.owner && s.approval);
        if owner_stated(ao) {
            match old {
                Some(o) if !o.contains(&id) => out.push(red(
                    "SR-45",
                    t,
                    r,
                    format!("{id}: a new row records an owner statement as a choice"),
                    "put the owner's words in the statement ledger (SR-48), not in choices.md"
                        .to_string(),
                )),
                _ => out.push(mark(
                    "SR-45",
                    &t.file,
                    r.line,
                    format!("{id}: owner-stated row, to be moved to the statement ledger"),
                )),
            }
        } else if n < 2 && !(n == 1 && approved) {
            out.push(red("SR-45", t, r, format!("{id}: `actionOption` has {n} option(s); at least two are needed"), format!("list at least two options, separated by `;`, in the `actionOption` cell of {id}")));
        }
        if t.cell(r, "Type").trim() == "Design Constraint" {
            for col in ["Context", "Compliance"] {
                if t.col(col).is_none() {
                    lacking.insert((t.file.clone(), t.rows[0].line, col));
                } else if crate::decision::blank(t.cell(r, col)) {
                    out.push(red(
                        "SR-45",
                        t,
                        r,
                        format!("{id}: Design Constraint without {col}"),
                        format!("fill the {col} cell of {id}"),
                    ));
                }
            }
            let comp = t.cell(r, "Compliance");
            if !crate::decision::blank(comp) && !crate::decision::compliance_ok(root, &srs, comp) {
                out.push(red("SR-45", t, r, format!("{id}: Compliance `{}` is not an SR code, an existing path, or `manual: <reason>`", comp.trim()), format!("correct the Compliance cell of {id}")));
            }
        }
    }
    // Hồ sơ cũ chưa có cột (SR-50): chỉ đánh dấu, mỗi bảng một lần.
    for (file, line, col) in lacking {
        out.push(mark(
            "SR-45",
            &file,
            line,
            format!("choice table has Design Constraint rows but no {col} column yet (C-130)"),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ST: &str =
        "| ID | Date | Attributed to | Type | Text | Parent item |\n|---|---|---|---|---|---|\n\
| ST-1 | 1/1 | owner | approval | (chưa chép) | C-1 |\n\
| ST-2 | 1/1 | owner | proposal | ý | |\n\
| ST-3 | 1/1 | Lan | approval | được | C-3 |\n\
| ST-4 | 1/1 | owner | approval | B | C-4 |\n";

    const HEAD: &str = "| ID | Choice | Type | `actionOption` | Statement | Context | Compliance |\n|---|---|---|---|---|---|---|\n";

    fn d(rows: &str) -> Dossier {
        Dossier::from_texts(&[
            ("choices.md", &format!("{HEAD}{rows}")),
            ("problem-space/stakeholder-statements.md", ST),
            (
                "solution-space/specification.md",
                "| ID | x |\n|---|---|\n| SR-2 | y |\n",
            ),
        ])
    }

    fn msgs(f: &[Finding]) -> Vec<String> {
        f.iter()
            .map(|x| format!("{:?} {}", x.level, x.msg))
            .collect()
    }

    #[test]
    fn ma_st() {
        assert!(is_st_id("ST-12") && !is_st_id("ST-") && !is_st_id("ST-1a") && !is_st_id("SST-1"));
        assert_eq!(
            st_codes("ST-1, ST-22;`ST-3` XST-4 ST-"),
            vec!["ST-1", "ST-22", "ST-3"]
        );
        let l = ledger(&d(""));
        assert_eq!(l.len(), 4);
        assert_eq!(
            l["ST-1"],
            Statement {
                owner: true,
                approval: true,
                not_copied: true
            }
        );
        assert_eq!(
            l["ST-2"],
            Statement {
                owner: true,
                approval: false,
                not_copied: false
            }
        );
        assert_eq!(
            l["ST-3"],
            Statement {
                owner: false,
                approval: true,
                not_copied: false
            }
        );
    }

    #[test]
    fn sr48_so_loi() {
        assert!(sr48(&d("")).is_empty());
        let bad = "| ID | Date | Attributed to | Type | Text | Parent item |\n|---|---|---|---|---|---|\n\
| ST-1 | | … | approval | - | |\n| ST-2 | 1/1 | owner | quote | x | |\n| ST-3 | 1/1 | owner | proposal | x | |\n| x | | | | | |\n";
        let f = sr48(&Dossier::from_texts(&[("s.md", bad)]));
        assert_eq!(
            msgs(&f),
            vec![
                "Red ST-1: missing Date",
                "Red ST-1: missing Attributed to",
                "Red ST-1: missing Text",
                "Red ST-1: an `approval` names no Parent item",
                "Red ST-2: Type `quote` is neither `proposal` nor `approval`",
            ]
        );
        assert_eq!(f[0].line, 3);
    }

    #[test]
    fn sr49_cot_statement() {
        let rows = "| C-1 | a | Goal | x; y | ST-4 | | |\n| C-2 | a | Goal | x; y | | | |\n| C-3 | a | Goal | x; y | ST-3 | | |\n\
| C-4 | a | Goal | x; y | ST-9, ST-4 | | |\n| C-5 | a | Goal | x; y | ST-1 | | |\n| C-6 | a | Goal | x; y | ST-1, ST-2 | | |\n| D-1 | a | Goal | x | | | |\n";
        assert_eq!(
            msgs(&sr49(&d(rows), None)),
            vec![
                "Red C-2: Statement names no ST-n row",
                "Red C-3: no statement it points to is the owner's (BP-1)",
                "Red C-4: Statement points to ST-9, which is not in the statement ledger",
                "Mark 1 choice row(s) point only to a `(chưa chép)` statement; allowed only for rows already on the target branch (`--base`)",
            ]
        );
        let old = BTreeSet::from(["C-5".to_string()]);
        let rows = "| C-5 | a | Goal | x; y | ST-1 | | |\n| C-7 | a | Goal | x; y | ST-1 | | |\n";
        assert_eq!(
            msgs(&sr49(&d(rows), Some(&old))),
            vec!["Red C-7: a new choice points only to a `(chưa chép)` statement"]
        );
        let nocol = Dossier::from_texts(&[("choices.md", "| ID | Type | `actionOption` |\n|---|---|---|\n| C-1 | Goal | a; b |\n| C-2 | Goal | a; b |\n")]);
        assert_eq!(
            msgs(&sr49(&nocol, None)),
            vec!["Mark 2 choice row(s) have no Statement column yet (SL-2d)"]
        );
    }

    #[test]
    fn sr45_phuong_an() {
        let rows = "| C-1 | a | Goal | x; y | ST-2 | | |\n| C-2 | a | Goal | x | ST-2 | | |\n| C-3 | a | Goal | x | ST-4 | | |\n\
| C-4 | a | Goal | x | ST-3 | | |\n| C-5 | a | Goal | x; X | ST-4 | | |\n| C-6 | a | Goal | | ST-4 | | |\n| C-7 | a | Goal | do chủ dự án nêu | ST-1 | | |\n| C-8 | a | Goal | Owner-stated | ST-1 | | |\n";
        let root = Path::new(".");
        assert_eq!(
            msgs(&sr45(root, &d(rows), None)),
            vec![
                "Red C-2: `actionOption` has 1 option(s); at least two are needed",
                "Red C-4: `actionOption` has 1 option(s); at least two are needed",
                "Red C-6: `actionOption` has 0 option(s); at least two are needed",
                "Mark C-7: owner-stated row, to be moved to the statement ledger",
                "Mark C-8: owner-stated row, to be moved to the statement ledger",
            ]
        );
        let old = BTreeSet::from(["C-7".to_string()]);
        let f = msgs(&sr45(root, &d(rows), Some(&old)));
        assert!(f.contains(
            &"Mark C-7: owner-stated row, to be moved to the statement ledger".to_string()
        ));
        assert!(
            f.contains(&"Red C-8: a new row records an owner statement as a choice".to_string())
        );
    }

    #[test]
    fn sr45_design_constraint() {
        let rows = "| C-1 | a | Design Constraint | x; y | ST-4 | vì | SR-2 |\n| C-2 | a | Design Constraint | x; y | ST-4 | … | |\n\
| C-3 | a | Design Constraint | x; y | ST-4 | vì | manual: tay |\n| C-4 | a | Design Constraint | x; y | ST-4 | vì | SR-99 |\n\
| C-5 | a | Design Constraint | x; y | ST-4 | vì | manual: |\n| C-6 | a | Goal | x; y | ST-4 | | |\n| C-7 | a | Design Constraint | x; y | ST-4 | vì | `Cargo.toml` |\n";
        let root = Path::new(".");
        assert_eq!(
            msgs(&sr45(root, &d(rows), None)),
            vec![
                "Red C-2: Design Constraint without Context",
                "Red C-2: Design Constraint without Compliance",
                "Red C-4: Compliance `SR-99` is not an SR code, an existing path, or `manual: <reason>`",
                "Red C-5: Compliance `manual:` is not an SR code, an existing path, or `manual: <reason>`",
            ]
        );
        let old = Dossier::from_texts(&[("choices.md", "| ID | Type | `actionOption` |\n|---|---|---|\n| C-1 | Design Constraint | a; b |\n| C-2 | Design Constraint | a; b |\n| C-3 | Goal | a; b |\n")]);
        let f = sr45(root, &old, None);
        assert_eq!(
            msgs(&f),
            vec![
                "Mark choice table has Design Constraint rows but no Compliance column yet (C-130)",
                "Mark choice table has Design Constraint rows but no Context column yet (C-130)",
            ]
        );
        assert_eq!(f[0].line, 3);
    }
}
