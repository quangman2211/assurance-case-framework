//! Lệnh công cụ của `acf` (C-136, tên theo C-137): `rights show`, `trace show`, `project …`,
//! `docs prompt|report`, `mutants files`, `status`, `gate`, `slice show`, `new`. Mỗi lệnh dùng lại luật có sẵn (SR-5, SR-8, C-65,
//! SR-33, SR-11); ở đây chỉ đọc đối số và ghép đầu ra, để `acf` thay được chương trình
//! `checks`.

use crate::assurance_case::proof1::Dossier;
use crate::config::Config;
use std::path::Path;

/// Bảng ánh xạ SR → check: khoá `sr_map` của `acf.toml`, mặc định như repo này.
fn sr_map(root: &Path, cfg: &Config) -> String {
    let p = cfg.sr_map.as_deref().unwrap_or("acf/sr-map.toml");
    std::fs::read_to_string(root.join(p)).unwrap_or_default()
}

fn dossier(root: &Path, cfg: &Config) -> Result<Dossier, (String, u8)> {
    Dossier::load(&root.join(&cfg.dossier))
        .map_err(|e| (format!("cannot read the dossier: {e}\n"), 2))
}

fn lines(v: &[String]) -> String {
    v.iter().map(|l| format!("{l}\n")).collect()
}

/// Chạy một lệnh công cụ; trả về (chữ in ra, mã thoát). `None` khi đối số không khớp lệnh nào.
pub fn run(root: &Path, cfg: &Config, args: &[String]) -> Option<(String, u8)> {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let r = match a.as_slice() {
        ["rights", "show", what] => dossier(root, cfg).map(|d| {
            if what.starts_with("SR-") {
                (lines(&crate::choice::who::for_sr(&d, what)), 0)
            } else {
                (format!("{}\n", crate::choice::who::for_path(root, what)), 0)
            }
        }),
        ["trace", "show", r] => dossier(root, cfg).and_then(|d| {
            let files = crate::trace::load_files(root).map_err(|e| (format!("{e}\n"), 2))?;
            if crate::assurance_case::proof1::codes(r) != [*r] {
                // Một tệp hay `tệp#hàm` thì tra ngược về lời hứa.
                let map = crate::trace::parse_map(&sr_map(root, cfg));
                let mp = cfg.sr_map.as_deref().unwrap_or("acf/sr-map.toml");
                let l = crate::trace::by_path(&d, mp, &map, &files, r);
                return Ok(if l.is_empty() {
                    (format!("{r}: nothing traces it to an R or a Goal\n"), 1)
                } else {
                    (
                        format!("{}\n{r}: {} items trace it\n", lines(&l), l.len()),
                        0,
                    )
                });
            }
            let l = crate::trace::impact(root, &d, &files, r);
            Ok((
                format!("{}\n{r}: {} items trace to it\n", lines(&l), l.len()),
                0,
            ))
        }),
        ["status"] => status(root, cfg),
        ["gate"] => dossier(root, cfg).map(|d| {
            let mp = cfg.sr_map.as_deref().unwrap_or("acf/sr-map.toml");
            let map = crate::trace::parse_map(&sr_map(root, cfg));
            let (l, code) = crate::vertical_slice::gate::gate(&cfg.dossier, &d, mp, &map);
            (lines(&l), code)
        }),
        ["slice", "show", id] => dossier(root, cfg).map(|d| {
            let mp = cfg.sr_map.as_deref().unwrap_or("acf/sr-map.toml");
            let map = crate::trace::parse_map(&sr_map(root, cfg));
            let (l, code) = crate::vertical_slice::show::show(&cfg.dossier, &d, mp, &map, id);
            (lines(&l), code)
        }),
        ["new", kind] => dossier(root, cfg).map(|d| {
            let (l, code) = crate::assurance_case::next::next(&cfg.dossier, &d, kind);
            (lines(&l), code)
        }),
        ["project", "search", words] => dossier(root, cfg).map(|d| {
            (
                lines(&crate::reference_corpus::corpus::search(&d, words)),
                0,
            )
        }),
        ["project", "read", code] => dossier(root, cfg).map(|d| {
            let map = crate::trace::parse_map(&sr_map(root, cfg));
            let out = crate::reference_corpus::corpus::doc(&d, &map, code);
            if out.is_empty() {
                (format!("{code}: not in the project corpus\n"), 1)
            } else {
                (lines(&out), 0)
            }
        }),
        ["project", "verify", addr, quote] => dossier(root, cfg).map(|d| {
            match crate::reference_corpus::corpus::verify(&d, addr, quote) {
                crate::reference_corpus::corpus::Verdict::Match => ("match\n".into(), 0),
                crate::reference_corpus::corpus::Verdict::NoMatch => ("no match\n".into(), 1),
                crate::reference_corpus::corpus::Verdict::NoAddress => {
                    (format!("no such address: {addr}\n"), 2)
                }
            }
        }),
        ["docs", "prompt"] => {
            let present: Vec<&str> = crate::fitness_function::docread::DOCS
                .iter()
                .copied()
                .filter(|d| root.join(d).is_file())
                .collect();
            Ok((crate::fitness_function::docread::prompt(&present), 0))
        }
        ["docs", "report", file] => match std::fs::read_to_string(root.join(file)) {
            Ok(text) => {
                let n = crate::fitness_function::docread::stale_count(&text);
                let word = if n == 0 { "green" } else { "red" };
                Ok((format!("{word} ({n} stale)\n"), u8::from(n > 0)))
            }
            Err(_) => Err((format!("cannot read {file}\n"), 2)),
        },
        ["debt", sub @ ("record" | "plan")] => debt(root, cfg, sub),
        ["survey"] => Ok(crate::assurance_case::survey::survey_at(root, &cfg.dossier)),
        ["import", "report", dir] => Ok(crate::assurance_case::import::report_at(&root.join(dir))),
        ["mutants", "files"] => Ok((
            lines(&crate::fitness_function::mutants::files(&sr_map(root, cfg))),
            0,
        )),
        _ => return None,
    };
    Some(r.unwrap_or_else(|e| e))
}

