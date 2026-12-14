//! SR-4: một thay đổi đổi mục được bảo vệ phải trỏ về một dòng `choices.md` đủ trường, bằng
//! dòng `Choice: C-n` trong commit (D-3). So bản ở nhánh gốc với bản hiện tại theo mục, không
//! theo tệp: Assessment (C-42) và lớp giữ của `checks/` (C-41) được miễn.
//!
//! SR-21 (C-52, ranh giới ② và ④): một SR thêm, đổi hay bỏ mà dòng SR không trỏ về một
//! lựa chọn C nào và không commit nào có dòng `Choice:` thì báo (không chặn), để chủ dự án
//! thấy lời hứa ở cửa đổi mà không có lựa chọn của mình đứng sau.

use crate::proof1::{codes, Finding, Level};
use crate::table::{self, Table};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Các mục được bảo vệ trong một tệp, khoá → nội dung. Mục đổi khi khoá thêm, bớt hay nội
/// dung khác.
pub fn items(path: &str, text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if path == ".github/public-names.txt" {
        for l in text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
        {
            out.insert(format!("name `{l}`"), String::new());
        }
        return out;
    }
    let tables: Vec<Table> = table::parse(Path::new(path), text);
    for t in &tables {
        if path == "problem-space/requirements.md" && t.col("prefLabel") == Some(0) {
            for r in &t.rows {
                out.insert(format!("prefLabel `{}`", r.cells[0].trim()), String::new());
            }
            continue;
        }
        for r in &t.rows {
            let id = r.cells.first().map(|c| c.trim()).unwrap_or("");
            let c = codes(id);
            if c.len() != 1 || c[0] != id {
                continue;
            }
            let keep = match path {
                "choices.md" => id.starts_with("C-"),
                "problem-space/requirements.md" => {
                    ["G-", "O-", "R-", "BP-"].iter().any(|p| id.starts_with(p))
                }
                // Danh sách đặc tính và tên của chúng; ngưỡng là đề xuất của agent.
                "architecture-characteristics.md" => id.starts_with("AC-"),
                _ => false,
            };
            if keep {
                let body = if path == "architecture-characteristics.md" {
                    r.cells.get(1).cloned().unwrap_or_default()
                } else {
                    r.cells[1..].join(" | ")
                };
                out.insert(id.to_string(), body.trim().to_string());
            }
        }
    }
    out
}

pub const PROTECTED_FILES: &[&str] = &[
    "choices.md",
    "problem-space/requirements.md",
    "architecture-characteristics.md",
    ".github/public-names.txt",
];

/// Các mục đổi giữa hai bản của một tệp.
pub fn changed(path: &str, before: &str, after: &str) -> Vec<String> {
    let (a, b) = (items(path, before), items(path, after));
    let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    keys.into_iter()
        .filter(|k| a.get(*k) != b.get(*k))
        .map(|k| format!("{path}: {k}"))
        .collect()
}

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

/// SR-21: các SR đổi giữa hai bản mà dòng SR (bản mới, hoặc bản cũ nếu đã bỏ) không có mã C.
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

/// Lỗi của một dòng C dùng làm căn cứ (SR-4): thiếu `actionOption`, Tradeoffs,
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

/// SR-28 (C-79): các tệp chứa bảng quyết định của chủ dự án mà không khoá.
pub const DECISION_FILES: &[&str] = &["problem-space/domain-knowledge.md", SPEC];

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

/// SR-28: loại của mỗi subdomain và thứ tự của mỗi lát. Thêm hay bỏ một lát là đổi khoá.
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

/// SR-28: các mục quyết định đã đổi giữa hai bản của một tệp.
pub fn decisions_changed(path: &str, before: &str, after: &str) -> Vec<String> {
    let (a, b) = (decision_items(path, before), decision_items(path, after));
    let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    keys.into_iter()
        .filter(|k| a.get(*k) != b.get(*k))
        .map(|k| k.to_string())
        .collect()
}

