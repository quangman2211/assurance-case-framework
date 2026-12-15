//! Bộ kiểm Proof 1 (README bước 5, C-44): S, K ⊢ R có đứng vững trên hồ sơ không.
//!
//! Mỗi hàm `sr_*` thực hiện một SR trong `solution-space/specification.md`.
//! Kết quả chia ba mức, vì SR-1 chỉ chặn merge với đỏ thật:
//! - `Red`: chặn merge;
//! - `Exempt`: đỏ, nhưng mã gây đỏ có ở cột Codes của Unknowns, nên chỉ báo;
//! - `Mark`: đánh dấu, không đỏ (ví dụ C-14: lựa chọn chưa truy về problem space).

use crate::table::{self, Row, Table};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Red,
    Exempt,
    Mark,
}

#[derive(Debug, Clone)]
pub struct Finding {
    pub sr: &'static str,
    pub file: PathBuf,
    pub line: usize,
    pub level: Level,
    pub msg: String,
    /// Cách sửa, in dưới dòng RED hay NOTE của `acf check`.
    pub fix: Option<String>,
}

/// Tiền tố của các mã trong hồ sơ. Xếp dài trước để "CQ-1" không bị đọc thành "C-…".
const PREFIXES: &[&str] = &[
    "PH", "CQ", "BP", "SR", "SL", "ST", "KL", "AS", "IF", "AC", "MS", "TC", "R", "K", "C", "G", "D",
];

/// Mọi mã xuất hiện trong một chuỗi, theo thứ tự. "R-2" nằm trong "SR-2" không được tính,
/// vì ký tự đứng trước là chữ.
pub fn codes(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let boundary = i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '-');
        let mut matched = None;
        if boundary {
            for p in PREFIXES {
                let pc: Vec<char> = p.chars().collect();
                let end = i + pc.len();
                if end + 1 < chars.len() + 1
                    && chars.get(i..end) == Some(&pc[..])
                    && chars.get(end) == Some(&'-')
                {
                    let mut k = end + 1;
                    while k < chars.len() && chars[k].is_ascii_digit() {
                        k += 1;
                    }
                    // Mã lát có chữ đuôi (`SL-2b`) như bảng Slices vẫn dùng; mã khác thì không.
                    if *p == "SL" && k > end + 1 {
                        while k < chars.len() && chars[k].is_ascii_lowercase() {
                            k += 1;
                        }
                    }
                    let after_ok = k == chars.len() || !chars[k].is_alphanumeric();
                    if k > end + 1 && after_ok {
                        matched = Some((chars[i..k].iter().collect::<String>(), k));
                        break;
                    }
                }
            }
        }
        match matched {
            Some((code, k)) => {
                out.push(code);
                i = k;
            }
            None => i += 1,
        }
    }
    out
}

fn codes_with(s: &str, prefix: &str) -> BTreeSet<String> {
    codes(s)
        .into_iter()
        .filter(|c| c.split('-').next() == Some(prefix))
        .collect()
}

/// Hồ sơ của một lát: mọi bảng trong các tệp mà Proof 1 đọc.
pub struct Dossier {
    pub tables: Vec<Table>,
}

impl Dossier {
    /// Đọc hồ sơ ở thư mục gốc repo. Chỉ đọc các tệp làm nên assurance case.
    ///
    /// Mỗi tầng là một tệp (`problem-space.md`) hoặc, khi đã tách, một thư mục
    /// (`problem-space/`), như README mục Project layout. Thiếu cả hai thì lỗi, để
    /// Proof 1 không xanh trên hồ sơ rỗng. `architecture-characteristics.md` có thể không có.
    pub fn load(root: &Path) -> std::io::Result<Dossier> {
        let mut files: Vec<PathBuf> = vec![root.join("choices.md")];
        let ac = root.join("architecture-characteristics.md");
        if ac.is_file() {
            files.push(ac);
        }
        for layer in ["problem-space", "solution-space"] {
            let one = root.join(format!("{layer}.md"));
            let dir = root.join(layer);
            if !one.is_file() && !dir.is_dir() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    format!("neither {layer}.md nor {layer}/ exists"),
                ));
            }
            if one.is_file() {
                files.push(one);
            }
            if dir.is_dir() {
                let mut md: Vec<PathBuf> = fs::read_dir(&dir)?
                    .filter_map(|e| e.ok().map(|e| e.path()))
                    .filter(|p| p.extension().is_some_and(|x| x == "md"))
                    .collect();
                md.sort();
                files.extend(md);
            }
        }
        let mut tables = Vec::new();
        for f in files {
            let text = fs::read_to_string(&f)?;
            let rel = f.strip_prefix(root).unwrap_or(&f).to_path_buf();
            tables.extend(table::parse(&rel, &text));
        }
        Ok(Dossier { tables })
    }

    /// Hồ sơ dựng từ (tên tệp, chữ): cho test, và cho bản hồ sơ ở một commit cũ (SR-65).
    pub fn from_texts(files: &[(&str, &str)]) -> Dossier {
        let tables = files
            .iter()
            .flat_map(|(name, text)| table::parse(Path::new(name), text))
            .collect();
        Dossier { tables }
    }

    fn tables_with<'a>(&'a self, names: &'a [&'a str]) -> impl Iterator<Item = &'a Table> + 'a {
        self.tables.iter().filter(move |t| t.has_header(names))
    }

    /// Mã được định nghĩa: ô đầu của một hàng chỉ gồm đúng một mã.
    pub fn defined(&self) -> BTreeSet<String> {
        let mut set = BTreeSet::new();
        for t in &self.tables {
            for r in &t.rows {
                if let Some(first) = r.cells.first() {
                    let cs = codes(first);
                    if cs.len() == 1 && cs[0] == *first {
                        set.insert(first.clone());
                    }
                }
            }
        }
        set
    }

    /// Mã ở cột Codes của Unknowns. Chỉ cột Codes, không cả câu, để một mã
    /// nhắc tình cờ trong câu không gỡ chặn được.
    pub fn unknown_codes(&self) -> BTreeSet<String> {
        let mut set = BTreeSet::new();
        for t in self.tables_with(&["Codes", "Unknown (TBD/TBR)"]) {
            for r in &t.rows {
                set.extend(codes(t.cell(r, "Codes")));
            }
        }
        set
    }
}

