//! Lệnh `acf` cho người dùng framework (SR-25, SR-26, SR-27; R-7; D-21).
//! Dùng lại các luật của `checks` bằng `#[path]`: crate chỉ có tệp chạy, không có lib (KL-20).

#[allow(dead_code)]
#[path = "../corpus.rs"]
mod corpus;
#[allow(dead_code)]
#[path = "../links.rs"]
mod links;
#[allow(dead_code)]
#[path = "../proof1.rs"]
mod proof1;
#[allow(dead_code)]
#[path = "../quadrant.rs"]
mod quadrant;
#[allow(dead_code)]
#[path = "../scaffold.rs"]
mod scaffold;
#[allow(dead_code)]
#[path = "../slices.rs"]
mod slices;
#[allow(dead_code)]
#[path = "../sources.rs"]
mod sources;
#[allow(dead_code)]
#[path = "../table.rs"]
mod table;
#[cfg(test)]
#[allow(dead_code)]
#[path = "../testutil.rs"]
mod testutil;
#[allow(dead_code)]
#[path = "../trace.rs"]
mod trace;

use proof1::{Dossier, Finding, Level};
use std::path::Path;
use std::process::ExitCode;

const PROBLEM: &str = include_str!(concat!(env!("OUT_DIR"), "/problem-space.md"));
const SOLUTION: &str = include_str!(concat!(env!("OUT_DIR"), "/solution-space.md"));
const USAGE: &str = "usage: acf --version | acf init | acf check";

/// SR-25: dòng phiên bản.
fn version_line() -> String {
    format!("acf {}", env!("CARGO_PKG_VERSION"))
}

/// Mọi tệp dưới `root`, trừ thư mục ẩn và `target`: (đường dẫn dùng `/`, nội dung nếu là `.md`).
fn walk(root: &Path, rel: &str, out: &mut Vec<(String, Option<String>)>) {
    let Ok(entries) = std::fs::read_dir(root.join(rel)) else {
        return;
    };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let path = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if e.path().is_dir() {
            if !name.starts_with('.') && name != "target" {
                walk(root, &path, out);
            }
        } else {
            let text = path
                .ends_with(".md")
                .then(|| std::fs::read_to_string(e.path()).ok())
                .flatten();
            out.push((path, text));
        }
    }
}

/// SR-27: các luật đọc được từ riêng hồ sơ. Trả (phát hiện, số R đã xét).
fn check(root: &Path) -> std::io::Result<(Vec<Finding>, usize)> {
    let d = Dossier::load(root)?;
    let mut files = Vec::new();
    walk(root, "", &mut files);
    files.sort();
    let tables: Vec<_> = files
        .iter()
        .filter(|(p, _)| !p.starts_with("drafts/"))
        .filter_map(|(p, t)| t.as_ref().map(|t| table::parse(Path::new(p), t)))
        .flatten()
        .collect();
    let mut all = proof1::run(&d);
    all.extend(sources::sr16(&tables, &sources::unknown_items(&tables)));
    all.extend(links::sr13_links(&files));
    all.extend(corpus::sr23(&d, &files));
    all.extend(quadrant::sr19(&d));
    all.extend(quadrant::sr20(&d));
    all.extend(slices::sr24(&d));
    all.sort_by(|a, b| (a.level, &a.file, a.line).cmp(&(b.level, &b.file, b.line)));
    let reqs = d.defined().iter().filter(|c| c.starts_with("R-")).count();
    Ok((all, reqs))
}

