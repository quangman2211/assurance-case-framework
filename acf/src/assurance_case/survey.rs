//! `acf survey` (SR-64, C-150 lát L1): khảo sát một dự án đã có tệp, đề xuất loại cho từng cụm
//! thư mục kèm dấu hiệu, trước khi đề xuất gì khác. Chỉ đọc. Loại máy kiểm được thì agent ghi
//! vào bảng File kinds của Design; loại cần chủ dự án xác nhận thì ra `ask the owner`.

use crate::assurance_case::debt::{cluster, mentions, stem};
use std::collections::BTreeMap;
use std::path::Path;

/// Đuôi tệp code.
const CODE: &[&str] = &[
    "rs", "ts", "tsx", "js", "jsx", "mjs", "py", "go", "java", "kt", "swift", "c", "h", "cc",
    "cpp", "hpp", "cs", "rb", "php", "sh", "sql",
];

use crate::assurance_case::legacy::LOG_EXT;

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
    if in_dossier(name, dossier) {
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
    if let Some(f) = files
        .iter()
        .find(|f| text(f).is_some_and(|t| crate::assurance_case::kinds::has_mark(&t)))
    {
        return ("generated", format!("`{f}` says it is generated"));
    }
    // Tên thư mục cuối so nguyên văn (kể cả tên ngắn, tên chung, có dấu chấm như `v1.2`): link
    // tới thư mục (`huong-dan/`) không có tên tệp. Chỉ dùng để chặn `abandoned` (`mention`).
    // Link GitHub mã hoá URL (`ban%20cu/`, `h%C6%B0…`): giải mã trước khi so.
    let texts: Vec<String> = all
        .iter()
        .filter(|(p, _)| cluster(p) != name)
        .filter_map(|(_, t)| t.as_deref().map(percent_decode))
        .collect();
    // Cụm một cấp: tên cụm chính là tên thư mục cuối, nên chỉ tính khi đủ dài và không phải tên
    // chung (như `stem`), để chữ "so", "old" trong câu văn không xếp cụm vào `project`.
    // So cả tên (không cắt ở dấu chấm như `stem`), để `notes.old` không khớp chữ `notes`.
    let named = texts.iter().any(|t| mention(name, files, t).0);
    let linked = texts.iter().any(|t| mention(name, files, t).1);
    // README hay index là cửa vào của thư mục: thường không ai link tới, nhưng không phải dấu
    // hiệu đã bỏ. Cụm có chúng cùng lắm ra `frozen`.
    let entry = files.iter().any(|f| {
        let base = f.rsplit('/').next().unwrap_or(f);
        let s = base.split('.').next().unwrap_or(base).to_lowercase();
        s == "readme" || s == "index"
    });
    if !linked && !entry && quiet >= QUIET_DAYS {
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

/// Chữ `text` (đã giải mã `%XX`) nhắc cụm `name` gồm các tệp `files`: (nhắc tên cụm, tên tệp
/// hay tên tệp kèm đuôi; như thế hoặc nhắc nguyên văn tên thư mục cuối). Vế sau chặn `abandoned`
/// (SR-64, SR-67); vế trước mới xếp cụm vào `project`.
pub fn mention(name: &str, files: &[&str], text: &str) -> (bool, bool) {
    let last = name.rsplit('/').next().unwrap_or(name);
    // Tên tệp kèm đuôi (`index.md`) cũng tính, kể cả tên chung mà `stem` bỏ: link tương đối
    // như `guide/index.md` trỏ tới bằng tên ấy. Thà ra `frozen` còn hơn đề xuất xoá nhầm.
    let bases = files.iter().map(|f| f.rsplit('/').next().unwrap_or(f));
    // Cụm một cấp: tên cụm chính là tên thư mục cuối, nên chỉ tính khi đủ dài và không phải tên
    // chung (như `stem`), để chữ "so", "old" trong câu văn không xếp cụm vào `project`.
    // So cả tên (không cắt ở dấu chấm như `stem`), để `notes.old` không khớp chữ `notes`.
    let whole = if name.contains('/') {
        Some(name)
    } else {
        stem(name).map(|_| name)
    };
    let named = whole.is_some_and(|w| mentions(text, w))
        || files
            .iter()
            .filter_map(|f| stem(f))
            .any(|s| mentions(text, s))
        || bases.into_iter().any(|b| mentions(text, b));
    (named, named || mentions(text, last))
}

/// Giải mã `%XX` (UTF-8) như link GitHub; `%` không theo sau hai chữ số hệ 16 thì giữ nguyên.
pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(h), Some(l)) = (hex(b[i + 1]), hex(b[i + 2])) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Cụm nằm trong hồ sơ mới. Hồ sơ ở gốc (`.`, khi chưa có `acf.toml`) thì chỉ các thư mục
/// `problem-space`, `solution-space` là hồ sơ; tệp ở gốc vẫn là của dự án.
pub fn in_dossier(name: &str, dossier: &str) -> bool {
    let under = |d: &str| name == d || name.starts_with(&format!("{d}/"));
    if dossier.is_empty() || dossier == "." {
        under("problem-space") || under("solution-space")
    } else {
        under(dossier)
    }
}

/// Tệp có thể là sổ chỉ ghi thêm: tệp văn bản, đổi ít nhất hai lần, chưa từng mất dòng nào.
/// Chèn giữa thì numstat không thấy; `log_history` xét tiếp trên từng commit. Sổ mới có một
/// commit (như sổ chỉ có vài dòng đầu) chưa đủ dấu hiệu, nên chưa ra `append-only`.
pub fn is_log(f: &str, h: Option<&History>) -> bool {
    let ext = f.rsplit_once('.').map_or("", |(_, e)| e);
    LOG_EXT.contains(&ext) && h.is_some_and(|h| h.commits >= 2 && h.deleted == 0)
}

/// Một bước của sổ: bản sau giữ nguyên mọi dòng của bản trước và chỉ thêm dòng ở cuối.
pub fn appended(prev: &str, cur: &str) -> bool {
    let (p, c): (Vec<&str>, Vec<&str>) = (prev.lines().collect(), cur.lines().collect());
    c.len() > p.len() && c[..p.len()] == p[..]
}

/// Một commit merge của sổ: hai cha đều chỉ ghi thêm sau bản chung `base`, và bản gộp là
/// `base` cộng đúng các dòng hai bên thêm, ở cuối, theo thứ tự nào cũng được (gỡ xung đột).
pub fn merged(base: &str, p1: &str, p2: &str, cur: &str) -> bool {
    let n = base.lines().count();
    let tail = |t: &str| -> Option<Vec<String>> {
        let l: Vec<&str> = t.lines().collect();
        (l.len() >= n && base.lines().eq(l[..n].iter().copied()))
            .then(|| l[n..].iter().map(|s| s.to_string()).collect())
    };
    let (Some(mut a), Some(b), Some(mut c)) = (tail(p1), tail(p2), tail(cur)) else {
        return false;
    };
    a.extend(b);
    a.sort();
    c.sort();
    !c.is_empty() && a == c
}

/// Sổ chỉ ghi thêm qua lịch sử nhánh chính (`--first-parent`) của tệp `f`: mỗi commit thường
/// là `appended`, mỗi commit merge là `merged`. Không có commit nào (git lỗi) thì không phải sổ.
fn log_history(root: &Path, f: &str) -> bool {
    log_commits(root, f, "HEAD").is_some_and(|n| n > 0)
}

/// Tệp `f` đã là sổ ở commit `rev` (SR-62): tệp văn bản (`LOG_EXT`), đổi ít nhất hai lần trên
/// nhánh chính tới `rev`, và lần nào cũng chỉ ghi thêm ở cuối, như `acf survey` nhận ra sổ.
pub fn log_at(root: &Path, f: &str, rev: &str) -> bool {
    let ext = f.rsplit_once('.').map_or("", |(_, e)| e);
    LOG_EXT.contains(&ext) && log_commits(root, f, rev).is_some_and(|n| n >= 2)
}

/// Số commit trên nhánh chính tới `rev` chạm `f` khi mọi commit ấy chỉ ghi thêm; không thì `None`.
fn log_commits(root: &Path, f: &str, rev: &str) -> Option<usize> {
    let run = |args: &[&str]| {
        crate::assurance_case::legacy::git(root)
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
    };
    let show = |rev: &str| run(&["show", &format!("{rev}:{f}")]).unwrap_or_default();
    let list = run(&[
        "log",
        "--first-parent",
        "--reverse",
        "--format=%H %P",
        rev,
        "--",
        f,
    ])?;
    let mut n = 0;
    for l in list.lines() {
        let ids: Vec<&str> = l.split_whitespace().collect();
        let Some((c, parents)) = ids.split_first() else {
            continue;
        };
        let cur = show(c);
        let p1 = parents.first().map(|p| show(p)).unwrap_or_default();
        let ok = match parents {
            [a, b] => {
                let mb = run(&["merge-base", a, b]).unwrap_or_default();
                merged(&show(mb.trim()), &p1, &show(b), &cur)
            }
            _ => appended(&p1, &cur),
        };
        if !ok {
            return None;
        }
        n += 1;
    }
    Some(n)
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
/// gốc mà git bỏ qua (và không rỗng) thì loại `git-ignored`; dòng cuối là tổng theo loại. Mã 0;
/// không phải repo git thì mã 2.
pub fn survey_at(root: &Path, dossier: &str) -> (String, u8) {
    let Some(paths) = crate::trace::project_paths(root) else {
        return ("acf survey: not a git repository\n".into(), 2);
    };
    let log = crate::assurance_case::legacy::git(root)
        .args(["log", "--format=@%ct", "--numstat", "--no-renames"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    let hist = history(&log);
    let all: Vec<(String, Option<String>)> = paths
        .iter()
        .map(|p| (p.clone(), std::fs::read_to_string(root.join(p)).ok()))
        .collect();
    let dossier = crate::assurance_case::legacy::norm(dossier);
    let dossier = dossier.as_str();
    let mut groups: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for p in &paths {
        groups.entry(cluster(p)).or_default().push(p);
    }
    let mut lines = Vec::new();
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for (name, files) in &groups {
        let ours = in_dossier(name, dossier);
        let (logs, rest): (Vec<&str>, Vec<&str>) = files
            .iter()
            .partition(|f| !ours && is_log(f, hist.get(**f)) && log_history(root, f));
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
            .filter(|e| std::fs::read_dir(e.path()).is_ok_and(|mut d| d.next().is_some()))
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
        "{} lines: {}; write the machine-checked kinds in the File kinds table, ask the owner the rest (C-150)",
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
            ("sach/qq/book.md".to_string(), Some("x".to_string())),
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
            ("sach/qq/book.md", h(1, 0, 60)),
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
        assert_eq!(p("sach/qq", &["sach/qq/book.md"]), "abandoned");
        assert_eq!(p("notes", &["notes/n.md"]), "ask the owner");
        assert_eq!(p("acx", &["notes/n.md"]), "ask the owner");
        // Nhắc tên cụm cũng tính.
        let all2 = vec![("src/a.rs".to_string(), Some("see sach/qq".to_string()))];
        assert_eq!(
            propose("sach/qq", &["sach/qq/book.md"], &all2, &hist, "ac").0,
            "frozen"
        );
        // Một tệp vừa đổi thì cả cụm chưa im.
        assert_eq!(
            p("mix", &["sach/qq/book.md", "notes/n.md"]),
            "ask the owner"
        );
    }

    #[test]
    fn sr64_ten_chung_va_ho_so_o_goc() {
        // Tên chung (`index.md`) mà tệp khác trỏ tới bằng link tương đối: không đề xuất xoá.
        let all3 = vec![(
            "docs/README.md".to_string(),
            Some("see [guide](guide/index.md)".to_string()),
        )];
        let hist3: BTreeMap<String, History> =
            [("docs/guide/index.md".to_string(), h(1, 0, 75))].into();
        assert_eq!(
            propose("docs/guide", &["docs/guide/index.md"], &all3, &hist3, "ac").0,
            "frozen"
        );
        // Link tới thư mục (không có tên tệp) cũng tính; tên tệp so theo ranh giới từ, nên
        // `data.md` không làm `a.md` thành được nhắc.
        let hist4: BTreeMap<String, History> = [
            ("docs/huong-dan/index.md".to_string(), h(1, 0, 75)),
            ("docs/x/a.md".to_string(), h(1, 0, 75)),
            ("docs/README.md".to_string(), h(1, 0, 75)),
        ]
        .into();
        let all4 = vec![(
            "src/m.md".to_string(),
            Some("[huong dan](huong-dan/) and data.md".to_string()),
        )];
        let p4 = |n: &str, f: &[&str]| propose(n, f, &all4, &hist4, "ac").0;
        assert_eq!(p4("docs/huong-dan", &["docs/huong-dan/index.md"]), "frozen");
        assert_eq!(p4("docs/x", &["docs/x/a.md"]), "abandoned");
        // Tên thư mục ngắn, tên chung, có dấu chấm: vẫn so nguyên văn.
        let all5 = vec![(
            "docs/README.md".to_string(),
            Some("[API](api/) [Tests](tests/) [Ban cu](v1.2/) [Cu](cu)".to_string()),
        )];
        for n in ["api", "tests", "v1.2", "cu"] {
            let f = format!("docs/{n}/guide.md");
            let hist5: BTreeMap<String, History> = [(f.clone(), h(1, 0, 151))].into();
            assert_eq!(
                propose(&format!("docs/{n}"), &[&f], &all5, &hist5, "ac").0,
                "frozen",
                "{n}"
            );
        }
        // Link mã hoá URL tới thư mục có dấu cách hay dấu tiếng Việt: giải mã rồi mới so.
        let all6 = vec![(
            "README.md".to_string(),
            Some("[a](docs/ban%20cu/) [b](docs/h%C6%B0%E1%BB%9Bng%20d%E1%BA%ABn/)".to_string()),
        )];
        for n in ["ban cu", "hướng dẫn"] {
            let f = format!("docs/{n}/g.md");
            let hist6: BTreeMap<String, History> = [(f.clone(), h(1, 0, 151))].into();
            assert_eq!(
                propose(&format!("docs/{n}"), &[&f], &all6, &hist6, "ac").0,
                "frozen",
                "{n}"
            );
        }
        assert_eq!(percent_decode("a%20b%zz%2"), "a b%zz%2");
        assert_eq!(percent_decode("%41%"), "A%");
        // Chữ ngắn trùng tên thư mục trong câu văn chỉ chặn `abandoned`, không xếp vào `project`.
        let all7 = vec![(
            "README.md".to_string(),
            Some("old news, so what".to_string()),
        )];
        let hist7: BTreeMap<String, History> = [
            ("docs/so/x.md".to_string(), h(3, 0, 1)),
            ("docs/old/y.md".to_string(), h(3, 0, 1)),
        ]
        .into();
        assert_eq!(
            propose("docs/so", &["docs/so/x.md"], &all7, &hist7, "ac").0,
            "ask the owner"
        );
        assert_eq!(
            propose("docs/old", &["docs/old/y.md"], &all7, &hist7, "ac").0,
            "ask the owner"
        );
        // README hay index không ai link tới: cửa vào của thư mục, không đề xuất xoá.
        assert_eq!(p4("docs", &["docs/README.md"]), "frozen");
        assert_eq!(
            propose("docs/guide", &["docs/guide/index.md"], &[], &hist3, "ac").0,
            "frozen"
        );
        // Hồ sơ ở gốc (chưa có `acf.toml`).
        let none = BTreeMap::new();
        let q = |n: &str, f: &[&str]| propose(n, f, &[], &none, ".").0;
        assert_eq!(q(".", &["notes/n.md"]), "project");
        assert_eq!(q("problem-space", &["notes/n.md"]), "assurance-case");
    }

    #[test]
    fn sr64_cum_mot_cap() {
        let all7 = vec![(
            "README.md".to_string(),
            Some("old news, so what".to_string()),
        )];
        // Cụm một cấp ở gốc: cùng như vậy.
        let hist8: BTreeMap<String, History> = [
            ("so/x.md".to_string(), h(3, 0, 1)),
            ("old/y.md".to_string(), h(3, 0, 1)),
        ]
        .into();
        assert_eq!(
            propose("so", &["so/x.md"], &all7, &hist8, "ac").0,
            "ask the owner"
        );
        assert_eq!(
            propose("old", &["old/y.md"], &all7, &hist8, "ac").0,
            "ask the owner"
        );
        // Tên một cấp có dấu chấm: so cả tên, `notes/` trong câu không nhắc `notes.old`.
        let all10 = vec![(
            "README.md".to_string(),
            Some("see notes/ for more".to_string()),
        )];
        let hist10: BTreeMap<String, History> = [("notes.old/x.md".to_string(), h(3, 0, 1))].into();
        assert_eq!(
            propose("notes.old", &["notes.old/x.md"], &all10, &hist10, "ac").0,
            "ask the owner"
        );
        // Tên một cấp đủ dài vẫn tính là được nhắc.
        let all9 = vec![(
            "README.md".to_string(),
            Some("see the ledger folder".to_string()),
        )];
        let hist9: BTreeMap<String, History> = [("ledger/x.md".to_string(), h(3, 0, 1))].into();
        assert_eq!(
            propose("ledger", &["ledger/x.md"], &all9, &hist9, "ac").0,
            "project"
        );
    }

    #[test]
    fn sr64_ho_so_o_dau() {
        for (n, d, want) in [
            ("ac", "ac", true),
            ("ac/x", "ac", true),
            ("acx", "ac", false),
            (".", ".", false),
            (".", "", false),
            ("problem-space", ".", true),
            ("solution-space/x", "", true),
            ("problem-spacex", ".", false),
            ("docs", ".", false),
            ("problem-space", "ac", false),
        ] {
            assert_eq!(in_dossier(n, d), want, "{n} {d}");
        }
    }

    #[test]
    fn sr64_chi_them_cuoi() {
        assert!(appended("a\n", "a\nb\n"));
        assert!(appended("", "a\n"));
        assert!(!appended("a\n", "a\n"), "không thêm gì");
        assert!(!appended("a\nb\n", "a\nx\nb\n"), "chèn giữa");
        assert!(!appended("a\nb\n", "a\nc\n"), "sửa dòng");
        // Merge: hai bên thêm sau `l1`, gộp theo thứ tự nào cũng được.
        assert!(merged("l1\n", "l1\nA\n", "l1\nB\n", "l1\nA\nB\n"));
        assert!(merged("l1\n", "l1\nA\n", "l1\nB\n", "l1\nB\nA\n"));
        assert!(
            !merged("l1\n", "l1\nA\n", "l1\nB\n", "l1\nA\n"),
            "mất dòng B"
        );
        assert!(
            !merged("l1\n", "l1\nA\n", "l1\nB\n", "X\nA\nB\n"),
            "sửa dòng chung"
        );
        assert!(
            !merged("l1\n", "l2\nA\n", "l1\nB\n", "l1\nA\nB\n"),
            "một cha sửa"
        );
        assert!(!merged("l1\n", "l1\n", "l1\n", "l1\n"), "không thêm gì");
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
    fn sr64_tep_chua_commit_khong_phai_so() {
        // Tệp mới chỉ có trong index, chưa commit nào: không phải sổ.
        let d = crate::testutil::repo(&[("a.md", "x\n")]);
        crate::testutil::write(&d, &[("moi.md", "x\n")]);
        crate::testutil::git(&d, &["add", "moi.md"]);
        assert_eq!(log_commits(&d, "moi.md", "HEAD"), Some(0));
        assert!(!log_history(&d, "moi.md"));
        assert!(log_history(&d, "a.md"));
    }

    #[test]
    fn sr64_so_ghi_o_hai_nhanh() {
        // Sổ ghi thêm ở hai nhánh song song rồi merge: vẫn là sổ chỉ ghi thêm, gỡ xung đột theo
        // thứ tự nào cũng được. Gỡ mà mất dòng thì không phải sổ.
        use crate::testutil::{git, write};
        let run = |merged: &str| {
            let d = crate::testutil::repo(&[("so.md", "l1\n")]);
            git(&d, &["checkout", "-q", "-b", "a"]);
            write(&d, &[("so.md", "l1\nA\n")]);
            git(&d, &["commit", "-qam", "A"]);
            git(&d, &["checkout", "-q", "base"]);
            git(&d, &["checkout", "-q", "-b", "b"]);
            write(&d, &[("so.md", "l1\nB\n")]);
            git(&d, &["commit", "-qam", "B"]);
            git(&d, &["checkout", "-q", "base"]);
            git(&d, &["merge", "-q", "a"]);
            // Hai nhánh cùng thêm ở cuối thì git báo xung đột; gỡ bằng tay.
            let _ = std::process::Command::new("git")
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "merge",
                    "-q",
                    "b",
                ])
                .current_dir(&d)
                .output();
            assert!(
                d.join(".git/MERGE_HEAD").is_file(),
                "merge phải dừng ở xung đột"
            );
            write(&d, &[("so.md", merged)]);
            git(&d, &["commit", "-qam", "merge b"]);
            write(&d, &[("so.md", &format!("{merged}C\n"))]);
            git(&d, &["commit", "-qam", "C"]);
            survey_at(&d, "ac").0
        };
        for m in ["l1\nA\nB\n", "l1\nB\nA\n"] {
            let out = run(m);
            assert!(out.contains("so.md\t1 files\tappend-only\t"), "{m}: {out}");
        }
        // Gỡ xung đột mà mất dòng A đã có trên nhánh chính: không phải sổ. Bản gộp giống hệt cha
        // đầu (bỏ dòng B của nhánh kia) thì git không liệt kê commit merge ấy, nên không thấy
        // (SR-64 ghi rõ).
        assert!(!run("l1\nB\n").contains("append-only\t"));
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
        // Sổ tên có dấu; tệp bị chèn giữa thì không phải sổ.
        crate::testutil::write(&d, &[("docs/nhật-ký.md", "a\n"), ("docs/mid.md", "a\nb\n")]);
        crate::testutil::git(&d, &["add", "-A"]);
        crate::testutil::git(&d, &["commit", "-q", "-m", "3"]);
        crate::testutil::write(
            &d,
            &[("docs/nhật-ký.md", "a\nb\n"), ("docs/mid.md", "a\nx\nb\n")],
        );
        crate::testutil::git(&d, &["commit", "-qam", "4"]);
        crate::testutil::write(&d, &[("node_modules/x.js", "x\n")]);
        std::fs::create_dir_all(d.join("empty")).unwrap();
        let (out, code) = survey_at(&d, "assurance-case");
        assert_eq!(code, 0);
        assert!(
            out.contains("src\t1 files\tproject\tcode file `src/a.rs`\n"),
            "{out}"
        );
        assert!(out.contains("node_modules\t-\tgit-ignored\t"), "{out}");
        assert!(out.ends_with("(C-150)\n"), "{out}");
        assert!(out.contains("2 project"), "{out}");
        assert!(out.contains(": 2 append-only, "), "{out}");
        assert!(
            out.contains("docs/nhật-ký.md\t1 files\tappend-only\t"),
            "{out}"
        );
        assert!(out.contains("\ndocs\t1 files\t"), "{out}");
        assert!(!out.contains("empty"), "{out}");
        assert!(out.contains(" lines: "), "{out}");
        assert!(out.contains(", 1 git-ignored, "), "{out}");
        assert!(out.contains("docs/log.md\t1 files\tappend-only\t"), "{out}");
        assert!(
            out.contains("assurance-case\t1 files\tassurance-case\t"),
            "{out}"
        );
        let plain = crate::testutil::dir(&[("a.md", "x")]);
        assert_eq!(survey_at(&plain, "x").1, 2);
    }
}