fn finding(sr: &'static str, t: &Table, r: &Row, level: Level, msg: String) -> Finding {
    Finding {
        sr,
        file: t.file.clone(),
        line: r.line,
        level,
        msg,
        fix: None,
    }
}

/// Gắn cách sửa vào một finding.
pub fn with_fix(mut f: Finding, fix: String) -> Finding {
    f.fix = Some(fix);
    f
}

/// Cách sửa của một NOTE do Unknowns miễn thì nói rõ chưa phải làm gì.
pub fn fix_for(level: Level, red_fix: String) -> String {
    if level == Level::Exempt {
        format!("none needed now (exempt by an Unknowns row); when it is answered, {red_fix}")
    } else {
        red_fix
    }
}

/// `tệp:dòng` của một hàng, viết như dòng RED.
pub fn at(t: &Table, r: &Row) -> String {
    format!("{}:{}", t.file.display(), r.line)
}

/// R chỉ nằm trong lát `planned` của bảng Slices (nhận bảng như SR-24), không nằm trong lát
/// `open` hay `closed` nào. Đưa một lát đã bắt đầu về `planned` cần lời chốt (SR-28).
pub fn planned_only(d: &Dossier) -> BTreeSet<String> {
    let mut planned = BTreeSet::new();
    let mut started = BTreeSet::new();
    for t in d.tables_with(&["ID", "Slice", "Requirements", "Status", "Trace"]) {
        for r in &t.rows {
            let rs = codes_with(t.cell(r, "Requirements"), "R");
            if t.cell(r, "Status").trim() == "planned" {
                planned.extend(rs);
            } else {
                started.extend(rs);
            }
        }
    }
    planned.difference(&started).cloned().collect()
}

/// Đỏ thành "chỉ báo" khi một trong các mã gây đỏ có trong Unknowns.
fn red_unless(unknown: &BTreeSet<String>, causes: &[&str]) -> Level {
    if causes.iter().any(|c| unknown.contains(*c)) {
        Level::Exempt
    } else {
        Level::Red
    }
}

/// Bảng Argument: nhận ra theo ba cột chung của mẫu tiếng Anh và hồ sơ tiếng Việt. Cột trạng
/// thái là "Tình trạng" (hồ sơ dogfood) hoặc "Status" (mẫu); thiếu cột thì coi như không ghi.
const ARG_COLS: &[&str] = &["Requirement", "System requirements", "Domain knowledge"];

/// Bảng SR: cột câu chữ là "Framework phải" (hồ sơ dogfood) hoặc "System requirement" (mẫu).
fn is_sr_table(t: &Table) -> bool {
    t.has_header(&["ID", "Trace"])
        && (t.col("Framework phải").is_some() || t.col("System requirement").is_some())
}

fn argument_status(t: &Table, r: &Row) -> String {
    let cell = match t.col("Tình trạng") {
        Some(_) => t.cell(r, "Tình trạng"),
        None => t.cell(r, "Status"),
    };
    cell.trim_start_matches('*').to_lowercase()
}

const CHOICE_COLS: &[&str] = &["ID", "Type", "Rationale", "Tradeoffs", "`Recommendation`"];

