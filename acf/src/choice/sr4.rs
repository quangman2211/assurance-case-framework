//! Một thay đổi đổi mục được bảo vệ phải trỏ về một dòng `choices.md` đủ trường, bằng
//! dòng `Choice: C-n` trong commit. So bản ở nhánh gốc với bản hiện tại theo mục, không
//! theo tệp: Assessment và lớp giữ của `acf/` được miễn.
//!
//! SR-21 (C-52, ranh giới ② và ④): một SR thêm, đổi hay bỏ mà dòng SR không trỏ về một
//! lựa chọn C nào và không commit nào có dòng `Choice:` thì báo (không chặn), để chủ dự án
//! thấy lời hứa ở cửa đổi mà không có lựa chọn của mình đứng sau.

use crate::assurance_case::proof1::{codes, Finding, Level};
use crate::table;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const SPEC: &str = "solution-space/specification.md";

/// Các dòng SR của Specification: mã → cả dòng.
pub fn sr_rows(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for t in table::parse(Path::new(SPEC), text) {
        for r in &t.rows {
            let id = r.cells.first().map(|c| c.trim()).unwrap_or("");
            if id.starts_with("SR-") && codes(id) == [id] {
                out.insert(id.to_string(), r.cells.join(" | "));
            }
        }
    }
    out
}

/// Các SR đổi giữa hai bản mà dòng SR (bản mới, hoặc bản cũ nếu đã bỏ) không có mã C.
pub fn spec_without_choice(before: &str, after: &str) -> Vec<String> {
    let (a, b) = (sr_rows(before), sr_rows(after));
    let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    keys.into_iter()
        .filter(|k| a.get(*k) != b.get(*k))
        .filter(|k| {
            let row = b.get(*k).or(a.get(*k)).map(String::as_str).unwrap_or("");
            !codes(row).iter().any(|c| c.starts_with("C-"))
        })
        .map(|k| k.to_string())
        .collect()
}

/// SR-71 (C-154): các SR có ở bản cũ mà bản mới bỏ, hay đổi chữ ô thứ hai (nội dung
/// luật), kèm dòng ở bản mới (1 nếu đã bỏ). Thêm SR hay đổi cột khác không tính; dời dòng
/// mà giữ chữ cũng không, vì so theo mã.
pub fn sr_text_changes(before: &str, after: &str) -> Vec<(String, usize)> {
    // Mọi dòng mang mã SR, kể cả dòng trùng mã: một dòng chép lại chữ cũ không che được
    // dòng đã đổi chữ.
    let rows = |text: &str| {
        let mut m: BTreeMap<String, Vec<(String, usize)>> = BTreeMap::new();
        for t in table::parse(Path::new(SPEC), text) {
            for r in &t.rows {
                let id = r.cells.first().map(|c| c.trim()).unwrap_or("");
                if id.starts_with("SR-") && codes(id) == [id] {
                    let body = r.cells.get(1).map(|c| c.trim().to_string());
                    m.entry(id.to_string())
                        .or_default()
                        .push((body.unwrap_or_default(), r.line));
                }
            }
        }
        m
    };
    // Hai cách đọc comment, đỏ khi một trong hai thấy đổi: cách hẹp (`strip_comments`,
    // theo GFM) bắt cặp `<!--` gieo sẵn mà trang hiện thành chữ; cách rộng (mọi `<!--` mở
    // comment) bắt luật dời vào một comment mà cách hẹp không nhận ra. Không đổi gì thì
    // cả hai cách đều thấy như cũ.
    let mut out: Vec<(String, usize)> = Vec::new();
    for strip in [no_comments, every_comment] {
        let (a, b) = (rows(&strip(before)), rows(&strip(after)));
        for x in changes(a, b) {
            if !out.contains(&x) {
                out.push(x);
            }
        }
    }
    out
}