/// SR-53 với `--base`: check mới không vào chương trình đang bị thay.
pub fn sr53_base(root: &Path, mb: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    // SR-53: check mới không được vào chương trình đang bị thay.
    if let Ok(d) = crate::proof1::Dossier::load(root) {
        let map = "checks/sr-map.toml";
        let before = git(root, &["show", &format!("{mb}:{map}")]).unwrap_or_default();
        let now =
            crate::trace::parse_map(&std::fs::read_to_string(root.join(map)).unwrap_or_default());
        let acf = crate::trace::acf_files(
            &std::fs::read_to_string(root.join(crate::trace::ACF_RS)).unwrap_or_default(),
        );
        let reps = crate::decision::open_replacees(&d);
        for (line, t) in crate::trace::sr53_new(&before, &now, &acf, &reps) {
            out.push(Finding {
                sr: "SR-53",
                file: PathBuf::from(map),
                line,
                level: Level::Red,
                msg: format!("new check `{t}` goes into a program being replaced (an open Parallel changes row)"),
                fix: None,
            });
        }
    }
    out
}

/// SR-46, SR-52 với `--base`: quyết định cũ và dòng PC `open` không bị bỏ hay sửa đè.
fn design_changes(root: &Path, mb: &str, no_choice: bool) -> Vec<Finding> {
    let mut out = Vec::new();
    // SR-46: quyết định cũ không bị xoá hay sửa đè.
    for p in crate::decision::DESIGN_FILES.iter().filter(|_| no_choice) {
        let before = git(root, &["show", &format!("{mb}:{p}")]).unwrap_or_default();
        let after = std::fs::read_to_string(root.join(p)).unwrap_or_default();
        let both = crate::decision::sr46_changes(p, &before, &after)
            .into_iter()
            .map(|m| ("SR-46", m))
            .chain(
                crate::decision::sr52_changes(p, &before, &after)
                    .into_iter()
                    .map(|m| ("SR-52", m)),
            );
        for (sr, msg) in both {
            out.push(Finding {
                sr,
                file: PathBuf::from(p),
                line: 1,
                level: Level::Red,
                msg: format!("{msg}; or add a commit with a `Choice: C-n` line"),
                fix: None,
            });
        }
    }
    out
}

/// SR-45, SR-48, SR-49 với `--base` (sổ lời và `choices.md`).
fn statement_changes(root: &Path, mb: &str, cited: &BTreeSet<String>) -> Vec<Finding> {
    let paths = ("choices.md", crate::statements::LEDGER);
    let before = |p: &str| git(root, &["show", &format!("{mb}:{p}")]).unwrap_or_default();
    let after = |p: &str| std::fs::read_to_string(root.join(p)).unwrap_or_default();
    let (cb, lb, ca, la) = (
        before(paths.0),
        before(paths.1),
        after(paths.0),
        after(paths.1),
    );
    crate::statements::base_changes(root, paths, (&cb, &lb), (&ca, &la), cited)
        .into_iter()
        .map(|(sr, file, msg)| Finding {
            sr,
            file: PathBuf::from(file),
            line: 1,
            level: Level::Red,
            msg,
            fix: None,
        })
        .collect()
}