/// SR-6, với C-14 và C-34: mỗi dòng `choices.md` có Type, Rationale, Tradeoffs,
/// `Recommendation`; Rationale chỉ trỏ tới mã có thật; "không khuyên" phải kèm lý do.
pub fn sr6(d: &Dossier) -> Vec<Finding> {
    let defined = d.defined();
    let mut out = Vec::new();
    for t in d.tables_with(CHOICE_COLS) {
        for r in &t.rows {
            let id = t.cell(r, "ID");
            for col in ["Type", "Rationale", "Tradeoffs", "`Recommendation`"] {
                if t.cell(r, col).is_empty() {
                    out.push(with_fix(
                        finding("SR-6", t, r, Level::Red, format!("{id}: missing {col}")),
                        format!("fill the {col} cell of the {id} row ({})", at(t, r)),
                    ));
                }
            }
            let rationale = t.cell(r, "Rationale");
            let cs = codes(rationale);
            if cs.is_empty() && !rationale.is_empty() {
                out.push(finding(
                    "SR-6",
                    t,
                    r,
                    Level::Mark,
                    format!("{id}: Rationale traces to no code (C-14)"),
                ));
            }
            for c in cs.iter().filter(|c| !defined.contains(*c)) {
                out.push(with_fix(
                    finding(
                        "SR-6",
                        t,
                        r,
                        Level::Red,
                        format!("{id}: Rationale points to {c}, a code that does not exist"),
                    ),
                    format!(
                        "replace {c} in the Rationale cell of the {id} row ({}) with an existing code, or add a row with ID {c} if it is missing",
                        at(t, r)
                    ),
                ));
            }
            let rec = t.cell(r, "`Recommendation`");
            if rec.starts_with("không khuyên") && !rec.contains(':') {
                out.push(with_fix(
                    finding(
                        "SR-6",
                        t,
                        r,
                        Level::Red,
                        format!("{id}: \"không khuyên\" (no recommendation) lacks a reason (C-34)"),
                    ),
                    format!(
                        "write the reason after a colon in the `Recommendation` cell of the {id} row ({}), as \"không khuyên: <reason>\"",
                        at(t, r)
                    ),
                ));
            }
        }
    }
    out
}

/// R nào chưa có lập luận, lập luận dựa vào K chưa kiểm, K thiếu Re-verification,
/// hai nguồn trace lệch nhau, và dòng Argument "chưa đạt".
/// Một dòng Argument: bảng, dòng, các SR và các K nó dùng.
type ArgumentRow<'a> = (&'a Table, &'a Row, BTreeSet<String>, BTreeSet<String>);

