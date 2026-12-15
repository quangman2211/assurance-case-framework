//! `acf check --base <nhánh>` (SR-31; SR-4, SR-28 cho dự án dùng `acf`; R-2, R-7):
//! tệp của chủ dự án hay bảng quyết định đổi thì phải có commit mang dòng `Choice: C-n`,
//! và mỗi dòng C được dẫn phải đủ trường trong `choices.md`.

use crate::assurance_case::proof1::{codes, Finding, Level};
use crate::choice::sr4::{choice_problems, decisions_changed};
use crate::config::Config;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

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

/// Đường dẫn tương đối với gốc dự án của một tệp trong hồ sơ.
fn in_dossier(cfg: &Config, rel: &str) -> String {
    let d = cfg.dossier.trim_end_matches('/');
    if d == "." || d.is_empty() {
        rel.to_string()
    } else {
        format!("{d}/{rel}")
    }
}

/// Các mã C trong những dòng `Choice:` của các thông điệp commit.
pub fn cited(log: &str) -> BTreeSet<String> {
    log.lines()
        .filter_map(|l| l.trim().strip_prefix("Choice:"))
        .flat_map(codes)
        .filter(|c| c.starts_with("C-"))
        .collect()
}

/// Khoá của `acf.toml` là lựa chọn của chủ dự án: SR-42, SR-47, SR-35.
fn toml_changes(toml_before: &Config, cfg: &Config) -> Vec<(&'static str, String, String)> {
    let mut changes = Vec::new();
    // Mở khoá kho, hay đổi hạn mở, là lựa chọn của chủ dự án.
    if toml_before.references_unlocked_until != cfg.references_unlocked_until {
        changes.push((
            "SR-42",
            "acf.toml".to_string(),
            "`references_unlocked_until` changed".to_string(),
        ));
    }
    // Đổi luật cách chia, hay bảng Bounded contexts, là lựa chọn của chủ dự án.
    if crate::assurance_case::partitioning::changed(toml_before, cfg) {
        changes.push((
            "SR-47",
            "acf.toml".to_string(),
            "the `partitioning_*` rules changed".to_string(),
        ));
    }
    if toml_before.methods != cfg.methods {
        changes.push((
            "SR-35",
            "acf.toml".to_string(),
            "`methods` changed".to_string(),
        ));
    }
    changes
}

/// Các bảng trong hồ sơ mà đổi thì cần lựa chọn của chủ dự án: quyết định (SR-28, SR-46,
/// SR-52) và bảng Bounded contexts. `old` đọc bản ở nhánh gốc theo đường dẫn tương
/// đối trong hồ sơ; `after` đọc bản trên đĩa theo đường dẫn từ gốc repo.
fn dossier_changes(
    cfg: &Config,
    old: &dyn Fn(&str) -> String,
    after: &dyn Fn(&str) -> String,
) -> Vec<(&'static str, String, String)> {
    let mut changes = Vec::new();
    for rel in [
        "problem-space/domain-knowledge.md",
        "problem-space.md",
        "solution-space/specification.md",
        "solution-space.md",
    ] {
        let p = in_dossier(cfg, rel);
        for k in decisions_changed(&p, &old(rel), &after(&p)) {
            changes.push(("SR-28", p.clone(), format!("{k} changed")));
        }
        for k in crate::choice::sr4::slices_moved_back(&p, &old(rel), &after(&p)) {
            changes.push(("SR-28", p.clone(), k));
        }
    }
    // Quyết định cũ không bị xoá hay sửa đè.
    for rel in crate::assurance_case::decision::DESIGN_FILES {
        let p = in_dossier(cfg, rel);
        for msg in crate::assurance_case::decision::sr46_changes(&p, &old(rel), &after(&p)) {
            changes.push(("SR-46", p.clone(), msg));
        }
        for msg in crate::assurance_case::decision::sr52_changes(&p, &old(rel), &after(&p)) {
            changes.push(("SR-52", p.clone(), msg));
        }
    }
    for rel in crate::assurance_case::decision::DESIGN_FILES {
        let p = in_dossier(cfg, rel);
        if crate::assurance_case::partitioning::bc_rows(&p, &old(rel))
            != crate::assurance_case::partitioning::bc_rows(&p, &after(&p))
        {
            changes.push((
                "SR-47",
                p.clone(),
                "the Bounded contexts table changed".to_string(),
            ));
        }
    }
    changes
}