/// Chạy SR-4 cho các commit `base..HEAD`.
pub fn sr4(root: &Path, base: &str) -> Result<Vec<Finding>, String> {
    let mb = git(root, &["merge-base", base, "HEAD"])?.trim().to_string();
    let mut changes = Vec::new();
    for f in PROTECTED_FILES {
        let before = git(root, &["show", &format!("{mb}:{f}")]).unwrap_or_default();
        let after = std::fs::read_to_string(root.join(f)).unwrap_or_default();
        changes.extend(changed(f, &before, &after));
    }
    let log = git(root, &["log", "--format=%B", &format!("{mb}..HEAD")])?;
    let cited: BTreeSet<String> = log
        .lines()
        .filter_map(|l| l.trim().strip_prefix("Choice:"))
        .flat_map(codes)
        .filter(|c| c.starts_with("C-"))
        .collect();
    let choices = std::fs::read_to_string(root.join("choices.md")).unwrap_or_default();
    let f = |msg: String| Finding {
        sr: "SR-4",
        file: PathBuf::from("choices.md"),
        line: 1,
        level: Level::Red,
        msg,
        fix: None,
    };
    let mut out = Vec::new();
    if !changes.is_empty() && cited.is_empty() {
        for c in &changes {
            out.push(f(format!(
                "{c} changed but no commit has a `Choice: C-n` line (D-3)"
            )));
        }
    }
    for c in &cited {
        out.extend(choice_problems(&choices, c).into_iter().map(f));
    }
    for p in DECISION_FILES.iter().filter(|_| cited.is_empty()) {
        let before = git(root, &["show", &format!("{mb}:{p}")]).unwrap_or_default();
        let after = std::fs::read_to_string(root.join(p)).unwrap_or_default();
        for k in decisions_changed(p, &before, &after) {
            out.push(Finding {
                sr: "SR-28",
                file: PathBuf::from(p),
                line: 1,
                level: Level::Red,
                msg: format!("{k} changed but no commit has a `Choice: C-n` line (C-79)"),
                fix: None,
            });
        }
    }
    out.extend(sr53_base(root, &mb));
    out.extend(statement_changes(root, &mb, &cited));
    out.extend(design_changes(root, &mb, cited.is_empty()));
    if cited.is_empty() {
        out.extend(sr21_base(root, &mb, SPEC));
    }
    Ok(out)
}