#[allow(
    clippy::too_many_lines,
    reason = "nợ có trước D-14 (KL-6: không hứa xoá nợ cũ)"
)]
pub fn sr9(d: &Dossier) -> Vec<Finding> {
    let unknown = d.unknown_codes();
    // R chỉ thuộc lát chưa tới lượt (planned): thiếu dòng Argument hay ghi chưa đạt thì chỉ
    // báo, vì mỗi lát một PR và lát sau chưa làm (C-147, C-149). R của lát open hay closed vẫn đỏ.
    let planned = planned_only(d);
    let waiting: BTreeSet<String> = unknown.union(&planned).cloned().collect();
    // Lời sửa khi chỉ báo: R được miễn vì lát chưa tới lượt thì nói vậy, không bảo tìm Unknowns.
    let fix_of = |lv: Level, rid: &str, causes: &[&str], fix: String| {
        if lv == Level::Exempt && !causes.iter().any(|c| unknown.contains(*c)) {
            format!("none needed now: {rid} belongs only to planned slices; when its slice opens, {fix}")
        } else {
            fix_for(lv, fix)
        }
    };
    let defined = d.defined();
    let mut out = Vec::new();

    // Argument: R → (hàng, SR dùng, K dùng)
    let mut arg: BTreeMap<String, ArgumentRow> = BTreeMap::new();
    for t in d.tables_with(ARG_COLS) {
        for r in &t.rows {
            let rid = t.cell(r, "Requirement").to_string();
            let srs = codes_with(t.cell(r, "System requirements"), "SR");
            let ks = codes_with(t.cell(r, "Domain knowledge"), "K");
            arg.insert(rid, (t, r, srs, ks));
        }
    }

    // Mỗi R có dòng Argument.
    for t in d.tables_with(&["ID", "Requirement", "Confirmed by, date"]) {
        for r in &t.rows {
            let rid = t.cell(r, "ID");
            if !arg.contains_key(rid) {
                let lv = red_unless(&waiting, &[rid]);
                let fix = match d.tables_with(ARG_COLS).next() {
                    Some(at_) => format!(
                        "add an {rid} row to the Argument table ({}) listing its system requirements and domain knowledge",
                        at_.file.display()
                    ),
                    None => format!(
                        "add an Argument table (Requirement, System requirements, Domain knowledge) to the Specification with an {rid} row"
                    ),
                };
                out.push(with_fix(
                    finding(
                        "SR-9",
                        t,
                        r,
                        lv,
                        format!("{rid} has no row in the Argument table"),
                    ),
                    fix_of(lv, rid, &[rid], fix),
                ));
            }
        }
    }

    // Bảng K.
    let k_cols: &[&str] = &["ID", "Verified by, date", "Used by R", "Re-verification"];
    let mut k_rows: BTreeMap<String, (&Table, &Row)> = BTreeMap::new();
    for t in d.tables_with(k_cols) {
        for r in &t.rows {
            let kid = t.cell(r, "ID").to_string();
            if t.cell(r, "Re-verification").is_empty() {
                let lv = red_unless(&unknown, &[&kid]);
                out.push(with_fix(
                    finding("SR-9", t, r, lv, format!("{kid} lacks Re-verification")),
                    fix_for(
                        lv,
                        format!(
                            "fill the Re-verification cell of the {kid} row ({}): when and how to check {kid} again",
                            at(t, r)
                        ),
                    ),
                ));
            }
            k_rows.insert(kid, (t, r));
        }
    }

    // K mà Argument dùng phải đã kiểm.
    for (rid, (at_, ar, _, ks)) in &arg {
        for k in ks {
            match k_rows.get(k) {
                None => out.push(with_fix(
                    finding(
                        "SR-9",
                        at_,
                        ar,
                        Level::Red,
                        format!("{rid} uses {k}, a code that does not exist"),
                    ),
                    format!(
                        "remove {k} from the Domain knowledge cell of the {rid} row ({}), or add a {k} row to the domain knowledge table",
                        at(at_, ar)
                    ),
                )),
                Some((kt, kr)) => {
                    let v = kt.cell(kr, "Verified by, date").to_lowercase();
                    if v.is_empty() || v.contains("chưa kiểm") || v.contains("chưa tra") {
                        let lv = red_unless(&unknown, &[k, rid]);
                        out.push(with_fix(
                            finding("SR-9", at_, ar, lv, format!("{rid} relies on {k}, not yet verified")),
                            fix_for(
                                lv,
                                format!(
                                    "verify {k} and write who and when in the Verified by, date cell of the {k} row ({}), or add {k} to the Codes cell of an Unknowns row while it is pending",
                                    at(kt, kr)
                                ),
                            ),
                        ));
                    }
                }
            }
        }
    }

    // Cột "Used by R" của K khớp Argument (Argument là chuẩn).
    for (kid, (kt, kr)) in &k_rows {
        let said = codes_with(kt.cell(kr, "Used by R"), "R");
        let real: BTreeSet<String> = arg
            .iter()
            .filter(|(_, (_, _, _, ks))| ks.contains(kid))
            .map(|(rid, _)| rid.clone())
            .collect();
        if said != real {
            let to = if real.is_empty() {
                format!("nothing (no Argument row uses {kid})")
            } else {
                real.iter().cloned().collect::<Vec<_>>().join(", ")
            };
            out.push(with_fix(
                finding(
                    "SR-9",
                    kt,
                    kr,
                    Level::Red,
                    format!(
                        "{kid}: Used by R says {:?}, the Argument table uses it in {:?}",
                        said, real
                    ),
                ),
                format!(
                    "set the Used by R cell of the {kid} row ({}) to {to}, or change the Domain knowledge cells of the Argument table if the Argument is wrong",
                    at(kt, kr)
                ),
            ));
        }
    }

    // Cột Trace của SR khớp Argument: SR truy về R nào thì phải nằm trong dòng của R đó.
    out.extend(sr9_trace(d, &arg));
    for (rid, (at_, ar, srs, _)) in &arg {
        for s in srs {
            if !defined.contains(s) {
                out.push(with_fix(
                    finding(
                        "SR-9",
                        at_,
                        ar,
                        Level::Red,
                        format!("{rid} uses {s}, a code that does not exist"),
                    ),
                    format!(
                        "remove {s} from the System requirements cell of the {rid} row ({}), or add an {s} row to the system requirements table",
                        at(at_, ar)
                    ),
                ));
            }
        }
    }

    // Dòng Argument tự ghi là chưa đạt.
    for (rid, (at_, ar, _, ks)) in &arg {
        let status = argument_status(at_, ar);
        if status.starts_with("chưa đạt") || status.starts_with("not met") {
            let mut causes: Vec<&str> = vec![rid.as_str()];
            causes.extend(ks.iter().map(String::as_str));
            let lv = red_unless(&waiting, &causes);
            out.push(with_fix(
                finding("SR-9", at_, ar, lv, format!("{rid} is marked not met")),
                fix_of(
                    lv,
                    rid,
                    &causes,
                    format!(
                        "make {rid} met (verify its domain knowledge, add the missing system requirements), then change the status cell of its Argument row ({}); or add {rid} to the Codes cell of an Unknowns row while it is pending",
                        at(at_, ar)
                    ),
                ),
            ));
        }
    }
    out
}

/// Cột Trace của SR khớp Argument; SR truy về R nào thì phải nằm trong dòng của R đó.
fn sr9_trace(d: &Dossier, arg: &BTreeMap<String, ArgumentRow>) -> Vec<Finding> {
    let mut out = Vec::new();
    for t in d.tables.iter().filter(|t| is_sr_table(t)) {
        for r in &t.rows {
            let sid = t.cell(r, "ID");
            for rid in codes_with(t.cell(r, "Trace"), "R") {
                let row = arg.get(&rid);
                let listed = row.is_some_and(|(_, _, srs, _)| srs.contains(sid));
                if !listed {
                    let add = match row {
                        Some((at_, ar, _, _)) => format!(
                            "add {sid} to the System requirements cell of the {rid} row ({})",
                            at(at_, ar)
                        ),
                        None => format!("add an {rid} row listing {sid} to the Argument table"),
                    };
                    out.push(with_fix(
                        finding(
                            "SR-9",
                            t,
                            r,
                            Level::Red,
                            format!("{sid} traces to {rid} but the Argument row of {rid} lacks {sid}"),
                        ),
                        format!(
                            "{add}, or remove {rid} from the Trace of {sid} ({}) if the trace is wrong",
                            at(t, r)
                        ),
                    ));
                }
            }
        }
    }
    out
}