/// Các SR có ở `a` mà `b` bỏ hay đổi chữ (xem `sr_text_changes`).
fn changes(
    a: BTreeMap<String, Vec<(String, usize)>>,
    b: BTreeMap<String, Vec<(String, usize)>>,
) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for (id, old) in a {
        let new = b.get(&id).cloned().unwrap_or_default();
        // Chữ mới nào không có ở bản cũ là dòng đổi chữ (đỏ ở dòng ấy). Không dòng nào đổi
        // mà chữ cũ nào đó không còn thì là dòng bị bỏ (đỏ ở dòng 1).
        let changed: Vec<usize> = new
            .iter()
            .filter(|(t, _)| !old.iter().any(|(o, _)| o == t))
            .map(|(_, line)| *line)
            .collect();
        if changed.is_empty() && old.iter().any(|(o, _)| !new.iter().any(|(t, _)| t == o)) {
            out.push((id.clone(), 1));
        }
        out.extend(changed.into_iter().map(|line| (id.clone(), line)));
    }
    out
}

/// Bỏ phần nằm trong `<!-- -->`, giữ số dòng: luật chỉ còn trong comment là đã bỏ.
fn no_comments(text: &str) -> String {
    strip_comments(text).0
}

/// Cách đọc rộng: mọi `<!--` mở comment tới `-->` đầu tiên, kể cả trong code hay đoạn văn;
/// giữ số dòng.
fn every_comment(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find("<!--") {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let end = tail.find("-->").map_or(tail.len(), |j| j + 3);
        out.extend(tail[..end].chars().filter(|c| *c == '\n'));
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

/// Dòng có `<!--` không bao giờ đóng, nếu có: cả phần sau nó bị che khỏi SR-71.
pub fn unclosed_comment(text: &str) -> Option<usize> {
    strip_comments(text).1
}

/// Dấu mở hay đóng code fence: tối đa ba dấu cách, rồi ba dấu `` ` `` hay `~` trở lên.
fn fence_mark(line: &str) -> Option<(char, usize, &str)> {
    let t = line.trim_start_matches(' ');
    if line.len() - t.len() > 3 {
        return None;
    }
    let c = t.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let n = t.chars().take_while(|x| *x == c).count();
    (n >= 3).then(|| (c, n, &t[n..]))
}

/// Chỗ kết thúc của cặp backtick mở ở đầu `s` (một chuỗi `` ` `` dài k, đóng bằng chuỗi
/// dài đúng k trên cùng dòng), nếu có.
fn code_span_end(s: &str) -> Option<usize> {
    let k = s.chars().take_while(|c| *c == '`').count();
    let b = s.as_bytes();
    let mut j = k;
    while j < b.len() {
        if b[j] == b'`' {
            let run = b[j..].iter().take_while(|c| **c == b'`').count();
            if run == k {
                return Some(j + k);
            }
            j += run;
        } else {
            j += 1;
        }
    }
    None
}

/// Comment inline (giữa dòng) hợp lệ thì trang không hiện: đóng trên cùng dòng, chữ bên
/// trong không bắt đầu bằng `>` hay `->`, không có `--` và không tận cùng bằng `-` (GFM),
/// và không có `|` (ô bảng tách trước, comment không trùm qua hai ô). Trả độ dài cả comment.
fn inline_comment(s: &str) -> Option<usize> {
    let body = &s[4..];
    let j = body.find("-->")?;
    let inner = &body[..j];
    let bad = inner.starts_with('>')
        || inner.starts_with("->")
        || inner.contains("--")
        || inner.ends_with('-')
        || inner.contains('|');
    (!bad).then_some(4 + j + 3)
}

/// Bỏ comment, giữ số dòng, theo cách GFM hiển thị:
/// - `<!--` ở cột đầu, ngoài code fence, mở khối comment tới dòng có `-->` (chữ sau `-->`
///   trên dòng ấy vẫn hiện);
/// - `<!--` ở chỗ khác chỉ là comment khi đóng trên cùng dòng (`inline_comment`), không thì
///   là chữ; `\<!--` là chữ;
/// - dòng thụt từ bốn dấu cách hay tab, và `<!--` trong cặp backtick trên cùng dòng, là chữ.
///
/// Chỗ nào không chắc thì giữ chữ: giữ thừa chỉ làm SR-71 so nhiều hơn, không che dòng SR.
/// Trả kèm dòng của khối comment không đóng.
fn strip_comments(text: &str) -> (String, Option<usize>) {
    let mut out = String::new();
    let mut open: Option<usize> = None;
    let mut fence: Option<(char, usize)> = None;
    for (n, line) in text.split_inclusive('\n').enumerate() {
        if open.is_some() {
            match line.find("-->") {
                Some(j) => {
                    open = None;
                    out.push_str(&line[j + 3..]);
                }
                None => out.extend(line.chars().filter(|c| *c == '\n')),
            }
            continue;
        }
        if let Some((c, k)) = fence {
            if fence_mark(line).is_some_and(|(d, m, r)| d == c && m >= k && r.trim().is_empty()) {
                fence = None;
            }
            out.push_str(line);
            continue;
        }
        if let Some((c, k, r)) = fence_mark(line) {
            if c == '~' || !r.contains('`') {
                fence = Some((c, k));
                out.push_str(line);
                continue;
            }
        }
        if line.starts_with("<!--") {
            // `<!-->` và `<!--->` đóng ngay trên dòng mở, như HTML.
            match line.find("-->") {
                Some(j) => out.push_str(&line[j + 3..]),
                None => {
                    open = Some(n + 1);
                    out.extend(line.chars().filter(|c| *c == '\n'));
                }
            }
            continue;
        }
        if line.starts_with("    ") || line.starts_with('\t') {
            out.push_str(line);
            continue;
        }
        let mut rest = line;
        loop {
            // Backtick đứng trước `<!--` mở cặp code span; `<!--` trong span là chữ.
            let cm = rest.find("<!--");
            if let Some(t) = rest[..cm.unwrap_or(rest.len())].find('`') {
                let len = code_span_end(&rest[t..])
                    .unwrap_or_else(|| rest[t..].chars().take_while(|c| *c == '`').count());
                out.push_str(&rest[..t + len]);
                rest = &rest[t + len..];
                continue;
            }
            let Some(c) = cm else {
                out.push_str(rest);
                break;
            };
            let escaped = rest[..c].chars().rev().take_while(|x| *x == '\\').count() % 2 == 1;
            match inline_comment(&rest[c..]).filter(|_| !escaped) {
                Some(len) => {
                    out.push_str(&rest[..c]);
                    rest = &rest[c + len..];
                }
                None => {
                    out.push_str(&rest[..c + 4]);
                    rest = &rest[c + 4..];
                }
            }
        }
    }
    (out, open)
}

/// Cả dòng của mã C trong `choices.md`, nếu có.
pub fn choice_row(choices: &str, c: &str) -> Option<String> {
    table::parse(Path::new("choices.md"), choices)
        .into_iter()
        .flat_map(|t| t.rows)
        .find(|r| r.cells.first().map(|x| x.trim()) == Some(c))
        .map(|r| r.cells.join(" | "))
}

/// Lỗi của một dòng C dùng làm căn cứ: thiếu `actionOption`, Tradeoffs,
/// `Recommendation`, `endTime`, hoặc `agent` không phải chủ dự án.
pub fn choice_problems(choices: &str, c: &str) -> Vec<String> {
    for t in table::parse(Path::new("choices.md"), choices) {
        for r in &t.rows {
            if r.cells.first().map(|x| x.trim()) != Some(c) {
                continue;
            }
            let mut p = Vec::new();
            for col in [
                "`actionOption`",
                "Tradeoffs",
                "`Recommendation`",
                "`endTime`",
            ] {
                if t.cell(r, col).trim().is_empty() {
                    p.push(format!("{c} lacks {col}"));
                }
            }
            let agent = t.cell(r, "`agent`");
            if !agent.contains("chủ dự án") && !agent.contains("owner") {
                p.push(format!("{c}: `agent` is not the owner"));
            }
            return p;
        }
    }
    vec![format!("{c} is not in choices.md")]
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Mã dạng `SD-1`, `SL-2b`: chữ hoa, gạch, số, có thể kèm một chữ thường.
fn is_id(s: &str) -> bool {
    let Some((p, n)) = s.split_once('-') else {
        return false;
    };
    let digits = n.trim_end_matches(|c: char| c.is_ascii_lowercase());
    !p.is_empty()
        && p.chars().all(|c| c.is_ascii_uppercase())
        && !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit())
        && n.len() - digits.len() <= 1
}

/// Loại của mỗi subdomain và thứ tự của mỗi lát. Thêm hay bỏ một lát là đổi khoá.
pub fn decision_items(path: &str, text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for t in table::parse(Path::new(path), text) {
        let kind = if t.col("Type (core, supporting, generic)").is_some() {
            ("subdomain", "Type (core, supporting, generic)")
        } else if t.col("Slice").is_some() && t.col("Order").is_some() {
            ("slice", "Order")
        } else {
            continue;
        };
        for r in &t.rows {
            let id = t.cell(r, "ID").trim();
            if is_id(id) {
                out.insert(
                    format!("{} {id}", kind.0),
                    t.cell(r, kind.1).trim().to_string(),
                );
            }
        }
    }
    out
}

/// Lát đã bắt đầu (`open`, `closed`) mà bản sau đưa về `planned`: R của lát `planned` chưa
/// đạt thì Proof 1 chỉ báo (SR-9), nên đưa lát về `planned` là việc ở cổng, cần lời chốt.
pub fn slices_moved_back(path: &str, before: &str, after: &str) -> Vec<String> {
    slice_moves(&[(path, before)], &[(path, after)])
        .into_iter()
        .map(|(_, m)| m)
        .collect()
}

/// Dòng lát của mọi tệp: (tệp, mã, trạng thái, các R).
fn slice_rows(files: &[(&str, &str)]) -> Vec<(String, String, String, BTreeSet<String>)> {
    files
        .iter()
        .flat_map(|(path, text)| {
            table::parse(Path::new(path), text)
                .into_iter()
                .filter(|t| t.has_header(&["ID", "Slice", "Requirements", "Status", "Trace"]))
                .flat_map(|t| {
                    t.rows
                        .iter()
                        .map(|r| {
                            (
                                path.to_string(),
                                t.cell(r, "ID").trim().to_string(),
                                t.cell(r, "Status").trim().to_string(),
                                crate::assurance_case::proof1::codes(t.cell(r, "Requirements"))
                                    .into_iter()
                                    .filter(|c| c.starts_with("R-"))
                                    .collect(),
                            )
                        })
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Thay đổi lát làm Proof 1 bỏ qua một R, xét gộp mọi tệp của hồ sơ (bảng Slices dời tệp, lát
/// đổi mã hay bị bỏ vẫn thấy): lát đã bắt đầu (`open`, `closed`) mà nay cùng mã thành
/// `planned`; R của một lát đã bắt đầu mà nay không còn nằm trong lát đã bắt đầu nào (sang lát
/// `planned`, lát đổi mã thành `planned`, hay không còn lát nào). (tệp của dòng cũ, lời).
pub fn slice_moves(before: &[(&str, &str)], after: &[(&str, &str)]) -> Vec<(String, String)> {
    let (a, b) = (slice_rows(before), slice_rows(after));
    let started_now: BTreeSet<&String> = b
        .iter()
        .filter(|(_, _, s, _)| s != "planned")
        .flat_map(|(_, _, _, rs)| rs)
        .collect();
    let mut out = Vec::new();
    for (file, id, s, rs) in a.iter().filter(|(_, _, s, _)| s != "planned") {
        let back = b.iter().any(|(_, i, n, _)| i == id && n == "planned");
        if back {
            let list: Vec<&str> = rs.iter().map(String::as_str).collect();
            out.push((
                file.clone(),
                format!(
                    "slice {id} ({}) moved back from {s} to planned",
                    list.join(", ")
                ),
            ));
            continue;
        }
        for r in rs.iter().filter(|r| !started_now.contains(r)) {
            out.push((file.clone(), format!("{r} left slice {id} ({s})")));
        }
    }
    out
}

/// Các mục quyết định đã đổi giữa hai bản của một tệp.
pub fn decisions_changed(path: &str, before: &str, after: &str) -> Vec<String> {
    let (a, b) = (decision_items(path, before), decision_items(path, after));
    let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    keys.into_iter()
        .filter(|k| a.get(*k) != b.get(*k))
        .map(|k| k.to_string())
        .collect()
}

/// Với `--base`: dòng SR của Specification `spec` đổi từ merge-base `mb` mà không trỏ
/// về lựa chọn C nào thì chỉ báo. Gọi khi không commit nào có dòng `Choice: C-n`.
pub fn sr21_base(spec: &str, before: &str, after: &str) -> Vec<Finding> {
    spec_without_choice(before, after)
        .into_iter()
        .map(|id| Finding {
            sr: "SR-21",
            file: PathBuf::from(spec),
            line: 1,
            level: Level::Mark,
            msg: format!(
                "{id} changed without pointing to any C choice: a change to the promise at the door is quadrant ④ (C-52)"
            ),
            fix: None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CH: &str = "| ID | Choice | `actionOption` | Tradeoffs | `Recommendation` | `agent` | `endTime` |\n|---|---|---|---|---|---|---|\n| C-1 | x | a; b | t | a | chủ dự án | 11/12/2026 |\n";

    const REQ: &str =
        "| ID | Requirement | Confirmed by, date |\n|---|---|---|\n| R-1 | a | x |\n\n\
                       | ID | Influencer | Judgment |\n|---|---|---|\n| AS-1 | b | c |\n\n\
                       | prefLabel | altLabel | definition |\n|---|---|---|\n| owner | chủ | d |\n";

    #[test]
    fn lat_ve_planned_can_choice() {
        const H: &str = "| ID | Slice | Requirements | Competency questions | Order | Status | Trace |\n|---|---|---|---|---|---|---|\n";
        let t = |a: &str, b: &str| {
            format!(
                "{H}| SL-1 | a | R-1 | | 1 | {a} | C-1 |\n| SL-2 | b | R-2 | | 2 | {b} | C-1 |\n"
            )
        };
        let f = |x: &str, y: &str| slices_moved_back("s.md", x, y);
        assert_eq!(
            f(&t("open", "closed"), &t("planned", "planned")),
            [
                "slice SL-1 (R-1) moved back from open to planned",
                "slice SL-2 (R-2) moved back from closed to planned"
            ]
        );
        // Mở lát, đóng lát, giữ nguyên, hay lát mới: không cần lời chốt ở đây.
        assert!(f(&t("planned", "open"), &t("open", "closed")).is_empty());
        assert!(f(&t("planned", "planned"), &t("planned", "planned")).is_empty());
        assert!(f(H, &t("planned", "planned")).is_empty());
        // Bỏ hẳn lát đã bắt đầu: R của nó không còn ở lát nào.
        assert_eq!(
            f(&t("open", "open"), ""),
            ["R-1 left slice SL-1 (open)", "R-2 left slice SL-2 (open)"]
        );
        // Đổi mã lát rồi để planned: R không còn ở lát đã bắt đầu nào.
        let one = |id: &str, s: &str| format!("{H}| {id} | a | R-1 | | 1 | {s} | C-1 |\n");
        assert_eq!(
            f(&one("SL-1", "open"), &one("SL-7", "planned")),
            ["R-1 left slice SL-1 (open)"]
        );
        // R sang một lát đã bắt đầu khác: vẫn được Proof 1 xét, không cần lời chốt ở đây.
        assert!(f(&one("SL-1", "open"), &one("SL-7", "open")).is_empty());
        // Bảng dời sang tệp khác, cùng lúc lùi lát: vẫn thấy.
        assert_eq!(
            slice_moves(
                &[("a.md", &one("SL-1", "open"))],
                &[("a.md", ""), ("b.md", &one("SL-1", "planned"))]
            ),
            [(
                "a.md".to_string(),
                "slice SL-1 (R-1) moved back from open to planned".to_string()
            )]
        );
        // R rời lát open (sang lát planned, hay đổi mã): cần lời chốt; lát planned thì không.
        let u = |a: &str, b: &str| {
            format!("{H}| SL-1 | a | {a} | | 1 | open | C-1 |\n| SL-2 | b | {b} | | 2 | planned | C-1 |\n")
        };
        assert_eq!(
            f(&u("R-1, R-5", "R-2"), &u("R-1", "R-2, R-5")),
            ["R-5 left slice SL-1 (open)"]
        );
        assert_eq!(
            f(&u("R-5", "R-2"), &u("R-5x", "R-2")),
            ["R-5 left slice SL-1 (open)"]
        );
        assert!(f(&u("R-1", "R-2, R-5"), &u("R-1, R-5", "R-2")).is_empty());
    }

    #[test]
    fn bo_comment() {
        let s = |t: &str| super::strip_comments(t);
        // Comment inline: đóng trên cùng dòng thì bỏ; backtick bọc thì giữ.
        let kept = "`a`` <!-- x` y -->z\n";
        assert_eq!(s(kept), (kept.into(), None));
        let kept = "`a`` <!-- `b` -->\n";
        assert_eq!(s(kept), (kept.into(), None));
        let kept = "`a``` <!-- x -->` \n";
        assert_eq!(s(kept), (kept.into(), None));
        assert_eq!(s("`a` <!--`b`-->c\n").0, "`a` c\n");
        assert_eq!(s("a <!-- b --> c <!--d-->e <!--- f -->g\n").0, "a  c e g\n");
        // Chữ bên trong sai dạng, có `|`, không đóng, hay `<!--` bị escape: là chữ.
        for kept in [
            "x<!-->y<!--->z\n",
            "a <!-- b -- c --> d\n",
            "a <!--> b --> d\n",
            "a <!---> b --> d\n",
            "a <!-- b---> d\n",
            "| x <!-- | y --> |\n",
            "p <!-- x\ny -->\n",
            "a \\<!-- b --> d\n",
            "    <!--\nb\n",
            "\ta <!-- x --> b\n",
            "    a <!-- x --> b\n",
            " <!--\n",
        ] {
            assert_eq!(s(kept), (kept.into(), None), "{kept:?}");
        }
        assert_eq!(s("a \\\\<!-- b --> d\n").0, "a \\\\ d\n");
        // Khối comment: `<!--` ở cột đầu, tới dòng có `-->`; chữ sau `-->` vẫn hiện.
        assert_eq!(s("<!-- a -->b\n").0, "b\n");
        assert_eq!(s("<!-->y\n<!--->z\n").0, "y\nz\n");
        assert_eq!(s("<!-- a\n| b |\n--> c\nd\n"), ("\n\n c\nd\n".into(), None));
        assert_eq!(s("a\n<!-- b\nc\n"), ("a\n\n\n".into(), Some(2)));
        assert_eq!(s("<!-- b"), (String::new(), Some(1)));
        // Code fence: giữ nguyên; chỉ đóng bằng cùng dấu, dài bằng hay hơn, không có chữ sau.
        let t = "```\n~~~\n<!--\n```\n<!-- x -->y\n";
        assert_eq!(s(t), ("```\n~~~\n<!--\n```\ny\n".into(), None));
        let t = "```\n<!--\n```\n<!--b-->\n";
        assert_eq!(s(t), ("```\n<!--\n```\n\n".into(), None));
        let t = "````\n```\n```` x\n<!--\n````\n<!--b-->\n";
        assert_eq!(s(t).0, "````\n```\n```` x\n<!--\n````\n\n");
        // Trong khối comment, dòng ``` không mở fence.
        assert_eq!(
            s("<!--\n```\n-->a\n<!--b-->c\n"),
            ("\n\na\nc\n".into(), None)
        );
        // Thụt bốn dấu cách hay dòng ``` có backtick phía sau thì không phải fence.
        assert_eq!(s("    ```\n<!--\n").1, Some(2));
        assert_eq!(s("``` a`\n<!--\n").1, Some(2));
        assert_eq!(s("   ~~~\n<!--\n").1, None);
    }

    #[test]
    fn dong_c_du_truong() {
        let ch = "| ID | Choice | `actionOption` | Tradeoffs | `Recommendation` | `agent` | `endTime` |\n|---|---|---|---|---|---|---|\n\
                  | C-1 | x | a; b | t | a | chủ dự án | 11/12/2026 |\n| C-2 | y | a | | a | agent | |\n| C-3 | z | a | t | a | owner | 13/12/2026 |\n";
        assert!(choice_problems(ch, "C-1").is_empty());
        assert!(
            choice_problems(ch, "C-3").is_empty(),
            "owner (English) counts too"
        );
        assert_eq!(choice_problems(ch, "C-2").len(), 3);
        assert_eq!(choice_problems(ch, "C-9"), vec!["C-9 is not in choices.md"]);
    }

    const SPEC_A: &str = "| ID | Framework phải | Trace |\n|---|---|---|\n| SR-1 | a | R-1; C-3 |\n| SR-2 | b | R-1 |\n| SR-3 | c | R-2 |\n";

    #[test]
    fn sr_doi_khong_lua_chon() {
        assert_eq!(sr_rows(SPEC_A).len(), 3);
        assert!(spec_without_choice(SPEC_A, SPEC_A).is_empty());
        let b = "| ID | Framework phải | Trace |\n|---|---|---|\n| SR-1 | a2 | R-1; C-3 |\n| SR-2 | b2 | R-1 |\n| SR-4 | d | R-1; C-9 |\n";
        // SR-1 đổi nhưng có C; SR-2 đổi không có C; SR-3 bỏ, bản cũ không có C; SR-4 mới có C.
        assert_eq!(spec_without_choice(SPEC_A, b), vec!["SR-2", "SR-3"]);
        let note = "| ID | x |\n|---|---|\n| SR-1 là ghi chú | y |\n";
        assert!(sr_rows(note).is_empty());
    }

    const SD: &str = "| ID | Subdomain | Type (core, supporting, generic) | Source |\n|---|---|---|---|\n| SD-1 | a | core | C-1 |\n| SD-2 | b | generic | C-1 |\n";
    const SL: &str = "| ID | Slice | Requirements | Order | Status | Trace |\n|---|---|---|---|---|---|\n| SL-1 | x | R-1 | 1 | open | C-1 |\n| SL-2 | y | R-2 | 2 | planned | C-1 |\n| SL-1 (cũ) | z | | 9 | | |\n";

    #[test]
    fn muc_quyet_dinh() {
        assert!(is_id("SD-1") && is_id("SL-2b") && is_id("SL-10"));
        for x in ["SL-1 (cũ)", "SL-", "-1", "sl-1", "SL-x", "SL-2bc", "SL1"] {
            assert!(!is_id(x), "{x}");
        }
        let d = decision_items("dk.md", SD);
        assert_eq!(d.get("subdomain SD-1").map(String::as_str), Some("core"));
        assert_eq!(d.len(), 2);
        let s = decision_items("s.md", SL);
        assert_eq!(s.get("slice SL-2").map(String::as_str), Some("2"));
        assert_eq!(s.len(), 2, "dòng ghi chú không phải lát");
        assert!(decision_items("x.md", "| ID | Slice |\n|---|---|\n| SL-1 | a |\n").is_empty());
        assert!(decision_items("x.md", "| ID | Order |\n|---|---|\n| SL-1 | 1 |\n").is_empty());
        // Đổi tên, lý do, trạng thái: không phải quyết định của chủ dự án.
        assert!(decisions_changed("s.md", SL, &SL.replace("| open |", "| closed |")).is_empty());
        assert!(decisions_changed("dk.md", SD, &SD.replace("| a |", "| a2 |")).is_empty());
        assert_eq!(
            decisions_changed("dk.md", SD, &SD.replace("| core |", "| supporting |")),
            vec!["subdomain SD-1"]
        );
        assert_eq!(
            decisions_changed("s.md", SL, &SL.replace("| 2 | planned", "| 3 | planned")),
            vec!["slice SL-2"]
        );
        let them = SL.replace("| SL-2 | y", "| SL-3 | y");
        assert_eq!(
            decisions_changed("s.md", SL, &them),
            vec!["slice SL-2", "slice SL-3"]
        );
    }
}
