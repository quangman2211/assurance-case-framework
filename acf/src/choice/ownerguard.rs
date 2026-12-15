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
    rels: &BTreeSet<String>,
    old: &dyn Fn(&str) -> String,
    after: &dyn Fn(&str) -> String,
) -> Vec<(&'static str, String, String)> {
    let mut changes = Vec::new();
    for rel in rels {
        let p = in_dossier(cfg, rel);
        for k in decisions_changed(&p, &old(rel), &after(&p)) {
            changes.push(("SR-28", p.clone(), format!("{k} changed")));
        }
    }
    // Lát lùi về `planned`, hay R rời lát đã bắt đầu: xét gộp mọi tệp, để bảng Slices dời tệp,
    // lát đổi mã hay bị bỏ vẫn thấy.
    let olds: Vec<(String, String)> = rels.iter().map(|r| (in_dossier(cfg, r), old(r))).collect();
    let news: Vec<(String, String)> = rels
        .iter()
        .map(|r| (in_dossier(cfg, r), after(&in_dossier(cfg, r))))
        .collect();
    let o: Vec<(&str, &str)> = olds.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let n: Vec<(&str, &str)> = news.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    for (file, msg) in crate::choice::sr4::slice_moves(&o, &n) {
        changes.push(("SR-28", file, msg));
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

/// Thay đổi lát làm Proof 1 bỏ qua một R (lát lùi về `planned`, hay R rời lát đã bắt đầu)
/// mà không dòng C nào được trích (`Choice: C-n`) nhắc cùng lúc mã lát và một R của thay đổi
/// ấy: một lựa chọn cũ chỉ nhắc mã lát (như chốt thứ tự lát) không thay được lời chốt này.
/// Thêm lát hay đổi thứ tự lát không cần điều này: lời chốt của chủ dự án thường viết bằng R,
/// còn mã lát do agent đặt. (tệp, thay đổi).
fn unchosen_slices(
    changes: &[(&'static str, String, String)],
    cited: &BTreeSet<String>,
    choices: &str,
) -> BTreeSet<(String, String)> {
    let rows: Vec<BTreeSet<String>> = choices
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
        .map(|l| codes(l).into_iter().collect())
        .collect();
    changes
        .iter()
        .filter(|(sr, _, what)| {
            *sr == "SR-28" && (what.contains(" moved back from ") || what.contains(" left slice "))
        })
        .filter(|(_, _, what)| {
            let cs = codes(what);
            let sl: Vec<&String> = cs.iter().filter(|c| c.starts_with("SL-")).collect();
            let rs: Vec<&String> = cs.iter().filter(|c| c.starts_with("R-")).collect();
            !rows.iter().any(|row| {
                sl.iter().all(|s| row.contains(*s))
                    && (rs.is_empty() || rs.iter().any(|r| row.contains(*r)))
            })
        })
        .map(|(_, file, what)| (file.clone(), what.clone()))
        .collect()
}

/// Tệp `.md` của hồ sơ (tương đối với thư mục hồ sơ) mà SR-28 đọc. Đọc cùng tập tệp với
/// Proof 1: mọi `.md` trong `problem-space/`, `solution-space/`, ở nhánh gốc `mb` (theo hồ sơ
/// cũ) và bây giờ, không chỉ bốn tệp tên cố định.
fn dossier_files(root: &Path, cfg: &Config, toml_before: &Config, mb: &str) -> BTreeSet<String> {
    let mut rels: BTreeSet<String> = [
        "choices.md",
        "architecture-characteristics.md",
        "problem-space/domain-knowledge.md",
        "problem-space.md",
        "solution-space/specification.md",
        "solution-space.md",
    ]
    .into_iter()
    .map(str::to_string)
    .collect();
    for layer in ["problem-space", "solution-space"] {
        let old_dir = in_dossier(toml_before, layer);
        let listed = git(
            root,
            &["ls-tree", "--name-only", mb, "--", &format!("{old_dir}/")],
        )
        .unwrap_or_default();
        rels.extend(listed.lines().filter_map(|p| {
            let name = p.rsplit('/').next()?;
            name.ends_with(".md").then(|| format!("{layer}/{name}"))
        }));
        if let Ok(rd) = std::fs::read_dir(root.join(in_dossier(cfg, layer))) {
            rels.extend(rd.flatten().filter_map(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                name.ends_with(".md").then(|| format!("{layer}/{name}"))
            }));
        }
    }
    rels
}

/// SR-71 (C-154): dòng SR bị bỏ hay đổi chữ mà không dòng C được trích (`Choice:`) nào
/// đủ điều kiện SR-4 và nhắc mã SR ấy thì đỏ ở dòng ấy.
fn sr71(
    spec: &str,
    before: &str,
    after: &str,
    cited: &BTreeSet<String>,
    choices: &str,
) -> Vec<Finding> {
    let backs = |sr: &str| {
        cited.iter().any(|c| {
            crate::choice::sr4::choice_problems(choices, c).is_empty()
                && crate::choice::sr4::choice_row(choices, c)
                    .is_some_and(|row| codes(&row).iter().any(|x| x == sr))
        })
    };
    // `<!--` không đóng che cả phần sau khỏi so sánh: báo riêng, để lời báo "removed" của
    // các SR phía sau không làm hiểu sai.
    let unclosed = crate::choice::sr4::unclosed_comment(after).map(|line| Finding {
        sr: "SR-71",
        file: PathBuf::from(spec),
        line,
        level: Level::Red,
        msg: format!("the comment opened (`<!--`) at line {line} is never closed, so SR-71 cannot read the lines after it"),
        fix: Some("close the comment with `-->`, or put `<!--` inside backticks if it is text".into()),
    });
    unclosed
        .into_iter()
        .chain(crate::choice::sr4::sr_text_changes(before, after)
        .into_iter()
        .filter(|(sr, _)| !backs(sr))
        .map(|(sr, line)| Finding {
            sr: "SR-71",
            file: PathBuf::from(spec),
            line,
            level: Level::Red,
            msg: format!("{sr} removed or its text changed, but no cited choice (`Choice: C-n`) names {sr}"),
            fix: Some(format!("add a commit whose message has the line \"Choice: C-n\" for an owner's choice that names {sr}, or restore the text of {sr}")),
        }))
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
    let rels = dossier_files(root, cfg, &toml_before, &mb);
    changes.extend(dossier_changes(cfg, &rels, &old, &after));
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
    let spec = in_dossier(cfg, crate::choice::sr4::SPEC);
    let (sb, sa) = (old(crate::choice::sr4::SPEC), after(&spec));
    // Khoá bật ở nhánh gốc vẫn giữ: PR tắt khoá không tắt luật trong chính PR ấy.
    if cfg.sr_change_needs_choice || toml_before.sr_change_needs_choice {
        out.extend(sr71(&spec, &sb, &sa, &cited, &choices));
    }
    if !cited.is_empty() {
        for (file, what) in unchosen_slices(&changes, &cited, &choices) {
            out.push(f(
                "SR-28",
                &file,
                format!("{what}, but no cited choice names both the slice and its requirement"),
            ));
        }
    }
    if cited.is_empty() {
        out.extend(crate::choice::sr4::sr21_base(&spec, &sb, &sa));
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
    fn sr71_doi_dong_sr_can_choice() {
        const SPEC: &str = "docs/solution-space/specification.md";
        const H: &str =
            "| ID | Framework phải | Phenomena | Trace | Check |\n|---|---|---|---|---|\n";
        let spec = format!("# S\n\n{H}| SR-1 | luật một | PH-1 | R-1 | x |\n| SR-2 | luật hai | PH-1 | R-1 | x |\n");
        // C-2 nhắc SR-1; C-3 nhắc SR-1 nhưng thiếu `endTime`; C-4 nhắc SR-2.
        let ch = format!(
            "{CH}| C-2 | đổi SR-1 | a; b | t | a | owner | 13/12/2026 |\n| C-3 | đổi SR-1 | a; b | t | a | owner | |\n| C-4 | bỏ SR-2 | a; b | t | a | owner | 13/12/2026 |\n"
        );
        let run_pr = |after: &str, msg: &str, on: bool| {
            let d = repo(&[("docs/choices.md", &ch), (SPEC, &spec)]);
            g(&d, &["checkout", "-q", "-b", "pr"]);
            write(&d, &[(SPEC, after)]);
            g(&d, &["commit", "-qam", msg]);
            let c = Config {
                sr_change_needs_choice: on,
                ..cfg()
            };
            run(&d, &c, "base")
                .unwrap()
                .into_iter()
                .filter(|f| f.sr == "SR-71")
                .map(|f| (f.line, f.msg))
                .collect::<Vec<_>>()
        };
        let doi = spec.replace("luật một", "luật một, nới");
        let f = run_pr(&doi, "đổi", true);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].0, 5);
        assert!(f[0].1.starts_with("SR-1 removed or its text changed"));
        // C-1 không nhắc SR-1; C-3 nhắc nhưng thiếu trường: vẫn đỏ.
        assert_eq!(run_pr(&doi, "đổi\n\nChoice: C-1", true).len(), 1);
        assert_eq!(run_pr(&doi, "đổi\n\nChoice: C-3", true).len(), 1);
        assert!(run_pr(&doi, "đổi\n\nChoice: C-2", true).is_empty());
        // Không bật khoá thì không xét.
        assert!(run_pr(&doi, "đổi", false).is_empty());
        // Bỏ SR-2: đỏ ở dòng 1 tới khi có lời chốt nhắc SR-2.
        let bo = spec.replace("| SR-2 | luật hai | PH-1 | R-1 | x |\n", "");
        let f = run_pr(&bo, "bỏ", true);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].0, 1);
        assert!(f[0].1.starts_with("SR-2 "));
        assert!(run_pr(&bo, "bỏ\n\nChoice: C-4", true).is_empty());
        // Đổi cột khác, thêm SR, dời dòng giữ chữ: không cần.
        let khac = spec.replace("| R-1 | x |\n| SR-2", "| R-1, C-9 | y |\n| SR-2");
        assert!(run_pr(&khac, "trace", true).is_empty());
        let them = format!("{spec}| SR-3 | luật ba | PH-1 | R-1 | x |\n");
        assert!(run_pr(&them, "thêm", true).is_empty());
        let doi_cho = format!("# S\n\n## A\n\n{H}| SR-2 | luật hai | PH-1 | R-1 | x |\n\n## B\n\n{H}| SR-1 | luật một | PH-1 | R-1 | x |\n");
        assert!(run_pr(&doi_cho, "dời", true).is_empty());
    }

    #[test]
    fn sr71_khong_ne_duoc() {
        const SPEC: &str = "docs/solution-space/specification.md";
        const H: &str =
            "| ID | Framework phải | Phenomena | Trace | Check |\n|---|---|---|---|---|\n";
        let spec = format!("# S\n\n{H}| SR-1 | luật một | PH-1 | R-1 | x |\n");
        let run_pr = |after: &str, msg: &str, toml_after: &str| {
            let d = repo(&[
                ("docs/choices.md", CH),
                (SPEC, &spec),
                ("acf.toml", "sr_change_needs_choice = true\n"),
            ]);
            g(&d, &["checkout", "-q", "-b", "pr"]);
            write(&d, &[(SPEC, after), ("acf.toml", toml_after)]);
            g(&d, &["commit", "-qam", msg]);
            let c = crate::config::parse(toml_after).unwrap();
            let c = Config {
                dossier: "docs".into(),
                ..c
            };
            run(&d, &c, "base")
                .unwrap()
                .into_iter()
                .filter(|f| f.sr == "SR-71")
                .map(|f| f.line)
                .collect::<Vec<_>>()
        };
        let on = "sr_change_needs_choice = true\n";
        let doi = spec.replace("luật một", "luật một, nới");
        // Chép dòng cũ vào một bảng phụ (kể cả trong comment) không che dòng đã đổi.
        let che = format!("{doi}\n<!--\n{H}| SR-1 | luật một | PH-1 | R-1 | x |\n-->\n");
        assert_eq!(run_pr(&che, "đổi", on), vec![5]);
        // Hai dòng trùng mã, một dòng đổi chữ: đỏ ở dòng đổi.
        let trung = format!("{spec}| SR-1 | luật một, nới | PH-1 | R-1 | x |\n");
        assert_eq!(run_pr(&trung, "đổi", on), vec![6]);
        // Đổi hoa thường hay khoảng trắng giữa chữ cũng là đổi chữ.
        assert_eq!(
            run_pr(&spec.replace("luật một", "Luật  một"), "đổi", on),
            vec![5]
        );
        // Đổi mã SR: mã cũ mất nên đỏ.
        assert_eq!(
            run_pr(&spec.replace("SR-1 ", "SR-9 "), "đổi mã", on),
            vec![1]
        );
        // Choice trỏ tới dòng C không có: vẫn đỏ.
        assert_eq!(run_pr(&doi, "đổi\n\nChoice: C-7", on), vec![5]);
        // Chỉ còn trong comment là đã bỏ.
        let cm = spec.replace(
            "| SR-1 | luật một | PH-1 | R-1 | x |\n",
            "<!-- | SR-1 | luật một | PH-1 | R-1 | x | -->\n",
        );
        assert_eq!(run_pr(&cm, "bỏ", on), vec![1]);
        // PR tắt khoá: luật vẫn chạy theo khoá ở nhánh gốc.
        assert_eq!(run_pr(&doi, "đổi", ""), vec![5]);
    }

    #[test]
    fn sr71_comment_trong_code() {
        use crate::choice::sr4::{sr_text_changes, unclosed_comment};
        const H: &str = "| A | x |\n|---|---|\n";
        let rows = |a: &str, b: &str, c: &str| {
            format!("{H}| SR-1 | {a} |\n| SR-2 | {b} |\n| SR-3 | {c} |\n")
        };
        // Các cặp `<!--` … `-->` hiện thành chữ trên trang không che SR-2 (review #202, #207).
        for (a, c) in [
            ("`<!--`", "`-->`"),
            ("``a ` <!--``", "``-->``"),
            ("x <!--", "-->"),
            ("x \\<!--", "--\\>"),
        ] {
            assert_eq!(
                sr_text_changes(&rows(a, "hai", c), &rows(a, "HAI", c)),
                vec![("SR-2".into(), 4)],
                "{a}"
            );
        }
        // Đoạn văn, code thụt lề và code fence quanh bảng cũng vậy.
        for (open, close) in [
            ("Ghi chú <!-- nháp\n\n", "\nhết nháp -->\n"),
            ("    <!--\n\n", "\n    -->\n"),
            ("```\n<!--\n```\n", "```\n-->\n```\n"),
            ("~~~~\n<!--\n~~~~\n", ""),
        ] {
            let text = |b: &str| format!("{open}{H}| SR-2 | {b} |\n{close}");
            let line = open.matches('\n').count() + 3;
            assert_eq!(
                sr_text_changes(&text("hai"), &text("HAI")),
                vec![("SR-2".into(), line)],
                "{open}"
            );
            assert_eq!(unclosed_comment(&text("hai")), None, "{open}");
        }
        // Khối comment ở cột đầu thì che: luật chỉ còn trong comment là đã bỏ.
        let hidden = format!("{H}| SR-1 | một |\n| SR-3 | ba |\n<!--\n| SR-2 | hai |\n-->\n");
        assert_eq!(
            sr_text_changes(&rows("một", "hai", "ba"), &hidden),
            vec![("SR-2".into(), 1)]
        );
        // Dời luật vào comment mà cách hẹp giữ chữ (thụt lề, danh sách, `<div>`, đoạn văn):
        // trang không hiện, nên là bỏ (review #207 lần 2).
        let base = rows("một", "hai", "ba");
        let moved = |open: &str, close: &str| {
            format!("{H}| SR-1 | một |\n| SR-3 | ba |\n\n{open}\n| ID | Luật |\n|---|---|\n| SR-2 | hai |\n{close}\n")
        };
        for (open, close) in [
            (" <!--", " -->"),
            ("   <!--", "   -->"),
            ("- Nháp <!--", "  -->"),
            ("<div><!--", "--></div>"),
            ("Nháp <!-- cũ", "hết -->"),
        ] {
            assert_eq!(
                sr_text_changes(&base, &moved(open, close)),
                vec![("SR-2".into(), 1)],
                "{open}"
            );
        }
        assert!(sr_text_changes(&moved(" <!--", " -->"), &moved(" <!--", " -->")).is_empty());
        // Khối comment không đóng: báo riêng ở dòng mở, rồi các SR sau nó là bỏ.
        let base = rows("một", "hai", "ba");
        let after = format!("{H}| SR-1 | một |\n<!-- x\n| SR-2 | hai |\n| SR-3 | ba |\n");
        assert_eq!(unclosed_comment(&after), Some(4));
        let f = sr71("spec.md", &base, &after, &BTreeSet::new(), "");
        assert!(f[0].msg.contains("line 4 is never closed"), "{}", f[0].msg);
        assert_eq!(f.iter().map(|f| f.line).collect::<Vec<_>>(), vec![4, 1, 1]);
        assert!(sr71("spec.md", &base, &base, &BTreeSet::new(), "").is_empty());
    }

    #[test]
    fn sr71_trung_ma_o_nhanh_goc() {
        let two = "| A | x |\n|---|---|\n| SR-1 | một |\n| SR-1 | hai |\n";
        let ch = |after: &str| crate::choice::sr4::sr_text_changes(two, after);
        // Đổi một dòng thành chữ của dòng kia, hay xoá một dòng: chữ cũ mất, đỏ.
        assert_eq!(
            ch("| A | x |\n|---|---|\n| SR-1 | một |\n| SR-1 | một |\n"),
            vec![("SR-1".into(), 1)]
        );
        assert_eq!(
            ch("| A | x |\n|---|---|\n| SR-1 | hai |\n"),
            vec![("SR-1".into(), 1)]
        );
        assert!(ch(two).is_empty());
        // Bỏ comment mà giữ số dòng: dòng đổi chữ vẫn báo đúng dòng.
        assert_eq!(
            crate::choice::sr4::sr_text_changes(
                "| A | x |\n|---|---|\n| SR-1 | một |\n",
                "<!-- a\nb -->\n| A | x |\n|---|---|\n| SR-1 | ba |\n"
            ),
            vec![("SR-1".into(), 5)]
        );
        assert!(crate::choice::sr4::sr_text_changes(
            "| A | x |\n|---|---|\n| SR-1 | một |\n",
            "| A | x |\n|---|---|\n<!-- c -->| SR-1 | một |\n"
        )
        .is_empty());
        // Chỉ dòng mang mã SR mới tính: bỏ dòng K-1 không phải bỏ luật.
        assert!(crate::choice::sr4::sr_text_changes(
            "| A | x |\n|---|---|\n| K-1 | một |\n| SR-1 x | hai |\n",
            "| A | x |\n|---|---|\n"
        )
        .is_empty());
        // Đổi thứ tự hai dòng: giữ chữ, không đổi.
        assert!(ch("| A | x |\n|---|---|\n| SR-1 | hai |\n| SR-1 | một |\n").is_empty());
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
        const H: &str = "| ID | Slice | Requirements | Competency questions | Order | Status | Trace |\n|---|---|---|---|---|---|---|\n";
        let row = |id: &str, rs: &str, o: &str, s: &str| {
            format!("| {id} | a | {rs} | | {o} | {s} | C-1 |\n")
        };
        // C-2 nhắc cả lát và R; C-3 chỉ nhắc mã lát (như lời chốt thứ tự lát cũ).
        let ch = format!(
            "{CH}| C-2 | lùi SL-1, SL-2d và R-1 | a; b | t | a | owner | 13/12/2026 |\n| C-3 | thứ tự SL-1, SL-2d | a; b | t | a | owner | 13/12/2026 |\n"
        );
        let run_pr = |file: &str, before: &str, after: &str, msg: &str| {
            let d = repo(&[("docs/choices.md", &ch), (file, before)]);
            g(&d, &["checkout", "-q", "-b", "pr"]);
            write(&d, &[(file, after)]);
            g(&d, &["commit", "-qam", msg]);
            run(&d, &cfg(), "base").unwrap()
        };
        let red = |f: &[Finding]| {
            f.iter()
                .filter(|x| x.level == Level::Red)
                .map(|x| x.msg.clone())
                .collect::<Vec<_>>()
        };
        let spec = "docs/solution-space/specification.md";
        let open = format!("{H}{}", row("SL-1", "R-1", "1", "open"));
        let back = format!("{H}{}", row("SL-1", "R-1", "1", "planned"));
        assert_eq!(
            red(&run_pr(spec, &open, &back, "đổi")),
            ["slice SL-1 (R-1) moved back from open to planned but no commit has a `Choice: C-n` line"]
        );
        // Trích C chỉ nhắc mã lát: vẫn đỏ; C nhắc cả lát và R: xanh.
        assert_eq!(
            red(&run_pr(spec, &open, &back, "đổi\n\nChoice: C-3")),
            ["slice SL-1 (R-1) moved back from open to planned, but no cited choice names both the slice and its requirement"]
        );
        assert!(red(&run_pr(spec, &open, &back, "đổi\n\nChoice: C-2")).is_empty());
        // Mã lát có chữ đuôi, bảng Slices ở một tệp khác trong solution-space/.
        let sl = "docs/solution-space/slices.md";
        let a = format!(
            "{H}{}{}",
            row("SL-2d", "R-10", "2d", "closed"),
            row("SL-5", "R-5", "5", "planned")
        );
        let b = format!(
            "{H}{}{}",
            row("SL-2d", "", "2d", "closed"),
            row("SL-5", "R-5, R-10", "5", "planned")
        );
        assert_eq!(
            red(&run_pr(sl, &a, &b, "đổi\n\nChoice: C-3")),
            ["R-10 left slice SL-2d (closed), but no cited choice names both the slice and its requirement"]
        );
        // A: đổi mã lát đã mở thành lát planned mới, chỉ trích C không liên quan: đỏ.
        let a7 = format!("{H}{}", row("SL-7", "R-1", "1", "planned"));
        assert_eq!(
            red(&run_pr(spec, &open, &a7, "đổi\n\nChoice: C-1")).len(),
            1
        );
        // B: dời bảng sang tệp khác, cùng lúc lùi lát: đỏ.
        let d = repo(&[("docs/choices.md", &ch), (spec, &open)]);
        g(&d, &["checkout", "-q", "-b", "pr"]);
        write(&d, &[(spec, "x\n"), (sl, &back)]);
        g(&d, &["add", "-A"]);
        g(&d, &["commit", "-qm", "dời\n\nChoice: C-1"]);
        let f = red(&run(&d, &cfg(), "base").unwrap());
        assert!(
            f.iter()
                .any(|m| m.starts_with("slice SL-1 (R-1) moved back from open to planned")),
            "{f:?}"
        );
        // Bảng Slices ở `choices.md` hay `architecture-characteristics.md` (Proof 1 cũng đọc hai
        // tệp này): lùi lát vẫn cần lời chốt nhắc lát và R.
        for f in ["docs/architecture-characteristics.md", "docs/choices.md"] {
            let extra = if f == "docs/choices.md" {
                ch.clone()
            } else {
                String::new()
            };
            let d = repo(&[("docs/choices.md", &ch), (f, &format!("{extra}\n{open}"))]);
            g(&d, &["checkout", "-q", "-b", "pr"]);
            write(&d, &[(f, &format!("{extra}\n{back}"))]);
            g(&d, &["commit", "-qam", "lùi\n\nChoice: C-1"]);
            let r = red(&run(&d, &cfg(), "base").unwrap());
            assert!(
                r.iter()
                    .any(|m| m.starts_with("slice SL-1 (R-1) moved back")),
                "{f}: {r:?}"
            );
        }
        // Thêm lát hay đổi thứ tự lát: lời chốt không cần nhắc mã lát.
        let added = format!("{open}{}", row("SL-9", "R-1", "9", "planned"));
        assert!(red(&run_pr(spec, &open, &added, "thêm\n\nChoice: C-1")).is_empty());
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