/// K có kết quả kiểm lại sai ("Sai:" trong cột Verified by) làm đỏ mọi R
/// dùng nó, và phải có dòng trong Unknowns.
pub fn sr10(d: &Dossier) -> Vec<Finding> {
    let unknown = d.unknown_codes();
    let mut out = Vec::new();
    let users: BTreeMap<String, Vec<String>> = {
        let mut m: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for t in d.tables_with(ARG_COLS) {
            for r in &t.rows {
                for k in codes_with(t.cell(r, "Domain knowledge"), "K") {
                    m.entry(k)
                        .or_default()
                        .push(t.cell(r, "Requirement").to_string());
                }
            }
        }
        m
    };
    for t in d.tables_with(&["ID", "Verified by, date", "Re-verification"]) {
        for r in &t.rows {
            let kid = t.cell(r, "ID");
            if !t.cell(r, "Verified by, date").contains("Sai:") {
                continue;
            }
            let in_unknown = unknown.contains(kid);
            if !in_unknown {
                out.push(finding(
                    "SR-10",
                    t,
                    r,
                    Level::Red,
                    format!("{kid} failed re-verification but has no row in Unknowns"),
                ));
            }
            for rid in users.get(kid).into_iter().flatten() {
                let lv = if in_unknown {
                    Level::Exempt
                } else {
                    Level::Red
                };
                out.push(finding(
                    "SR-10",
                    t,
                    r,
                    lv,
                    format!("{rid} uses {kid}, but {kid} failed re-verification"),
                ));
            }
        }
    }
    out
}

