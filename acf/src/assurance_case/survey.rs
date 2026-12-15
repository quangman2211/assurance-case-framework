//! `acf survey` (SR-64, C-150 lát L1): khảo sát một dự án đã có tệp, đề xuất loại cho từng cụm
//! thư mục kèm dấu hiệu, trước khi đề xuất gì khác. Chỉ đọc. Loại máy kiểm được thì agent ghi
//! vào bảng File kinds của Design; loại cần chủ dự án xác nhận thì ra `ask the owner`.

use crate::assurance_case::debt::{cluster, mentions, stem};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

/// Đuôi tệp code.
const CODE: &[&str] = &[
    "rs", "ts", "tsx", "js", "jsx", "mjs", "py", "go", "java", "kt", "swift", "c", "h", "cc",
    "cpp", "hpp", "cs", "rb", "php", "sh", "sql",
];

/// Đuôi tệp có thể là sổ.
const LOG: &[&str] = &["md", "txt", "log", "csv", "jsonl"];

/// Số ngày không đổi để coi là đóng băng hay đã bỏ.
pub const QUIET_DAYS: u64 = 30;

/// Lịch sử git của một tệp.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct History {
    /// Số commit chạm tệp.
    pub commits: usize,
    /// Tổng số dòng bị xoá qua các commit.
    pub deleted: usize,
    /// Số ngày từ lần đổi cuối tới commit mới nhất của repo.
    pub quiet_days: u64,
}

/// Đề xuất loại cho một cụm: (loại, dấu hiệu). `files`: tệp của cụm; `all`: (tệp, nội dung)
/// của cả dự án; `hist`: lịch sử theo tệp; `dossier`: thư mục hồ sơ mới.
pub fn propose(
    name: &str,
    files: &[&str],
    all: &[(String, Option<String>)],
    hist: &BTreeMap<String, History>,
    dossier: &str,
) -> (&'static str, String) {
    let h = |f: &str| hist.get(f).cloned().unwrap_or_default();
    let quiet = files.iter().map(|f| h(f).quiet_days).min().unwrap_or(0);
    if name == dossier || name.starts_with(&format!("{dossier}/")) {
        return ("assurance-case", "the dossier folder in acf.toml".into());
    }
    let ext = |f: &str| f.rsplit_once('.').map_or("", |(_, e)| e).to_string();
    if let Some(f) = files.iter().find(|f| CODE.contains(&ext(f).as_str())) {
        return ("project", format!("code file `{f}`"));
    }
    if name == "." || name.starts_with('.') {
        return ("project", "root files or tool configuration".into());
    }
    let text = |f: &str| {
        all.iter()
            .find(|(p, _)| p == f)
            .and_then(|(_, t)| t.clone())
    };
    if let Some(f) = files.iter().find(|f| {
        text(f).is_some_and(|t| {
            let head: String = t.chars().take(400).collect::<String>().to_lowercase();
            head.contains("do not edit") || head.contains("@generated")
        })
    }) {
        return ("generated", format!("`{f}` says it is generated"));
    }
    let stems: Vec<&str> = files.iter().filter_map(|f| stem(f)).collect();
    let named = all.iter().any(|(p, t)| {
        cluster(p) != name
            && t.as_deref()
                .is_some_and(|t| mentions(t, name) || stems.iter().any(|s| mentions(t, s)))
    });
    if !named && quiet >= QUIET_DAYS {
        return (
            "abandoned",
            format!("no other file names it; unchanged for {quiet} days; propose deleting it"),
        );
    }
    if quiet >= QUIET_DAYS {
        return ("frozen", format!("unchanged for {quiet} days"));
    }
    if named && files.iter().any(|f| h(f).commits >= 2) {
        return (
            "project",
            "other files name it and it is edited over time".into(),
        );
    }
    (
        "ask the owner",
        "old records, a reference or copied code, or the owner's private files: ask a business question".into(),
    )
}

/// Tệp là sổ chỉ ghi thêm: không phải code, đổi ít nhất hai lần, chưa từng mất dòng nào.
pub fn is_log(f: &str, h: Option<&History>) -> bool {
    let ext = f.rsplit_once('.').map_or("", |(_, e)| e);
    LOG.contains(&ext) && h.is_some_and(|h| h.commits >= 2 && h.deleted == 0)
}