/// SR-21 với `--base`: dòng SR của Specification `spec` đổi từ merge-base `mb` mà không trỏ
/// về lựa chọn C nào thì chỉ báo. Gọi khi không commit nào có dòng `Choice: C-n`.
pub fn sr21_base(root: &Path, mb: &str, spec: &str) -> Vec<Finding> {
    let before = git(root, &["show", &format!("{mb}:{spec}")]).unwrap_or_default();
    let after = std::fs::read_to_string(root.join(spec)).unwrap_or_default();
    spec_without_choice(&before, &after)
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

    #[test]
    fn muc_cua_tung_tep() {
        let c = items("choices.md", CH);
        assert_eq!(c.keys().collect::<Vec<_>>(), vec!["C-1"]);
        let gop = "| ID | X |\n|---|---|\n| R-1, R-2 | a |\n| C-2 | b |\n";
        assert!(items("problem-space/requirements.md", gop).is_empty());
        let le = "| ID | X |\n|---|---|\n| R-1 (cũ) | a |\n| abc | b |\n";
        assert!(items("problem-space/requirements.md", le).is_empty());
        let ac = "| ID | Architecture characteristic | Threshold |\n|---|---|---|\n| AC-1 | Security | 100% |\n";
        let p = "architecture-characteristics.md";
        assert!(
            changed(p, ac, &ac.replace("100%", "99%")).is_empty(),
            "ngưỡng không phải mục"
        );
        assert_eq!(changed(p, ac, &ac.replace("Security", "Safety")).len(), 1);
        assert!(items("README.md", CH).is_empty());
    }

    fn pr(trailer: &str, change: bool) -> Vec<Finding> {
        let d = crate::testutil::repo(&[("choices.md", CH)]);
        crate::testutil::git(&d, &["checkout", "-q", "-b", "pr"]);
        let new = if change {
            CH.replace("| x |", "| y |")
        } else {
            CH.to_string()
        };
        crate::testutil::write(&d, &[("choices.md", &new), ("a.txt", "a")]);
        crate::testutil::git(&d, &["add", "-A"]);
        crate::testutil::git(&d, &["commit", "-q", "-m", &format!("đổi\n\n{trailer}")]);
        sr4(&d, "base").unwrap()
    }

    #[test]
    fn so_loi_tren_repo() {
        let st = "| ID | Date | Attributed to | Type | Text | Parent item |\n|---|---|---|---|---|---|\n| ST-1 | 1/1 | owner | proposal | a | |\n| ST-2 | 1/1 | owner | proposal | b | |\n";
        let d = crate::testutil::repo(&[("choices.md", CH), (crate::statements::LEDGER, st)]);
        crate::testutil::git(&d, &["checkout", "-q", "-b", "pr"]);
        crate::testutil::write(
            &d,
            &[(
                crate::statements::LEDGER,
                &st.replace("| ST-2 | 1/1 | owner | proposal | b | |\n", ""),
            )],
        );
        crate::testutil::git(&d, &["commit", "-q", "-am", "x\n\nChoice: C-1"]);
        let f = sr4(&d, "base").unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].sr, f[0].level, f[0].file.display().to_string()),
            ("SR-48", Level::Red, crate::statements::LEDGER.to_string())
        );
        assert_eq!(
            f[0].msg,
            "ST-2 was removed from the statement ledger, which only grows"
        );
    }

    #[test]
    fn sr46_tren_repo() {
        let dd = "| ID | Decision | Status |\n|---|---|---|\n| D-1 | dùng A | accepted |\n";
        let run = |trailer: &str, new: &str| {
            let d = crate::testutil::repo(&[("choices.md", CH), ("solution-space/design.md", dd)]);
            crate::testutil::git(&d, &["checkout", "-q", "-b", "pr"]);
            crate::testutil::write(&d, &[("solution-space/design.md", new), ("a.txt", "a")]);
            crate::testutil::git(&d, &["add", "-A"]);
            crate::testutil::git(&d, &["commit", "-q", "-m", &format!("đổi\n\n{trailer}")]);
            sr4(&d, "base").unwrap()
        };
        let f = run("", &dd.replace("dùng A", "dùng B"));
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].sr, f[0].level), ("SR-46", Level::Red));
        assert!(f[0]
            .msg
            .ends_with("; or add a commit with a `Choice: C-n` line"));
        assert!(run("Choice: C-1", &dd.replace("dùng A", "dùng B")).is_empty());
        assert!(run("", dd).is_empty());
    }

    #[test]
    fn sr52_tren_repo() {
        let pc = "| ID | Replacee | Closes with | Status |\n|---|---|---|---|\n| PC-1 | a | SL-1 | open |\n";
        let d = crate::testutil::repo(&[("choices.md", CH), ("solution-space/design.md", pc)]);
        crate::testutil::git(&d, &["checkout", "-q", "-b", "pr"]);
        crate::testutil::write(
            &d,
            &[("solution-space/design.md", &pc.replace("| a |", "| b |"))],
        );
        crate::testutil::git(&d, &["commit", "-q", "-am", "đổi"]);
        let f = sr4(&d, "base").unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].sr, "SR-52");
        assert!(f[0].msg.starts_with("open PC-1: Replacee changed"));
    }

    #[test]
    fn sr53_tren_repo() {
        let pc = "| ID | Replacee | Replacer | Rationale | Closes with | Status |\n|---|---|---|---|---|---|\n| PC-1 | checks/src/old.rs | x | C-1 | SL-1 | open |\n";
        let d = crate::testutil::repo(&[
            ("choices.md", CH),
            ("problem-space.md", ""),
            ("solution-space.md", pc),
            ("checks/sr-map.toml", "[SR-1]\nchecks = []\n"),
            ("checks/src/bin/acf.rs", ""),
        ]);
        crate::testutil::git(&d, &["checkout", "-q", "-b", "pr"]);
        crate::testutil::write(
            &d,
            &[(
                "checks/sr-map.toml",
                "[SR-1]\nchecks = [\"checks/src/old.rs#f\"]\n",
            )],
        );
        crate::testutil::git(&d, &["commit", "-q", "-am", "thêm"]);
        let f = sr4(&d, "base").unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].sr, f[0].line), ("SR-53", 1));
        assert!(f[0]
            .msg
            .starts_with("new check `checks/src/old.rs#f` goes into"));
    }

    #[test]
    fn sr4_tren_repo() {
        assert_eq!(pr("", true).len(), 1);
        assert!(pr("Choice: C-1", true).is_empty());
        assert!(pr("", false).is_empty());
        assert_eq!(pr("Choice: C-7", false).len(), 1);
        assert!(sr4(std::path::Path::new("/khong/co"), "base").is_err());
    }

    const REQ: &str =
        "| ID | Requirement | Confirmed by, date |\n|---|---|---|\n| R-1 | a | x |\n\n\
                       | ID | Influencer | Judgment |\n|---|---|---|\n| AS-1 | b | c |\n\n\
                       | prefLabel | altLabel | definition |\n|---|---|---|\n| owner | chủ | d |\n";

    #[test]
    fn muc_doi() {
        let p = "problem-space/requirements.md";
        assert!(changed(p, REQ, REQ).is_empty());
        assert_eq!(
            changed(p, REQ, &REQ.replace("| a |", "| a2 |")),
            vec![format!("{p}: R-1")]
        );
        assert!(
            changed(p, REQ, &REQ.replace("| b |", "| b2 |")).is_empty(),
            "Assessment được miễn"
        );
        assert!(
            changed(p, REQ, &REQ.replace("| chủ |", "| người chủ |")).is_empty(),
            "altLabel không phải prefLabel"
        );
        assert_eq!(
            changed(p, REQ, &REQ.replace("| owner |", "| holder |")).len(),
            2
        );
        assert_eq!(
            changed(".github/public-names.txt", "# x\na\n", "a\nb\n"),
            vec![".github/public-names.txt: name `b`"]
        );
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

    #[test]
    fn sr28_tren_repo() {
        let dk = DECISION_FILES[0];
        let d = crate::testutil::repo(&[("choices.md", CH), (dk, SD), (SPEC, SL)]);
        crate::testutil::git(&d, &["checkout", "-q", "-b", "pr"]);
        crate::testutil::write(
            &d,
            &[
                (dk, &SD.replace("| core |", "| generic |")),
                (SPEC, &SL.replace("| open |", "| closed |")),
            ],
        );
        crate::testutil::git(&d, &["commit", "-qam", "đổi"]);
        let f = sr4(&d, "base").unwrap();
        assert_eq!(f.len(), 1, "trạng thái lát đổi không tính");
        assert_eq!((f[0].sr, f[0].level), ("SR-28", Level::Red));
        assert_eq!(f[0].file, PathBuf::from(dk));
        assert!(f[0].msg.starts_with("subdomain SD-1 changed"));
        crate::testutil::git(
            &d,
            &["commit", "-q", "--allow-empty", "-m", "x\n\nChoice: C-1"],
        );
        assert!(sr4(&d, "base").unwrap().is_empty());
    }

    #[test]
    fn sr21_tren_repo() {
        let d = crate::testutil::repo(&[("choices.md", ""), (SPEC, SPEC_A)]);
        crate::testutil::git(&d, &["checkout", "-q", "-b", "pr"]);
        crate::testutil::write(&d, &[(SPEC, &SPEC_A.replace("| b |", "| b2 |"))]);
        crate::testutil::git(&d, &["commit", "-qam", "đổi SR-2"]);
        let f = sr4(&d, "base").unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!((f[0].sr, f[0].level), ("SR-21", Level::Mark));
        assert!(f[0].msg.starts_with("SR-2 "));
        crate::testutil::git(
            &d,
            &["commit", "-q", "--allow-empty", "-m", "x\n\nChoice: C-1"],
        );
        let f = sr4(&d, "base").unwrap();
        assert!(f.iter().all(|x| x.sr != "SR-21"));
    }
}