/// Mọi check của Proof 1, xếp theo mức rồi theo tệp.
pub fn run(d: &Dossier) -> Vec<Finding> {
    let mut all = Vec::new();
    all.extend(sr6(d));
    all.extend(sr9(d));
    all.extend(sr10(d));
    all.sort_by(|a, b| (a.level, &a.file, a.line).cmp(&(b.level, &b.file, b.line)));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_ho_so_tu_thu_muc() {
        let row = "| ID | X |\n|---|---|\n";
        let d = crate::testutil::dir(&[
            ("choices.md", &format!("{row}| C-1 | a |\n")),
            (
                "architecture-characteristics.md",
                &format!("{row}| AC-1 | a |\n"),
            ),
            ("problem-space/a.md", &format!("{row}| R-1 | a |\n")),
            ("problem-space/b.txt", &format!("{row}| R-9 | a |\n")),
            ("solution-space/s.md", &format!("{row}| SR-1 | a |\n")),
        ]);
        let ds = Dossier::load(&d).unwrap();
        let ids: Vec<String> = ds.defined().into_iter().collect();
        assert_eq!(ids, vec!["AC-1", "C-1", "R-1", "SR-1"]);
    }

    #[test]
    fn doc_ho_so_mot_tep() {
        let row = "| ID | X |\n|---|---|\n";
        let d = crate::testutil::dir(&[
            ("choices.md", &format!("{row}| C-1 | a |\n")),
            ("problem-space.md", &format!("{row}| R-1 | a |\n")),
            ("solution-space.md", &format!("{row}| SR-1 | a |\n")),
        ]);
        let ids: Vec<String> = Dossier::load(&d).unwrap().defined().into_iter().collect();
        assert_eq!(ids, vec!["C-1", "R-1", "SR-1"]);
        // Một tệp và thư mục cùng có (đang tách dở): đọc cả hai.
        let d = crate::testutil::dir(&[
            ("choices.md", ""),
            ("problem-space.md", &format!("{row}| R-1 | a |\n")),
            ("problem-space/k.md", &format!("{row}| K-1 | a |\n")),
            ("solution-space.md", ""),
        ]);
        let ids: Vec<String> = Dossier::load(&d).unwrap().defined().into_iter().collect();
        assert_eq!(ids, vec!["K-1", "R-1"]);
    }

    #[test]
    fn thieu_tang_thi_loi() {
        let d = crate::testutil::dir(&[("choices.md", ""), ("problem-space.md", "")]);
        let e = Dossier::load(&d).err().unwrap();
        assert!(e.to_string().contains("solution-space"));
        let d = crate::testutil::dir(&[("choices.md", ""), ("solution-space.md", "")]);
        assert!(Dossier::load(&d)
            .err()
            .unwrap()
            .to_string()
            .contains("problem-space"));
    }

    #[test]
    fn doc_ma_dung_ranh_gioi() {
        assert_eq!(
            codes("R-2; SR-2, AC-1 (C-14) CQ-3"),
            vec!["R-2", "SR-2", "AC-1", "C-14", "CQ-3"]
        );
        assert!(codes("R-2a, ABC-1, R-").is_empty());
        assert_eq!(codes("SL-2b, SL-3, SL-x, SL-2B"), vec!["SL-2b", "SL-3"]);
    }

    const CH_HEAD: &str = "| ID | Choice | Type | Rationale | `actionOption` | Tradeoffs | `Recommendation` | `agent` | `endTime` |\n|---|---|---|---|---|---|---|---|---|\n";
    const PS: &str = "| ID | Goal | Attributed to, date |\n|---|---|---|\n| G-1 | g | p |\n";

    fn levels(f: &[Finding]) -> Vec<(Level, String)> {
        f.iter().map(|x| (x.level, x.msg.clone())).collect()
    }

    #[test]
    fn sr6_bat_cot_thieu_ma_sai_va_khong_khuyen_tron() {
        let ch = format!(
            "{CH_HEAD}| C-1 | a | Goal | G-1 | x | y | z | chủ dự án | 1 |\n\
             | C-2 | a | Goal | G-9 | x | | không khuyên | chủ dự án | 1 |\n\
             | C-3 | a | Goal | lựa chọn của chủ dự án | x | y | không khuyên: vì là Goal | chủ dự án | 1 |\n"
        );
        let d = Dossier::from_texts(&[("choices.md", &ch), ("ps.md", PS)]);
        let f = levels(&sr6(&d));
        assert!(f.contains(&(Level::Red, "C-2: missing Tradeoffs".into())));
        assert!(f.contains(&(
            Level::Red,
            "C-2: Rationale points to G-9, a code that does not exist".into()
        )));
        assert!(f.contains(&(
            Level::Red,
            "C-2: \"không khuyên\" (no recommendation) lacks a reason (C-34)".into()
        )));
        assert!(f.contains(&(
            Level::Mark,
            "C-3: Rationale traces to no code (C-14)".into()
        )));
        assert!(!f.iter().any(|(_, m)| m.starts_with("C-1")));
    }

    const REQ: &str = "| ID | Requirement | Confirmed by, date |\n|---|---|---|\n| R-1 | r1 | p |\n| R-2 | r2 | p |\n";
    const SRS: &str = "| ID | Framework phải | Phenomena | Trace | Check |\n|---|---|---|---|---|\n| SR-1 | a | PH-1 | R-1 | x |\n";
    const KS: &str = "| ID | Domain knowledge | Evidence | Verified by, date | Used by R | Re-verification |\n|---|---|---|---|---|---|\n\
                      | K-1 | k | tra | đã kiểm | R-1 | khi đổi |\n\
                      | K-2 | k | tra | **chưa kiểm** | R-2 | khi đổi |\n";
    const ARG_HEAD: &str = "| Requirement | System requirements | Domain knowledge | Tình trạng |\n|---|---|---|---|\n";

    fn dossier(arg_rows: &str, unknown_codes: &str) -> Dossier {
        let arg = format!("{SRS}\n{ARG_HEAD}{arg_rows}");
        let unk = format!("| Codes | Unknown (TBD/TBR) | Answered by |\n|---|---|---|\n| {unknown_codes} | x | y |\n");
        let ks = format!("{KS}\n{unk}");
        let owned = [("req.md", REQ.to_string()), ("spec.md", arg), ("dk.md", ks)];
        let refs: Vec<(&str, &str)> = owned.iter().map(|(a, b)| (*a, b.as_str())).collect();
        Dossier::from_texts(&refs)
    }

    #[test]
    fn sr9_xanh_khi_ho_so_khop() {
        let d = dossier("| R-1 | SR-1 | K-1 | đạt |\n| R-2 | | K-2 | đạt |\n", "K-2");
        let f = levels(&sr9(&d));
        assert!(
            !f.iter().any(|(l, _)| *l == Level::Red),
            "không được có đỏ: {f:?}"
        );
        // K-2 chưa kiểm nhưng có trong Unknowns: chỉ báo.
        assert!(f.contains(&(Level::Exempt, "R-2 relies on K-2, not yet verified".into())));
    }

    #[test]
    fn sr9_do_khi_thieu_argument_va_k_chua_kiem_ngoai_unknowns() {
        let d = dossier("| R-1 | SR-1 | K-1 | đạt |\n", "");
        let f = levels(&sr9(&d));
        assert!(f.contains(&(Level::Red, "R-2 has no row in the Argument table".into())));
        let d = dossier("| R-1 | SR-1 | K-1 | đạt |\n| R-2 | | K-2 | đạt |\n", "");
        let f = levels(&sr9(&d));
        assert!(f.contains(&(Level::Red, "R-2 relies on K-2, not yet verified".into())));
    }

    #[test]
    fn sr9_do_khi_trace_lech_argument() {
        let d = dossier("| R-1 | | K-1 | đạt |\n| R-2 | | K-2 | đạt |\n", "K-2");
        let f = levels(&sr9(&d));
        assert!(f.contains(&(
            Level::Red,
            "SR-1 traces to R-1 but the Argument row of R-1 lacks SR-1".into()
        )));
    }

    #[test]
    fn sr9_do_khi_used_by_lech() {
        let d = dossier(
            "| R-1 | SR-1 | K-1, K-2 | đạt |\n| R-2 | | | đạt |\n",
            "K-2",
        );
        let f = levels(&sr9(&d));
        assert!(f
            .iter()
            .any(|(l, m)| *l == Level::Red && m.starts_with("K-2: Used by R")));
    }

    #[test]
    fn sr9_chua_dat_chi_bao_khi_co_unknowns() {
        let d = dossier(
            "| R-1 | SR-1 | K-1 | **chưa đạt:** x |\n| R-2 | | K-2 | đạt |\n",
            "K-2",
        );
        assert!(levels(&sr9(&d)).contains(&(Level::Red, "R-1 is marked not met".into())));
        let d = dossier(
            "| R-1 | SR-1 | K-1 | **chưa đạt:** x |\n| R-2 | | K-2 | đạt |\n",
            "K-2, R-1",
        );
        assert!(levels(&sr9(&d)).contains(&(Level::Exempt, "R-1 is marked not met".into())));
    }

    #[test]
    fn sr9_r_cua_lat_planned_chi_bao() {
        const SL: &str = "| ID | Slice | Requirements | Status | Trace |\n|---|---|---|---|---|\n";
        let with = |rows: &str, slices: &str| {
            let mut d = dossier(rows, "K-2");
            let s = Dossier::from_texts(&[("sl.md", &format!("{SL}{slices}"))]);
            d.tables.extend(s.tables);
            sr9(&d)
        };
        let not_met = "| R-1 | SR-1 | K-1 | đạt |\n| R-2 | | | not met: its slice comes later |\n";
        let find = |f: &[Finding], m: &str| f.iter().find(|x| x.msg == m).cloned();
        // R-2 chỉ thuộc lát planned: chưa đạt hay thiếu dòng Argument chỉ báo, và lời sửa nói
        // vì lát chưa tới lượt, không bảo tìm dòng Unknowns.
        let f = with(
            not_met,
            "| SL-1 | a | R-1 | open | C-1 |\n| SL-2 | b | R-2 | planned | C-1 |\n",
        );
        let x = find(&f, "R-2 is marked not met").unwrap();
        assert_eq!(x.level, Level::Exempt);
        let fix = x.fix.unwrap();
        assert!(fix.starts_with("none needed now: R-2 belongs only to planned slices; when its slice opens, make R-2 met"), "{fix}");
        let f = with(
            "| R-1 | SR-1 | K-1 | đạt |\n",
            "| SL-2 | b | R-2 | planned | C-1 |\n",
        );
        let x = find(&f, "R-2 has no row in the Argument table").unwrap();
        assert_eq!(x.level, Level::Exempt);
        assert!(x.fix.unwrap().contains("belongs only to planned slices"));
        // Miễn vì Unknowns thì vẫn lời sửa của Unknowns.
        let f = with(
            "| R-1 | SR-1 | K-1 | đạt |\n| R-2 | | K-2 | not met: x |\n",
            "| SL-2 | b | R-2 | planned | C-1 |\n",
        );
        let fix = find(&f, "R-2 is marked not met").unwrap().fix.unwrap();
        assert!(fix.contains("exempt by an Unknowns row"), "{fix}");
        // Lát open hay closed; R ở cả lát planned lẫn lát đã bắt đầu; R không thuộc lát nào;
        // Status viết trong backtick (SR-24 cũng đỏ); không có bảng Slices: vẫn đỏ.
        for s in [
            "| SL-2 | b | R-2 | open | C-1 |\n",
            "| SL-2 | b | R-2 | closed | C-1 |\n",
            "| SL-1 | a | R-2 | open | C-1 |\n| SL-2 | b | R-2 | planned | C-1 |\n",
            "| SL-1 | a | R-1 | planned | C-1 |\n",
            "| SL-2 | b | R-2 | `planned` | C-1 |\n",
            "",
        ] {
            let f = with(not_met, s);
            assert_eq!(
                find(&f, "R-2 is marked not met").map(|x| x.level),
                Some(Level::Red),
                "{s}"
            );
        }
    }

    #[test]
    fn sr10_k_sai() {
        let ks = KS.replace("| đã kiểm |", "| đã kiểm. Sai: 12/12/2026 |");
        let arg = format!("{SRS}\n{ARG_HEAD}| R-1 | SR-1 | K-1 | đạt |\n");
        let d = Dossier::from_texts(&[("dk.md", &ks), ("spec.md", &arg)]);
        let f = levels(&sr10(&d));
        assert!(f.contains(&(
            Level::Red,
            "K-1 failed re-verification but has no row in Unknowns".into()
        )));
        assert!(f.contains(&(
            Level::Red,
            "R-1 uses K-1, but K-1 failed re-verification".into()
        )));
    }
    #[test]
    fn mau_tieng_anh_doc_duoc() {
        // Hồ sơ dựng thẳng từ mẫu: bảng Argument và bảng SR phải được nhận ra. Đọc lúc chạy vì
        // cargo mutants chỉ chép thư mục crate; không có mẫu thì bỏ qua (job unit-tests có mẫu).
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../templates");
        let (Ok(p), Ok(s)) = (
            fs::read_to_string(dir.join("problem-space.md")),
            fs::read_to_string(dir.join("solution-space.md")),
        ) else {
            return;
        };
        let d = Dossier::from_texts(&[("p.md", &p), ("s.md", &s)]);
        let msgs: Vec<String> = sr9(&d).into_iter().map(|f| f.msg).collect();
        assert!(
            !msgs
                .iter()
                .any(|m| m.contains("has no row in the Argument table")),
            "{msgs:?}"
        );
    }

    #[test]
    fn bang_co_trace_khac_khong_phai_sr() {
        // Bảng KL cũng có ID và Trace nhưng không phải bảng SR: không xét trace SR.
        let d = Dossier::from_texts(&[(
            "s.md",
            "| ID | Known limitation | Affects | Trace |\n|---|---|---|---|\n| KL-1 | a | | R-2 |\n\n\
             | Requirement | System requirements | Domain knowledge | Status |\n|---|---|---|---|\n\
             | R-2 | | | met |\n",
        )]);
        assert!(!sr9(&d).iter().any(|f| f.msg.contains("traces to")));
    }

    #[test]
    fn cot_tieng_anh() {
        let d = Dossier::from_texts(&[(
            "s.md",
            "| ID | System requirement | Trace |\n|---|---|---|\n| SR-1 | a | R-2 |\n\n\
             | Requirement | System requirements | Domain knowledge | Status |\n|---|---|---|---|\n\
             | R-1 | SR-1 | | not met: x |\n| R-2 | | | met |\n",
        )]);
        let msgs: Vec<String> = sr9(&d).into_iter().map(|f| f.msg).collect();
        assert!(
            msgs.iter()
                .any(|m| m == "SR-1 traces to R-2 but the Argument row of R-2 lacks SR-1"),
            "{msgs:?}"
        );
        assert!(
            msgs.iter().any(|m| m == "R-1 is marked not met"),
            "{msgs:?}"
        );
    }

    fn fixes(v: &[Finding]) -> Vec<String> {
        v.iter().filter_map(|f| f.fix.clone()).collect()
    }

    #[test]
    fn sr43_fix_sr6() {
        let d = Dossier::from_texts(&[(
            "choices.md",
            "| ID | Type | Rationale | Tradeoffs | `Recommendation` |\n|---|---|---|---|---|\n| C-1 | ④ |  | x | không khuyên |\n| C-2 | ④ | C-9 | x | A |\n",
        )]);
        assert_eq!(
            fixes(&sr6(&d)),
            [
                "fill the Rationale cell of the C-1 row (choices.md:3)",
                "write the reason after a colon in the `Recommendation` cell of the C-1 row (choices.md:3), as \"không khuyên: <reason>\"",
                "replace C-9 in the Rationale cell of the C-2 row (choices.md:4) with an existing code, or add a row with ID C-9 if it is missing",
            ]
        );
    }

    #[test]
    fn sr43_fix_sr9() {
        let d = Dossier::from_texts(&[
            (
                "r.md",
                "| ID | Requirement | Confirmed by, date |\n|---|---|---|\n| R-1 | a | owner |\n| R-2 | b | owner |\n| R-3 | c | owner |\n",
            ),
            (
                "k.md",
                "| ID | Verified by, date | Used by R | Re-verification |\n|---|---|---|---|\n| K-1 | chưa kiểm | R-9 |  |\n",
            ),
            (
                "s.md",
                "| ID | System requirement | Trace |\n|---|---|---|\n| SR-1 | x | R-2 |\n",
            ),
            (
                "a.md",
                "| Requirement | System requirements | Domain knowledge | Status |\n|---|---|---|---|\n| R-1 | SR-1, SR-7 | K-1, K-5 | not met |\n| R-2 |  |  | met |\n",
            ),
            (
                "u.md",
                "| Unknown (TBD/TBR) | Codes | Quadrant | Why this quadrant | Answered by |\n|---|---|---|---|---|\n| x | R-3 | ② | y | agent |\n",
            ),
        ]);
        assert_eq!(
            fixes(&sr9(&d)),
            [
                "none needed now (exempt by an Unknowns row); when it is answered, add an R-3 row to the Argument table (a.md) listing its system requirements and domain knowledge",
                "fill the Re-verification cell of the K-1 row (k.md:3): when and how to check K-1 again",
                "verify K-1 and write who and when in the Verified by, date cell of the K-1 row (k.md:3), or add K-1 to the Codes cell of an Unknowns row while it is pending",
                "remove K-5 from the Domain knowledge cell of the R-1 row (a.md:3), or add a K-5 row to the domain knowledge table",
                "set the Used by R cell of the K-1 row (k.md:3) to R-1, or change the Domain knowledge cells of the Argument table if the Argument is wrong",
                "add SR-1 to the System requirements cell of the R-2 row (a.md:4), or remove R-2 from the Trace of SR-1 (s.md:3) if the trace is wrong",
                "remove SR-7 from the System requirements cell of the R-1 row (a.md:3), or add an SR-7 row to the system requirements table",
                "make R-1 met (verify its domain knowledge, add the missing system requirements), then change the status cell of its Argument row (a.md:3); or add R-1 to the Codes cell of an Unknowns row while it is pending",
            ]
        );
        let d = Dossier::from_texts(&[
            (
                "r.md",
                "| ID | Requirement | Confirmed by, date |\n|---|---|---|\n| R-1 | a | owner |\n",
            ),
            (
                "k.md",
                "| ID | Verified by, date | Used by R | Re-verification |\n|---|---|---|---|\n| K-2 | an | R-1 | x |\n",
            ),
            (
                "s.md",
                "| ID | System requirement | Trace |\n|---|---|---|\n| SR-1 | x | R-1 |\n",
            ),
        ]);
        assert_eq!(
            fixes(&sr9(&d)),
            [
                "add an Argument table (Requirement, System requirements, Domain knowledge) to the Specification with an R-1 row",
                "set the Used by R cell of the K-2 row (k.md:3) to nothing (no Argument row uses K-2), or change the Domain knowledge cells of the Argument table if the Argument is wrong",
                "add an R-1 row listing SR-1 to the Argument table, or remove R-1 from the Trace of SR-1 (s.md:3) if the trace is wrong",
            ]
        );
    }
}
