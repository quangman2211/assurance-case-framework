//! `acf import report` (SR-61): bước nhập của lộ trình phủ hết (C-147) bắt đầu bằng việc
//! biết hồ sơ cũ đã có gì và chuyển được sang đâu. Lệnh đọc các tệp Markdown của một thư mục
//! hồ sơ cũ, đếm các dòng bảng mà ô đầu là một mã (`BR-12`, `UC-3`…) theo loại mã, và nói
//! mỗi loại sang chỗ nào trong hồ sơ mới theo `PLACES`. Chỉ đọc.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Loại mã của hồ sơ theo framework cũ (`cong-thuc-phan-mem`) → chỗ trong hồ sơ mới. Tiền
/// tố trùng chưa chắc cùng nghĩa: `AS` cũ là giả định, `AS` mới là Assessment; `CO` cũ là
/// ràng buộc khách đặt, `CO` mới là Design constraint. Loại thành luật hay lựa chọn của chủ
/// dự án (ô ④) thì chưa có chỗ cho tới khi chủ dự án chọn (Unknowns, KL-53).
const PLACES: &[(&str, &str)] = &[
    ("G", "Goals (G)"),
    ("OQ", "Unknowns"),
    ("AS", "Unknowns (an assumption, with when to reopen it)"),
    (
        "HY",
        "Unknowns, quadrant ①: measure it, then Domain knowledge (K)",
    ),
    ("KS", "Domain knowledge (K), Evidence column"),
    ("EV", "Phenomena (PH)"),
    ("PP", "Assessments (AS)"),
    ("UC", "Motivating scenarios (MS)"),
    ("ES", "Competency questions (CQ)"),
    ("SD", "Subdomains (SD)"),
    ("TD", "Known limitations (KL)"),
    ("ACH", "Architecture characteristics (AC)"),
    (
        "QS",
        "Architecture characteristics (AC): Threshold and Fitness function",
    ),
    (
        "KB",
        "Architecture characteristics (AC): Threshold and Fitness function",
    ),
    ("BC", "Bounded contexts (BC)"),
    ("ADR", "Decisions (D)"),
    ("CN", "Decisions (D)"),
    ("QD", "Decisions (D)"),
    ("TS", "Decisions (D)"),
    ("TK", "not carried over: a working list of ideas"),
    ("BR", OWNER),
    ("GR", OWNER),
    ("DE", OWNER),
    ("AT", OWNER),
    ("CO", OWNER),
    ("KC", OWNER),
];

/// Chỗ của loại cũ mà chủ dự án chưa chọn (ô ④).
const OWNER: &str = "owner decides (quadrant ④, Unknowns)";

/// Chỗ trong hồ sơ mới của một loại cũ; loại không có trong `PLACES` thì `no place yet`.
pub fn place(kind: &str) -> &'static str {
    PLACES
        .iter()
        .find(|(k, _)| *k == kind)
        .map_or("no place yet", |(_, p)| p)
}

/// Loại mã của ô đầu một dòng bảng Markdown: `| BR-12 | …` → `BR`. Dòng không phải dòng
/// bảng, hay ô đầu không đúng dạng `<1–5 chữ hoa>-<số>`, thì `None`.
pub fn row_kind(line: &str) -> Option<&str> {
    let cell = line
        .trim_start()
        .strip_prefix('|')?
        .split('|')
        .next()?
        .trim();
    let (kind, num) = cell.split_once('-')?;
    let ok_kind = (1..=5).contains(&kind.len()) && kind.chars().all(|c| c.is_ascii_uppercase());
    let ok_num = !num.is_empty() && num.chars().all(|c| c.is_ascii_digit());
    (ok_kind && ok_num).then_some(kind)
}

/// Báo cáo từ các tệp (đường dẫn, nội dung): mỗi loại một dòng
/// `<loại><tab><n> rows<tab><k> files<tab><chỗ>` (`place`), xếp số dòng giảm dần rồi theo
/// tên; dòng cuối là tổng.
pub fn report(files: &[(String, String)]) -> Vec<String> {
    let mut rows: BTreeMap<&str, (usize, BTreeSet<&str>)> = BTreeMap::new();
    for (path, text) in files {
        for kind in text.lines().filter_map(row_kind) {
            let e = rows.entry(kind).or_default();
            e.0 += 1;
            e.1.insert(path.as_str());
        }
    }
    let mut list: Vec<_> = rows.iter().collect();
    list.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then(a.0.cmp(b.0)));
    let mut out: Vec<String> = list
        .iter()
        .map(|(k, (n, f))| format!("{k}	{n} rows	{} files	{}", f.len(), place(k)))
        .collect();
    let total: usize = rows.values().map(|(n, _)| n).sum();
    let owner = rows.keys().filter(|k| place(k) == OWNER).count();
    let unplaced = rows.keys().filter(|k| place(k) == "no place yet").count();
    out.push(format!(
        "{total} rows of {} kinds; {owner} kinds wait for the owner, {unplaced} have no place yet (C-147)",
        rows.len()
    ));
    out
}