/// Lịch sử từ `git log --format=@%ct --numstat`: số commit, dòng xoá, ngày im theo tệp.
pub fn history(log: &str) -> BTreeMap<String, History> {
    let mut out: BTreeMap<String, History> = BTreeMap::new();
    let mut head: Option<u64> = None;
    let mut when = 0u64;
    for l in log.lines() {
        if let Some(t) = l.strip_prefix('@') {
            when = t.trim().parse().unwrap_or(0);
            head.get_or_insert(when);
            continue;
        }
        let mut it = l.split('\t');
        let (Some(_add), Some(del), Some(f)) = (it.next(), it.next(), it.next()) else {
            continue;
        };
        let e = out.entry(f.to_string()).or_default();
        if e.commits == 0 {
            e.quiet_days = head.unwrap_or(when).saturating_sub(when) / 86_400;
        }
        e.commits += 1;
        e.deleted += del.parse::<usize>().unwrap_or(0);
    }
    out
}

/// `acf survey`: mỗi cụm một dòng `<cụm><tab><n> files<tab><loại><tab><dấu hiệu>`, thư mục ở
/// gốc mà git bỏ qua thì loại `git-ignored`; dòng cuối là tổng theo loại. Mã 0.
pub fn survey_at(root: &Path, dossier: &str) -> (String, u8) {
    let Some(paths) = crate::trace::project_paths(root) else {
        return ("acf survey: not a git repository\n".into(), 2);
    };
    let log = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["log", "--format=@%ct", "--numstat", "--no-renames"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    let hist = history(&log);
    let all: Vec<(String, Option<String>)> = paths
        .iter()
        .map(|p| (p.clone(), std::fs::read_to_string(root.join(p)).ok()))
        .collect();
    let dossier = dossier.trim_end_matches('/');
    let mut groups: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for p in &paths {
        groups.entry(cluster(p)).or_default().push(p);
    }
    let mut lines = Vec::new();
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for (name, files) in &groups {
        let in_dossier = name == dossier || name.starts_with(&format!("{dossier}/"));
        let (logs, rest): (Vec<&str>, Vec<&str>) = files
            .iter()
            .partition(|f| !in_dossier && is_log(f, hist.get(**f)));
        for f in logs {
            *count.entry("append-only").or_default() += 1;
            lines.push(format!(
                "{f}\t1 files\tappend-only\tchanged at least twice and never lost a line"
            ));
        }
        if rest.is_empty() {
            continue;
        }
        let (kind, why) = propose(name, &rest, &all, &hist, dossier);
        *count.entry(kind).or_default() += 1;
        lines.push(format!("{name}\t{} files\t{kind}\t{why}", rest.len()));
    }
    let kept = crate::trace::project_root_names(root).unwrap_or_default();
    if let Ok(rd) = std::fs::read_dir(root) {
        let mut ignored: Vec<String> = rd
            .flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| !n.starts_with('.') && !kept.contains(n))
            .collect();
        ignored.sort();
        for n in ignored {
            *count.entry("git-ignored").or_default() += 1;
            lines.push(format!("{n}\t-\tgit-ignored\tgit does not track it"));
        }
    }
    let total: Vec<String> = count.iter().map(|(k, n)| format!("{n} {k}")).collect();
    lines.push(format!(
        "{} clusters: {}; write the machine-checked kinds in the File kinds table, ask the owner the rest (C-150)",
        lines.len(),
        total.join(", ")
    ));
    (lines.join("\n") + "\n", 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(commits: usize, deleted: usize, quiet_days: u64) -> History {
        History {
            commits,
            deleted,
            quiet_days,
        }
    }

    #[test]
    fn sr64_de_xuat_loai() {
        let all = vec![
            ("src/a.rs".to_string(), Some("use ledger;".to_string())),
            ("docs/so/log.md".to_string(), Some("x".to_string())),
            ("docs/adr/ledger.md".to_string(), Some("x".to_string())),
            ("sach/x/book.md".to_string(), Some("x".to_string())),
            ("notes/n.md".to_string(), Some("x".to_string())),
            ("ac/p.md".to_string(), Some("x".to_string())),
            (
                "gen/g.md".to_string(),
                Some("<!-- DO NOT EDIT -->".to_string()),
            ),
            ("gen/h.md".to_string(), Some("// @generated".to_string())),
            (
                "gen/k.md".to_string(),
                Some(format!("{}do not edit", "x".repeat(400))),
            ),
        ];
        let hist: BTreeMap<String, History> = [
            ("src/a.rs", h(1, 0, 0)),
            ("docs/so/log.md", h(3, 0, 50)),
            ("docs/adr/ledger.md", h(1, 4, 40)),
            ("sach/x/book.md", h(1, 0, 60)),
            ("notes/n.md", h(1, 0, 2)),
            ("notes/m.md", h(2, 1, 2)),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
        let p = |n: &str, f: &[&str]| propose(n, f, &all, &hist, "ac").0;
        assert_eq!(p("ac", &["ac/p.md"]), "assurance-case");
        assert_eq!(p("ac/x", &["ac/x/p.md"]), "assurance-case");
        assert_eq!(p("src", &["src/a.rs"]), "project");
        assert_eq!(p(".", &["notes/n.md"]), "project");
        assert_eq!(p(".github", &["notes/n.md"]), "project");
        assert_eq!(p("gen", &["gen/g.md"]), "generated");
        assert_eq!(p("gen2", &["gen/h.md"]), "generated");
        assert_eq!(p("plain", &["gen/k.md"]), "ask the owner");
        assert_eq!(p("ledger", &["notes/n.md"]), "ask the owner");
        assert_eq!(p("ledger", &["notes/m.md"]), "project");
        assert!(is_log("docs/so/log.md", hist.get("docs/so/log.md")));
        assert!(!is_log("src/a.rs", Some(&h(3, 0, 0))));
        assert!(!is_log(".gitignore", Some(&h(3, 0, 0))));
        assert!(is_log("a.txt", Some(&h(2, 0, 0))));
        assert!(!is_log("x.md", Some(&h(1, 0, 0))));
        assert!(!is_log("x.md", Some(&h(2, 1, 0))));
        assert!(!is_log("x.md", None));
        // Được tệp khác nhắc tên (`ledger`): không phải đã bỏ, mà đóng băng.
        assert_eq!(p("docs/adr", &["docs/adr/ledger.md"]), "frozen");
        assert_eq!(p("sach/x", &["sach/x/book.md"]), "abandoned");
        assert_eq!(p("notes", &["notes/n.md"]), "ask the owner");
        assert_eq!(p("acx", &["notes/n.md"]), "ask the owner");
        // Nhắc tên cụm cũng tính.
        let all2 = vec![("src/a.rs".to_string(), Some("see sach/x".to_string()))];
        assert_eq!(
            propose("sach/x", &["sach/x/book.md"], &all2, &hist, "ac").0,
            "frozen"
        );
        // Một tệp vừa đổi thì cả cụm chưa im.
        assert_eq!(p("mix", &["sach/x/book.md", "notes/n.md"]), "ask the owner");
        // Sổ cần mọi tệp đổi ít nhất hai lần.
        assert_eq!(p("one", &["notes/n.md"]), "ask the owner");
    }

    #[test]
    fn sr64_lich_su() {
        let log = "@1000000\n1\t0\ta.md\n\n@913600\n2\t3\ta.md\n5\t0\tb.md\n";
        let h = history(log);
        assert_eq!(
            h["a.md"],
            History {
                commits: 2,
                deleted: 3,
                quiet_days: 0
            }
        );
        assert_eq!(
            h["b.md"],
            History {
                commits: 1,
                deleted: 0,
                quiet_days: 1
            }
        );
        assert!(history("junk\n").is_empty());
    }

    #[test]
    fn sr64_lenh() {
        let d = crate::testutil::repo(&[
            ("src/a.rs", "fn a() {}\n"),
            (".gitignore", "node_modules/\n"),
        ]);
        crate::testutil::write(
            &d,
            &[("docs/log.md", "a\n"), ("assurance-case/p.md", "a\n")],
        );
        crate::testutil::git(&d, &["add", "-A"]);
        crate::testutil::git(&d, &["commit", "-q", "-m", "1"]);
        crate::testutil::write(
            &d,
            &[("docs/log.md", "a\nb\n"), ("assurance-case/p.md", "a\nb\n")],
        );
        crate::testutil::git(&d, &["commit", "-qam", "2"]);
        crate::testutil::write(&d, &[("node_modules/x.js", "x\n")]);
        let (out, code) = survey_at(&d, "assurance-case");
        assert_eq!(code, 0);
        assert!(
            out.contains("src\t1 files\tproject\tcode file `src/a.rs`\n"),
            "{out}"
        );
        assert!(out.contains("node_modules\t-\tgit-ignored\t"), "{out}");
        assert!(out.ends_with("(C-150)\n"), "{out}");
        assert!(out.contains("2 project"), "{out}");
        assert!(out.contains(": 1 append-only, "), "{out}");
        assert!(out.contains(", 1 git-ignored, "), "{out}");
        assert!(out.contains("docs/log.md\t1 files\tappend-only\t"), "{out}");
        assert!(
            out.contains("assurance-case\t1 files\tassurance-case\t"),
            "{out}"
        );
        assert!(!out.contains("\ndocs\t"), "{out}");
        let plain = crate::testutil::dir(&[("a.md", "x")]);
        assert_eq!(survey_at(&plain, "x").1, 2);
    }
}