/// `acf status` (SR-55): tình hình hồ sơ, cộng dòng nợ khi có `acf-debt.txt`.
fn status(root: &Path, cfg: &Config) -> Result<(String, u8), (String, u8)> {
    dossier(root, cfg).map(|d| {
        let mp = cfg.sr_map.as_deref().unwrap_or("acf/sr-map.toml");
        let map = crate::trace::parse_map(&sr_map(root, cfg));
        let mut l = crate::vertical_slice::status::status(&cfg.dossier, &d, mp, &map);
        l.extend(crate::assurance_case::debt::status_line(root));
        (lines(&l), 0)
    })
}

/// `acf debt record` (SR-59): chạy `acf check` rồi ghi danh sách nợ lần đầu;
/// `acf debt plan` (SR-60): thứ tự các cụm chưa áp.
fn debt(root: &Path, cfg: &Config, sub: &str) -> Result<(String, u8), (String, u8)> {
    if sub == "plan" {
        return Ok(crate::assurance_case::debt::plan_at(root));
    }
    use crate::assurance_case::debt;
    let p = root.join(debt::FILE);
    if p.exists() {
        return Ok(debt::write_record(root, &[]));
    }
    // SR-7 chạy khi đã có danh sách nợ, kể cả hồ sơ chưa có R (C-147): ghi tạm danh sách
    // rỗng để lần kiểm này gồm cả các tệp chưa áp, rồi mới ghi danh sách thật.
    std::fs::write(&p, debt::record(&[])).map_err(|e| (format!("acf debt record: {e}\n"), 2))?;
    let res = crate::check(root, cfg, None);
    let _ = std::fs::remove_file(&p);
    res.map(|(f, _)| debt::write_record(root, &f))
        .map_err(|e| (format!("acf debt record: {e}\n"), 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: &str = "# S\n\n| SR | Text | Trace |\n|---|---|---|\n| SR-1 | a | R-1 |\n";
    const REQ: &str = "# R\n\n| R | Text |\n|---|---|\n| R-1 | b |\n";
    const MAP: &str = "[SR-1]\nchecks = [\"acf/src/x.rs#f\", \"acf/src/x.rs#g\", \"README.md\"]\n";

    fn cfg() -> Config {
        crate::config::parse("").unwrap()
    }

    fn call(root: &Path, c: &Config, a: &[&str]) -> Option<(String, u8)> {
        let args: Vec<String> = a.iter().map(|s| s.to_string()).collect();
        run(root, c, &args)
    }

    fn repo() -> std::path::PathBuf {
        crate::testutil::repo(&[
            ("solution-space/specification.md", SPEC),
            ("problem-space/requirements.md", REQ),
            ("choices.md", ""),
            ("acf/sr-map.toml", MAP),
            ("README.md", "x"),
            (
                "report.txt",
                "STALE README.md:1 | a | b\nSTALE x\n2 stale\n",
            ),
            ("ok.txt", "0 stale\n"),
            (".github/public-names.txt", "README.md\n"),
        ])
    }

    #[test]
    fn status_in_tinh_hinh() {
        let spec = "| ID | Slice | Requirements | Competency questions | Order | Status | Trace |\n|---|---|---|---|---|---|---|\n| SL-1 | a | R-1 | | 1 | open | C-1 |\n";
        let d = crate::testutil::repo(&[
            ("solution-space/specification.md", spec),
            ("problem-space/requirements.md", REQ),
            ("choices.md", ""),
            ("acf/sr-map.toml", "[SR-1]\nchecks = []\n"),
        ]);
        let (out, code) = call(&d, &cfg(), &["status"]).unwrap();
        assert_eq!(code, 0);
        assert_eq!(
            out,
            "open slice solution-space/specification.md:3 SL-1 (R-1)\nno check acf/sr-map.toml:1 SR-1\n"
        );
        crate::testutil::write(&d, &[("acf-debt.txt", "SR-7\tx.rs\tu\n")]);
        let (out, _) = call(&d, &cfg(), &["status"]).unwrap();
        assert!(
            out.ends_with("1 of them files not yet adopted (acf debt plan)\n"),
            "{out}"
        );
        assert_eq!(call(&d, &cfg(), &["status", "x"]), None);
    }

    #[test]
    fn gate_in_cong_ke_tiep() {
        let d = repo();
        let (out, code) = call(&d, &cfg(), &["gate"]).unwrap();
        assert_eq!((out.as_str(), code), ("no open slice\n", 1));
        assert_eq!(call(&d, &cfg(), &["gate", "x"]), None);
    }

    #[test]
    fn slice_show_in_lat() {
        let d = repo();
        let (out, code) = call(&d, &cfg(), &["slice", "show", "SL-1"]).unwrap();
        assert_eq!((out.as_str(), code), ("SL-1: no such slice\n", 1));
        assert_eq!(call(&d, &cfg(), &["slice", "list"]), None);
    }

    #[test]
    fn new_in_ma_ke_tiep() {
        let d = repo();
        let (out, code) = call(&d, &cfg(), &["new", "SR"]).unwrap();
        assert_eq!(code, 0);
        assert!(
            out.starts_with("SR-2 (after solution-space/specification.md:5 SR-1)\n"),
            "{out}"
        );
        assert_eq!(call(&d, &cfg(), &["new"]), None);
    }

    #[test]
    fn survey_qua_lenh() {
        let d = repo();
        let (out, code) = call(&d, &cfg(), &["survey"]).unwrap();
        assert_eq!(code, 0);
        // Không có `acf.toml` (hồ sơ ở gốc): tệp ở gốc là của dự án, không phải hồ sơ.
        assert!(
            out.contains("\nsolution-space\t1 files\tassurance-case\t"),
            "{out}"
        );
        assert!(out.starts_with(".\t"), "{out}");
        assert!(!out.starts_with(".\t5 files\tassurance-case"), "{out}");
        assert!(out.lines().next().unwrap().contains("\tproject\t"), "{out}");
    }

    #[test]
    fn import_report_qua_lenh() {
        let d = repo();
        std::fs::create_dir_all(d.join("old")).unwrap();
        std::fs::write(d.join("old/a.md"), "| BR-1 | a |\n").unwrap();
        let (out, code) = call(&d, &cfg(), &["import", "report", "old"]).unwrap();
        assert_eq!(code, 0);
        assert!(
            out.starts_with(
                "BR	1 rows	1 files	owner decides (quadrant ④, Unknowns)
"
            ),
            "{out}"
        );
        assert_eq!(call(&d, &cfg(), &["import", "report"]), None);
    }

    #[test]
    fn debt_record_khi_chua_co_r() {
        // Hồ sơ chưa có R: danh sách nợ vẫn ghi cả tệp chưa áp (SR-7, C-147).
        let d = crate::testutil::repo(&[
            ("acf.toml", "require_trace = true\n"),
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            ("solution-space.md", "x\n"),
            ("src/a.rs", "fn a() {}\n"),
        ]);
        let c = crate::config::load(&d).unwrap();
        let (out, code) = call(&d, &c, &["debt", "record"]).unwrap();
        assert_eq!(code, 0, "{out}");
        let text = std::fs::read_to_string(d.join("acf-debt.txt")).unwrap();
        assert!(text.contains("SR-7\tsrc/a.rs\t"), "{text}");
        // Sau khi ghi: không còn lỗi đỏ nào ngoài danh sách.
        let (f, _) = crate::check(&d, &c, None).unwrap();
        let (left, _) = crate::assurance_case::debt::settle(&d, f);
        assert!(
            left.iter()
                .all(|x| x.level != crate::assurance_case::proof1::Level::Red),
            "{left:?}"
        );
    }

    #[test]
    fn debt_record_ghi_lan_dau() {
        let d = repo();
        let c = crate::config::parse("dossier = \".\"").unwrap();
        let (out, code) = call(&d, &c, &["debt", "record"]).unwrap();
        assert_eq!(code, 0, "{out}");
        assert!(out.starts_with("wrote "), "{out}");
        assert!(d.join("acf-debt.txt").is_file());
        assert_eq!(call(&d, &c, &["debt", "record"]).unwrap().1, 1);
        assert_eq!(call(&d, &c, &["debt"]), None);
        let (out, code) = call(&d, &c, &["debt", "plan"]).unwrap();
        assert_eq!(code, 0, "{out}");
        // Kiểm lỗi thì không ghi gì, và không để lại tệp tạm.
        let d = repo();
        let bad = crate::config::parse("dossier = \"nowhere\"").unwrap();
        let (out, code) = call(&d, &bad, &["debt", "record"]).unwrap();
        assert_eq!(code, 2);
        assert!(out.starts_with("acf debt record: "), "{out}");
        assert!(!d.join("acf-debt.txt").exists());
    }

    #[test]
    fn lenh_khong_khop() {
        let d = repo();
        assert_eq!(call(&d, &cfg(), &["rights", "list"]), None);
        assert_eq!(call(&d, &cfg(), &["docs"]), None);
        assert_eq!(call(&d, &cfg(), &["mutants", "args"]), None);
    }

    #[test]
    fn project_doc_va_kiem() {
        let d = repo();
        let c = cfg();
        let (out, code) = call(&d, &c, &["project", "read", "SR-1"]).unwrap();
        assert_eq!(code, 0);
        assert!(out.contains("specification.md#SR-1"), "{out}");
        assert!(out.contains("acf/src/x.rs#f"), "{out}");
        let (out, code) = call(&d, &c, &["project", "read", "SR-9"]).unwrap();
        assert_eq!(
            (out.as_str(), code),
            ("SR-9: not in the project corpus\n", 1)
        );
        let a = "solution-space/specification.md#SR-1";
        assert_eq!(
            call(&d, &c, &["project", "verify", a, "a"]).unwrap(),
            ("match\n".into(), 0)
        );
        assert_eq!(
            call(&d, &c, &["project", "verify", a, "zz"]).unwrap(),
            ("no match\n".into(), 1)
        );
        assert_eq!(
            call(&d, &c, &["project", "verify", "x#Y", "a"]).unwrap().1,
            2
        );
        let (out, code) = call(&d, &c, &["project", "search", "SR-1"]).unwrap();
        assert_eq!(code, 0);
        assert!(out.contains("SR-1"), "{out}");
    }

    #[test]
    fn sr_map_theo_acf_toml() {
        let d = repo();
        crate::testutil::write(&d, &[("m.toml", "[SR-1]\nchecks = [\"a/b.py\"]\n")]);
        let c = crate::config::parse("sr_map = \"m.toml\"\n").unwrap();
        assert_eq!(
            call(&d, &c, &["mutants", "files"]).unwrap(),
            ("a/b.py\n".into(), 0)
        );
        let (out, _) = call(&d, &c, &["project", "read", "SR-1"]).unwrap();
        assert!(out.contains("a/b.py") && !out.contains("x.rs"), "{out}");
    }

    #[test]
    fn mutants_files_tron() {
        let d = repo();
        let (out, code) = call(&d, &cfg(), &["mutants", "files"]).unwrap();
        assert_eq!((out.as_str(), code), ("README.md\nacf/src/x.rs\n", 0));
    }

    #[test]
    fn docs_prompt_va_report() {
        let d = repo();
        let c = cfg();
        let (out, code) = call(&d, &c, &["docs", "prompt"]).unwrap();
        assert_eq!(code, 0);
        assert!(
            out.contains("- README.md\n") && !out.contains("CLAUDE.md"),
            "{out}"
        );
        // AGENTS.md có thì được đọc (C-148).
        std::fs::write(d.join("AGENTS.md"), "x\n").unwrap();
        let (out, _) = call(&d, &c, &["docs", "prompt"]).unwrap();
        assert!(out.contains("- README.md\n- AGENTS.md\n"), "{out}");
        let red = call(&d, &c, &["docs", "report", "report.txt"]).unwrap();
        assert_eq!(red, ("red (2 stale)\n".into(), 1));
        let green = call(&d, &c, &["docs", "report", "ok.txt"]).unwrap();
        assert_eq!(green, ("green (0 stale)\n".into(), 0));
        let none = call(&d, &c, &["docs", "report", "none.txt"]).unwrap();
        assert_eq!(none, ("cannot read none.txt\n".into(), 2));
    }

    #[test]
    fn rights_va_trace() {
        let d = repo();
        let c = cfg();
        let (out, code) = call(&d, &c, &["rights", "show", "README.md"]).unwrap();
        assert_eq!(code, 0);
        assert!(out.starts_with("The agent decides"), "{out}");
        let (out, _) = call(&d, &c, &["rights", "show", "new/x"]).unwrap();
        assert!(out.starts_with("Ask the owner"), "{out}");
        let (out, code) = call(&d, &c, &["rights", "show", "SR-1"]).unwrap();
        assert_eq!(code, 0);
        assert!(!out.starts_with("Ask the owner"), "{out}");
        let (out, code) = call(&d, &c, &["trace", "show", "R-1"]).unwrap();
        assert_eq!(code, 0);
        assert!(
            out.contains("SR-1") && out.ends_with("R-1: 6 items trace to it\n"),
            "{out}"
        );
        let (out, code) = call(&d, &c, &["trace", "show", "README.md"]).unwrap();
        assert_eq!(code, 0);
        assert!(
            out.starts_with("check acf/sr-map.toml:1  SR-1 → README.md  (R-1)\n"),
            "{out}"
        );
        assert_eq!(
            call(&d, &c, &["trace", "show", "nope.rs"]).unwrap(),
            ("nope.rs: nothing traces it to an R or a Goal\n".into(), 1)
        );
        let bad = crate::config::parse("dossier = \"nope\"\n").unwrap();
        assert_eq!(call(&d, &bad, &["rights", "show", "SR-1"]).unwrap().1, 2);
        assert_eq!(call(&d, &bad, &["trace", "show", "R-1"]).unwrap().1, 2);
    }
}