/// Các tệp `.md` dưới `dir`, đường dẫn tương đối với dấu `/`, bỏ thư mục ẩn và `node_modules`.
fn markdown(dir: &Path, base: &Path, out: &mut Vec<(String, String)>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = read.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.starts_with('.') || name == "node_modules" {
            continue;
        }
        if p.is_dir() {
            markdown(&p, base, out);
        } else if name.ends_with(".md") {
            if let Ok(text) = std::fs::read_to_string(&p) {
                let rel = p.strip_prefix(base).unwrap_or(&p);
                out.push((rel.to_string_lossy().replace('\\', "/"), text));
            }
        }
    }
}

/// `acf import report <dir>`: mã 0; thư mục không có thì mã 2.
pub fn report_at(dir: &Path) -> (String, u8) {
    if !dir.is_dir() {
        return (
            format!("acf import report: {} is not a folder\n", dir.display()),
            2,
        );
    }
    let mut files = Vec::new();
    markdown(dir, dir, &mut files);
    let mut s = report(&files).join("\n");
    s.push('\n');
    (s, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sr61_dem_dong_theo_loai() {
        assert_eq!(row_kind("| BR-12 | x |"), Some("BR"));
        assert_eq!(row_kind("  |UC-3|"), Some("UC"));
        assert_eq!(row_kind("| ID | x |"), None);
        assert_eq!(row_kind("| BR-x | x |"), None);
        assert_eq!(row_kind("| BR- | x |"), None);
        assert_eq!(row_kind("| br-1 | x |"), None);
        assert_eq!(row_kind("| ABCDEF-1 | x |"), None);
        assert_eq!(row_kind("| -1 | x |"), None);
        assert_eq!(row_kind("BR-1 text"), None);
        let files = [
            (
                "a.md".to_string(),
                "| BR-1 | a |\n| BR-2 | b |\n| R-1 | c |\nBR-3\n".to_string(),
            ),
            (
                "b/c.md".to_string(),
                "| BR-4 | d |\n| UC-1 | e |\n".to_string(),
            ),
        ];
        assert_eq!(
            report(&files),
            [
                "BR\t3 rows\t2 files\towner decides (quadrant ④, Unknowns)",
                "R\t1 rows\t1 files\tno place yet",
                "UC\t1 rows\t1 files\tMotivating scenarios (MS)",
                "5 rows of 3 kinds; 1 kinds wait for the owner, 1 have no place yet (C-147)",
            ]
        );
    }

    #[test]
    fn sr61_cho_trong_ho_so_moi() {
        // Tiền tố trùng mà khác nghĩa: AS cũ là giả định, CO cũ là ràng buộc của khách.
        assert_eq!(
            place("AS"),
            "Unknowns (an assumption, with when to reopen it)"
        );
        assert_eq!(place("CO"), OWNER);
        assert_eq!(place("ACH"), "Architecture characteristics (AC)");
        assert_eq!(place("XYZ"), "no place yet");
        // Mỗi loại một dòng.
        let mut kinds: Vec<_> = PLACES.iter().map(|(k, _)| k).collect();
        kinds.sort();
        kinds.dedup();
        assert_eq!(kinds.len(), PLACES.len());
    }

    #[test]
    fn sr61_doc_thu_muc() {
        let d = crate::testutil::dir(&[
            ("docs/a.md", "| BR-1 | a |\n"),
            ("docs/.git/x.md", "| BR-2 | a |\n"),
            ("node_modules/y.md", "| BR-3 | a |\n"),
            ("z.txt", "| BR-4 | a |\n"),
        ]);
        let (out, code) = report_at(&d);
        assert_eq!(code, 0);
        assert_eq!(
            out,
            "BR	1 rows	1 files	owner decides (quadrant ④, Unknowns)
1 rows of 1 kinds; 1 kinds wait for the owner, 0 have no place yet (C-147)
"
        );
        assert_eq!(report_at(&d.join("nowhere")).1, 2);
    }
}