/// SR-27: in kết quả; mã 0 khi không có đỏ thật.
fn report(findings: &[Finding], reqs: usize) -> (String, bool) {
    let mut s = String::new();
    for f in findings {
        let tag = match f.level {
            Level::Red => "RED   ",
            Level::Exempt => "NOTE  ",
            Level::Mark => "MARK  ",
        };
        s += &format!("{tag}{} {}:{}  {}\n", f.sr, f.file.display(), f.line, f.msg);
    }
    let red = findings.iter().filter(|f| f.level == Level::Red).count();
    s += &format!(
        "\nProof 1: {} — {red} red; requirements checked: {reqs}\n",
        if red == 0 { "green" } else { "red" }
    );
    if reqs == 0 {
        s += "no requirements yet\n";
    }
    (s, red == 0)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let here = Path::new(".");
    match args.first().map(String::as_str) {
        Some("--version") => {
            println!("{}", version_line());
            ExitCode::SUCCESS
        }
        Some("init") => match scaffold::init(here, PROBLEM, SOLUTION) {
            Ok(written) => {
                written.iter().for_each(|p| println!("created {p}"));
                ExitCode::SUCCESS
            }
            Err(names) => {
                eprintln!(
                    "acf init: already exists, nothing written: {}",
                    names.join(", ")
                );
                ExitCode::from(1)
            }
        },
        Some("check") => match check(here) {
            Ok((findings, reqs)) => {
                let (text, green) = report(&findings, reqs);
                print!("{text}");
                if green {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(1)
                }
            }
            Err(e) => {
                eprintln!("acf check: cannot read the dossier here: {e}");
                ExitCode::from(2)
            }
        },
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dong_phien_ban() {
        assert_eq!(version_line(), format!("acf {}", env!("CARGO_PKG_VERSION")));
        assert!(version_line().starts_with("acf 0."));
    }

    #[test]
    fn ho_so_vua_init_xanh_va_noi_ro_chua_co_r() {
        if PROBLEM.is_empty() {
            return; // crate bị chép riêng (cargo mutants): không có mẫu
        }
        let d = testutil::dir(&[]);
        scaffold::init(&d, PROBLEM, SOLUTION).unwrap();
        let (f, reqs) = check(&d).unwrap();
        let red: Vec<_> = f
            .iter()
            .filter(|x| x.level == Level::Red)
            .map(|x| &x.msg)
            .collect();
        assert!(red.is_empty(), "{red:?}");
        assert_eq!(reqs, 0);
    }

    #[test]
    fn dem_r_va_bao_do() {
        let d = testutil::dir(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "| ID | Requirement | Confirmed by, date |\n|---|---|---|\n| R-1 | a | owner, 12/12/2026 |\n| R-2 | b | owner, 12/12/2026 |\n"),
            ("solution-space.md", "| Requirement | System requirements | Domain knowledge | Status |\n|---|---|---|---|\n| R-1 | | | met |\n"),
            ("drafts/x.md", "| a | b |\n|---|---|\n| c | tra |\n"),
            ("target/y.md", "[x](nowhere.md)\n"),
        ]);
        let (f, reqs) = check(&d).unwrap();
        assert_eq!(reqs, 2);
        let (text, green) = report(&f, reqs);
        assert!(!green, "{text}");
        assert!(
            f.iter()
                .any(|x| x.level == Level::Red && x.msg.contains("R-2")),
            "{text}"
        );
        assert!(!text.contains("no requirements yet"));
        assert!(!text.contains("nowhere"), "{text}");
        assert!(!text.contains("drafts"), "{text}");
    }

    #[test]
    fn bao_cao_xanh_khi_khong_co_r() {
        let note = Finding {
            sr: "SR-9",
            file: "a.md".into(),
            line: 3,
            level: Level::Exempt,
            msg: "m".into(),
        };
        let (text, green) = report(&[note], 0);
        assert!(green);
        assert_eq!(text, "NOTE  SR-9 a.md:3  m\n\nProof 1: green — 0 red; requirements checked: 0\nno requirements yet\n");
    }

    #[test]
    fn link_hong_trong_ho_so_bi_bat() {
        let d = testutil::dir(&[
            (
                "choices.md",
                "[a](.hidden/z.md) [b](problem-space.md#none)\n",
            ),
            ("problem-space.md", "# P\n"),
            ("solution-space.md", "# S\n"),
            (".hidden/z.md", "z\n"),
        ]);
        let (f, _) = check(&d).unwrap();
        let red: Vec<_> = f
            .iter()
            .filter(|x| x.level == Level::Red)
            .map(|x| x.msg.clone())
            .collect();
        assert_eq!(red.len(), 2, "{red:?}");
    }
}