/// Lát đổi (SR-28) mà không dòng C nào được trích (`Choice: C-n`) nhắc mã lát ấy: một lựa
/// chọn cũ không liên quan không thay được lời chốt cho chính lát này. (tệp, mã lát).
fn unchosen_slices(
    changes: &[(&'static str, String, String)],
    cited: &BTreeSet<String>,
    choices: &str,
) -> BTreeSet<(String, String)> {
    let said: BTreeSet<String> = choices
        .lines()
        .filter(|l| {
            let id = l
                .trim_start_matches('|')
                .split('|')
                .next()
                .unwrap_or("")
                .trim();
            cited.contains(id)
        })
        .flat_map(codes)
        .collect();
    changes
        .iter()
        .filter(|(sr, _, _)| *sr == "SR-28")
        .flat_map(|(_, file, what)| {
            codes(what)
                .into_iter()
                .filter(|c| c.starts_with("SL-"))
                .map(move |c| (file.clone(), c))
        })
        .filter(|(_, c)| !said.contains(c))
        .collect()
}

/// Chạy cho các commit từ điểm rẽ với `base` tới HEAD.
pub fn run(root: &Path, cfg: &Config, base: &str) -> Result<Vec<Finding>, String> {
    let mb = git(root, &["merge-base", base, "HEAD"])?.trim().to_string();
    // So theo dòng, bỏ khác biệt LF và CRLF giữa bản trong git và bản trên đĩa.
    let lf = |s: String| s.replace("\r\n", "\n");
    let before = |p: &str| lf(git(root, &["show", &format!("{mb}:{p}")]).unwrap_or_default());
    let after = |p: &str| lf(std::fs::read_to_string(root.join(p)).unwrap_or_default());
    // Bản cũ của một tệp trong hồ sơ đọc theo `dossier` của nhánh gốc: dời hồ sơ thì tệp
    // vẫn so với chính nó, không thành tệp mới.
    // Tệp không có ở chỗ cũ (nhánh gốc chưa có tệp, hay chưa có `acf.toml`) thì đọc chỗ mới.
    let toml_before = crate::config::parse(&before("acf.toml")).unwrap_or_default();
    let old = |rel: &str| {
        let t = before(&in_dossier(&toml_before, rel));
        if t.is_empty() {
            before(&in_dossier(cfg, rel))
        } else {
            t
        }
    };
    let mut changes: Vec<(&'static str, String, String)> = Vec::new();
    for f in &cfg.owner_files {
        if before(f) != after(f) {
            changes.push(("SR-4", f.clone(), format!("{f} changed")));
        }
    }
    // Bật hay bỏ một gói phương pháp là lựa chọn của chủ dự án.
    changes.extend(toml_changes(&toml_before, cfg));
    changes.extend(dossier_changes(cfg, &old, &after));
    // Luật mới không vào thứ đang bị thay, ở mọi dự án khai `sr_map`.
    if let Some(m) = &cfg.sr_map {
        let reps = crate::assurance_case::proof1::Dossier::load(&root.join(&cfg.dossier))
            .map(|d| crate::assurance_case::decision::open_replacees(&d))
            .unwrap_or_default();
        for (_, t) in crate::trace::sr53_new(&before(m), &after(m), &reps) {
            changes.push((
                "SR-53",
                m.clone(),
                format!("new check `{t}` goes into something being replaced (an open Parallel changes row)"),
            ));
        }
    }
    let cited = cited(&git(root, &["log", "--format=%B", &format!("{mb}..HEAD")])?);
    let choices_path = in_dossier(cfg, "choices.md");
    let f = |sr, file: &str, msg: String| Finding {
        sr,
        file: PathBuf::from(file),
        line: 1,
        level: Level::Red,
        msg,
        fix: None,
    };
    let mut out = Vec::new();
    if cited.is_empty() {
        for (sr, file, what) in &changes {
            let mut x = f(
                sr,
                file,
                format!("{what} but no commit has a `Choice: C-n` line"),
            );
            if *sr == "SR-42" {
                x.fix = Some(format!(
                    "add a commit whose message has the line \"Choice: C-n\" for the owner's choice in {choices_path}, or revert references_unlocked_until in acf.toml"
                ));
            }
            out.push(x);
        }
    }
    let ledger = in_dossier(cfg, crate::choice::statements::LEDGER);
    let (cb, lb) = (old("choices.md"), old(crate::choice::statements::LEDGER));
    let (ca, la) = (after(&choices_path), after(&ledger));
    for (sr, file, msg) in crate::choice::statements::base_changes(
        root,
        (&choices_path, &ledger),
        (&cb, &lb),
        (&ca, &la),
        &cited,
    ) {
        out.push(f(sr, &file, msg));
    }
    let choices = after(&choices_path);
    for c in &cited {
        for p in choice_problems(&choices, c) {
            out.push(f("SR-4", &choices_path, p));
        }
    }
    if !cited.is_empty() {
        for (file, slice) in unchosen_slices(&changes, &cited, &choices) {
            out.push(f(
                "SR-28",
                &file,
                format!("{slice} changed but no cited choice mentions {slice}"),
            ));
        }
    }
    if cited.is_empty() {
        out.extend(crate::choice::sr4::sr21_base(
            &in_dossier(cfg, crate::choice::sr4::SPEC),
            &old(crate::choice::sr4::SPEC),
            &after(&in_dossier(cfg, crate::choice::sr4::SPEC)),
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{git as g, repo, write};

    const CH: &str = "| ID | Choice | `actionOption` | Tradeoffs | `Recommendation` | `agent` | `endTime` |\n|---|---|---|---|---|---|---|\n| C-1 | x | a; b | t | a | owner | 13/12/2026 |\n";
    const DD: &str = "| ID | Decision | Status |\n|---|---|---|\n| D-1 | dùng A | accepted |\n";
    const SD: &str = "| ID | Subdomain | Type (core, supporting, generic) |\n|---|---|---|\n| SD-1 | a | core |\n";

    fn cfg() -> Config {
        Config {
            present: true,
            dossier: "docs".into(),
            owner_files: vec![
                "docs/choices.md".into(),
                "docs/problem-space/requirements.md".into(),
            ],
            ..Config::default()
        }
    }

    fn pr(files: &[(&str, &str)], msg: &str) -> Vec<Finding> {
        let d = repo(&[
            ("docs/choices.md", CH),
            ("docs/problem-space/requirements.md", "r\n"),
            ("docs/problem-space/domain-knowledge.md", SD),
            ("docs/solution-space/design.md", DD),
        ]);
        g(&d, &["checkout", "-q", "-b", "pr"]);
        write(&d, files);
        write(&d, &[("other.txt", msg)]);
        g(&d, &["add", "-A"]);
        g(&d, &["commit", "-q", "-m", msg]);
        run(&d, &cfg(), "base").unwrap()
    }

    #[test]
    fn doi_cho_ho_so_thi_so_voi_cho_cu() {
        let d = repo(&[
            ("choices.md", CH),
            ("solution-space/design.md", DD),
            ("problem-space/domain-knowledge.md", SD),
        ]);
        g(&d, &["checkout", "-q", "-b", "pr"]);
        std::fs::create_dir_all(d.join("docs")).unwrap();
        for f in ["choices.md", "solution-space", "problem-space"] {
            g(&d, &["mv", f, &format!("docs/{f}")]);
        }
        write(&d, &[("acf.toml", "dossier = \"docs\"\n")]);
        g(&d, &["add", "-A"]);
        g(&d, &["commit", "-q", "-m", "dời"]);
        let cfg = crate::config::load(&d).unwrap();
        let f = run(&d, &cfg, "base").unwrap();
        assert!(f.is_empty(), "nội dung không đổi thì không báo: {f:?}");
        // Sửa đè D-1 khi dời thì vẫn bị bắt.
        write(
            &d,
            &[(
                "docs/solution-space/design.md",
                &DD.replace("dùng A", "dùng B"),
            )],
        );
        g(&d, &["commit", "-q", "-am", "sửa"]);
        let f = run(&d, &cfg, "base").unwrap();
        assert!(f.iter().any(|x| x.sr == "SR-46"), "{f:?}");
    }

    #[test]
    fn crlf_tren_dia_khong_tinh_la_doi() {
        let crlf = CH.replace('\n', "\r\n");
        assert!(pr(&[("docs/choices.md", &crlf)], "x").is_empty());
        let f = pr(&[("docs/choices.md", &crlf.replace("| x |", "| y |"))], "x");
        assert!(f.iter().any(|x| x.sr == "SR-4"), "{f:?}");
    }

    #[test]
    fn sr21_sr53_nhu_checks_sr4() {
        let pc = "| ID | Replacee | Replacer | Rationale | Closes with | Status |\n|---|---|---|---|---|---|\n| PC-1 | acf/src/old.rs | x | C-1 | SL-1 | open |\n";
        let spec = "| ID | System requirement | Trace |\n|---|---|---|\n| SR-1 | a | R-1 |\n";
        let d = repo(&[
            ("choices.md", CH),
            ("problem-space.md", ""),
            ("solution-space.md", pc),
            ("solution-space/specification.md", spec),
            ("acf/sr-map.toml", "[SR-1]\nchecks = []\n"),
        ]);
        g(&d, &["checkout", "-q", "-b", "pr"]);
        write(
            &d,
            &[
                (
                    "acf/sr-map.toml",
                    "[SR-1]\nchecks = [\"acf/src/old.rs#f\"]\n",
                ),
                (
                    "solution-space/specification.md",
                    &spec.replace("| a |", "| b |"),
                ),
            ],
        );
        g(&d, &["commit", "-q", "-am", "đổi"]);
        let srs = |f: Vec<Finding>| f.iter().map(|x| (x.sr, x.level)).collect::<Vec<_>>();
        let cfg = Config {
            sr_map: Some("acf/sr-map.toml".into()),
            ..Config::default()
        };
        // SR-53 xét mọi dự án có `sr_map`, không cần code `acf`.
        assert_eq!(
            srs(run(&d, &cfg, "base").unwrap()),
            vec![("SR-53", Level::Red), ("SR-21", Level::Mark)]
        );
        assert_eq!(
            srs(run(&d, &Config::default(), "base").unwrap()),
            vec![("SR-21", Level::Mark)],
            "không khai `sr_map` thì không xét SR-53"
        );
        g(
            &d,
            &["commit", "-q", "--allow-empty", "-m", "c\n\nChoice: C-1"],
        );
        assert!(srs(run(&d, &cfg, "base").unwrap()).is_empty());
    }

    #[test]
    fn sr46_quyet_dinh_cu() {
        let new = DD.replace("dùng A", "dùng B");
        let f = pr(&[("docs/solution-space/design.md", &new)], "đổi");
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].sr, f[0].file.clone()),
            ("SR-46", PathBuf::from("docs/solution-space/design.md"))
        );
        assert!(f[0].msg.starts_with("D-1: Decision was rewritten"));
        assert!(pr(
            &[("docs/solution-space/design.md", &new)],
            "đổi\n\nChoice: C-1"
        )
        .is_empty());
    }

    #[test]
    fn sr52_dong_pc_mo() {
        let pc = "| ID | Replacee | Closes with | Status |\n|---|---|---|---|\n| PC-1 | a | SL-1 | open |\n";
        let new = format!("{DD}\n{pc}");
        let d = repo(&[
            ("docs/choices.md", CH),
            ("docs/solution-space/design.md", &new),
        ]);
        g(&d, &["checkout", "-q", "-b", "pr"]);
        write(&d, &[("docs/solution-space/design.md", DD)]);
        g(&d, &["commit", "-q", "-am", "bỏ PC-1"]);
        let f = run(&d, &cfg(), "base").unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].sr, "SR-52");
        assert!(f[0].msg.starts_with("open PC-1 was removed"));
    }

    #[test]
    fn so_loi_chi_them() {
        let st = "| ID | Date | Attributed to | Type | Text | Parent item |\n|---|---|---|---|---|---|\n| ST-1 | 1/1 | owner | proposal | a | |\n| ST-2 | 1/1 | owner | proposal | b | |\n";
        let p = "docs/problem-space/stakeholder-statements.md";
        let base = repo(&[("docs/choices.md", CH), (p, st)]);
        g(&base, &["checkout", "-q", "-b", "pr"]);
        write(&base, &[(p, &st.replace("| a |", "| A |"))]);
        g(&base, &["commit", "-q", "-am", "x\n\nChoice: C-1"]);
        let f = run(&base, &cfg(), "base").unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].sr, f[0].file.display().to_string()),
            ("SR-48", p.to_string())
        );
        assert!(f[0].msg.starts_with("ST-1 was changed"));
    }

    #[test]
    fn sr47_doi_luat_chia_thu_muc() {
        let toml = "partitioning_roots = [\"src\"]\n";
        let bc = "| ID | Bounded context |\n|---|---|\n| BC-1 | billing |\n";
        let base = repo(&[
            ("docs/choices.md", CH),
            ("acf.toml", toml),
            ("docs/solution-space/design.md", bc),
        ]);
        g(&base, &["checkout", "-q", "-b", "pr"]);
        write(
            &base,
            &[
                ("acf.toml", "partitioning_roots = [\"lib\"]\n"),
                (
                    "docs/solution-space/design.md",
                    &bc.replace("billing", "utils"),
                ),
            ],
        );
        g(&base, &["commit", "-q", "-am", "đổi"]);
        let mut c = cfg();
        c.partitioning_roots = vec!["lib".into()];
        let f = run(&base, &c, "base").unwrap();
        let got: Vec<(&str, String)> = f
            .iter()
            .map(|x| (x.sr, x.file.display().to_string()))
            .collect();
        assert_eq!(
            got,
            vec![
                ("SR-47", "acf.toml".into()),
                ("SR-47", "docs/solution-space/design.md".into())
            ]
        );
        assert!(f[0].msg.starts_with("the `partitioning_*` rules changed"));
        assert!(f[1].msg.starts_with("the Bounded contexts table changed"));
        g(
            &base,
            &["commit", "-q", "--allow-empty", "-m", "x\n\nChoice: C-1"],
        );
        assert!(run(&base, &c, "base").unwrap().is_empty());
    }

    #[test]
    fn tep_cua_chu_du_an() {
        let f = pr(&[("docs/problem-space/requirements.md", "r2\n")], "đổi");
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].sr, f[0].file.clone()),
            ("SR-4", PathBuf::from("docs/problem-space/requirements.md"))
        );
        assert!(f[0].msg.contains("no commit has a `Choice: C-n` line"));
        assert!(pr(
            &[("docs/problem-space/requirements.md", "r2\n")],
            "đổi\n\nChoice: C-1"
        )
        .is_empty());
        assert!(pr(&[], "không đổi gì").is_empty());
    }

    #[test]
    fn lat_ve_planned_can_choice() {
        let spec = |s: &str| {
            format!("| ID | Slice | Requirements | Competency questions | Order | Status | Trace |\n|---|---|---|---|---|---|---|\n| SL-1 | a | R-1 | | 1 | {s} | C-1 |\n")
        };
        let run_pr = |msg: &str| {
            let ch = format!("{CH}| C-2 | lùi SL-1 | a; b | t | a | owner | 13/12/2026 |\n");
            let d = repo(&[
                ("docs/choices.md", &ch),
                ("docs/solution-space/specification.md", &spec("open")),
            ]);
            g(&d, &["checkout", "-q", "-b", "pr"]);
            write(
                &d,
                &[("docs/solution-space/specification.md", &spec("planned"))],
            );
            g(&d, &["commit", "-qam", msg]);
            run(&d, &cfg(), "base").unwrap()
        };
        let f = run_pr("đổi");
        assert!(
            f.iter().any(|x| x.sr == "SR-28"
                && x.level == Level::Red
                && x.msg.contains("slice SL-1 moved back from open to planned")),
            "{f:?}"
        );
        // Trích một lựa chọn cũ không nhắc lát này: vẫn đỏ.
        let f = run_pr("đổi\n\nChoice: C-1");
        assert!(
            f.iter().any(|x| x.sr == "SR-28"
                && x.level == Level::Red
                && x.msg == "SL-1 changed but no cited choice mentions SL-1"),
            "{f:?}"
        );
        assert!(run_pr("đổi\n\nChoice: C-2")
            .iter()
            .all(|x| x.level != Level::Red));
    }

    #[test]
    fn bang_quyet_dinh_va_dong_c() {
        let f = pr(
            &[(
                "docs/problem-space/domain-knowledge.md",
                &SD.replace("core", "generic"),
            )],
            "đổi",
        );
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].sr, f[0].file.clone()),
            (
                "SR-28",
                PathBuf::from("docs/problem-space/domain-knowledge.md")
            )
        );
        let f = pr(&[], "x\n\nChoice: C-9");
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].sr, f[0].msg.as_str()),
            ("SR-4", "C-9 is not in choices.md")
        );
        assert_eq!(f[0].file, PathBuf::from("docs/choices.md"));
    }

    #[test]
    fn duong_dan_va_loi() {
        assert_eq!(in_dossier(&Config::default(), "choices.md"), "choices.md");
        assert_eq!(in_dossier(&cfg(), "choices.md"), "docs/choices.md");
        assert_eq!(
            in_dossier(
                &Config {
                    dossier: "d/".into(),
                    ..Config::default()
                },
                "x"
            ),
            "d/x"
        );
        assert_eq!(
            cited("a\n  Choice: C-1, C-2\nChoice: R-1\n"),
            ["C-1", "C-2"].iter().map(|s| s.to_string()).collect()
        );
        let d = crate::testutil::dir(&[]);
        assert!(run(&d, &cfg(), "base").is_err());
    }

    #[test]
    fn doi_methods_can_choice() {
        let mut c = cfg();
        c.methods = vec!["ddd".into()];
        let d = repo(&[
            ("docs/choices.md", CH),
            ("docs/problem-space/requirements.md", "r\n"),
        ]);
        g(&d, &["checkout", "-q", "-b", "pr"]);
        write(&d, &[("acf.toml", "methods = [\"ddd\"]\n")]);
        g(&d, &["add", "-A"]);
        g(&d, &["commit", "-q", "-m", "bật gói"]);
        let f = run(&d, &c, "base").unwrap();
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(
            (f[0].sr, f[0].file.clone()),
            ("SR-35", PathBuf::from("acf.toml"))
        );
        g(
            &d,
            &["commit", "-q", "--allow-empty", "-m", "x\n\nChoice: C-1"],
        );
        assert!(run(&d, &c, "base").unwrap().is_empty());
        // Không đổi methods: không báo.
        assert!(run(&d, &c, "pr").unwrap().is_empty());
    }

    #[test]
    fn doi_han_mo_khoa_can_choice() {
        let mut c = cfg();
        c.references_unlocked_until = Some("2026-12-20".into());
        let d = repo(&[
            ("docs/choices.md", CH),
            ("docs/problem-space/requirements.md", "r\n"),
        ]);
        g(&d, &["checkout", "-q", "-b", "pr"]);
        write(
            &d,
            &[("acf.toml", "references_unlocked_until = \"2026-12-20\"\n")],
        );
        g(&d, &["add", "-A"]);
        g(&d, &["commit", "-q", "-m", "mở khoá"]);
        let f = run(&d, &c, "base").unwrap();
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].sr, "SR-42");
        assert_eq!(
            f[0].fix.as_deref(),
            Some("add a commit whose message has the line \"Choice: C-n\" for the owner's choice in docs/choices.md, or revert references_unlocked_until in acf.toml")
        );
        g(
            &d,
            &["commit", "-q", "--allow-empty", "-m", "x\n\nChoice: C-1"],
        );
        assert!(run(&d, &c, "base").unwrap().is_empty());
    }
}
