//! SR-7 (mỗi tệp truy được về một R hay một Goal, C-38, C-142, D-4) và SR-18 (mỗi SR có check
//! trong bảng ánh xạ `acf/sr-map.toml`, C-41). Chạy trong job proof1.

#[allow(dead_code)]
pub mod links;

use crate::assurance_case::proof1::{codes, Dossier, Finding, Level};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};

/// Tệp cấu hình công cụ, miễn SR-7.
fn exempt(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    path.starts_with(".github/")
        || path == ".claude/settings.json"
        || matches!(
            name,
            ".gitignore"
                | "Cargo.toml"
                | "Cargo.lock"
                | "rustfmt.toml"
                | "clippy.toml"
                | ".editorconfig"
        )
}

/// Tệp chỉ truy được qua tài liệu nhắc tới tên của nó: hình.
fn traced_by_reference(path: &str) -> bool {
    path.ends_with(".svg")
}

/// Mã truy tới một R hay một G không, đi qua các dòng của hồ sơ (dòng ID → mọi mã trong dòng).
pub struct Graph {
    edges: BTreeMap<String, BTreeSet<String>>,
}

impl Graph {
    pub fn new(d: &Dossier) -> Graph {
        let mut edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for t in &d.tables {
            for r in &t.rows {
                let first = r.cells.first().map(String::as_str).unwrap_or("").trim();
                let ids = codes(first);
                if ids.len() != 1 || ids[0] != first {
                    continue;
                }
                let e = edges.entry(ids[0].clone()).or_default();
                for c in r.cells.iter().skip(1).flat_map(|c| codes(c)) {
                    e.insert(c);
                }
            }
        }
        Graph { edges }
    }

    pub fn reaches_goal(&self, start: &str) -> bool {
        self.reaches(start, |c| c.starts_with("R-") || c.starts_with("G-"))
    }

    /// Có đường từ `start` tới một mã thoả `target` không (chỉ đi qua mã có dòng trong hồ sơ).
    pub fn reaches(&self, start: &str, target: impl Fn(&str) -> bool) -> bool {
        if !self.edges.contains_key(start) {
            return false;
        }
        let mut seen = BTreeSet::new();
        let mut q = VecDeque::from([start.to_string()]);
        while let Some(c) = q.pop_front() {
            if !seen.insert(c.clone()) || !self.edges.contains_key(&c) {
                continue;
            }
            if target(&c) {
                return true;
            }
            q.extend(self.edges[&c].iter().cloned());
        }
        false
    }
}

/// Tệp con mà một tệp Rust nạp bằng `mod x;` hay `pub mod x;` ở đầu dòng: `x.rs`, hay
/// `x/mod.rs` khi chỉ có tệp ấy, cạnh tệp khai. `exists` cho biết một đường dẫn có không.
pub fn mod_children(f: &str, text: &str, exists: &dyn Fn(&str) -> bool) -> Vec<String> {
    let dir = match f
        .strip_suffix("/main.rs")
        .or_else(|| f.strip_suffix("/mod.rs"))
    {
        Some(d) => d.to_string(),
        None => f.trim_end_matches(".rs").to_string(),
    };
    let mut out = Vec::new();
    for l in text.lines() {
        let l = l.strip_prefix("pub ").unwrap_or(l);
        if let Some(m) = l.strip_prefix("mod ").and_then(|x| x.strip_suffix(';')) {
            let flat = format!("{dir}/{}.rs", m.trim());
            let nested = format!("{dir}/{}/mod.rs", m.trim());
            out.push(if !exists(&flat) && exists(&nested) {
                nested
            } else {
                flat
            });
        }
    }
    out
}

/// Ô của một dòng hồ sơ nhắc đường dẫn `p` trong backtick (`p` hay `p#hàm`), như cột
/// Compliance của D-n.
fn names_path(cell: &str, p: &str) -> bool {
    cell.contains(&format!("`{p}`")) || cell.contains(&format!("`{p}#"))
}

/// Một tệp truy được khi: bảng SR → check `map` có đích ở tệp ấy dưới một
/// SR truy được; một dòng hồ sơ truy được nhắc đường dẫn của nó trong backtick; một tệp Rust
/// truy được nạp nó bằng `mod`; hay chữ trong tệp nhắc một mã truy được. `files`: (đường dẫn,
/// nội dung; None nếu không đọc được thành chữ).
pub fn sr7(
    g: &Graph,
    d: &Dossier,
    map: &BTreeMap<String, (usize, Vec<String>)>,
    files: &[(String, Option<String>)],
) -> Vec<Finding> {
    let mapped: BTreeSet<&str> = map
        .iter()
        .filter(|(sr, _)| g.reaches_goal(sr))
        .flat_map(|(_, (_, ts))| ts.iter().map(|t| t.split('#').next().unwrap_or(t)))
        .collect();
    let rows: Vec<&String> = d
        .tables
        .iter()
        .flat_map(|t| &t.rows)
        .filter(|r| {
            let first = r.cells.first().map(|c| c.trim()).unwrap_or("");
            codes(first) == [first] && g.reaches_goal(first)
        })
        .flat_map(|r| r.cells.iter().skip(1))
        .collect();
    let mut direct: BTreeSet<&str> = files
        .iter()
        .filter(|(p, _)| !exempt(p) && !traced_by_reference(p))
        .filter(|(p, t)| {
            mapped.contains(p.as_str())
                || rows.iter().any(|c| names_path(c, p))
                || t.as_deref()
                    .is_some_and(|t| codes(t).iter().any(|c| g.reaches_goal(c)))
        })
        .map(|(p, _)| p.as_str())
        .collect();
    let have: BTreeSet<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
    let text: BTreeMap<&str, &str> = files
        .iter()
        .filter_map(|(p, t)| t.as_deref().map(|t| (p.as_str(), t)))
        .collect();
    let mut todo: Vec<&str> = direct.iter().copied().collect();
    while let Some(f) = todo.pop() {
        let Some(t) = text.get(f).filter(|_| f.ends_with(".rs")) else {
            continue;
        };
        for c in mod_children(f, t, &|x| have.contains(x)) {
            if let Some(&k) = have.get(c.as_str()) {
                if direct.insert(k) {
                    todo.push(k);
                }
            }
        }
    }
    let mention = |p: &str, among: &[&(String, Option<String>)]| {
        let name = p.rsplit('/').next().unwrap_or(p);
        among
            .iter()
            .any(|(q, t)| q != p && t.as_deref().is_some_and(|t| t.contains(name)))
    };
    let mut out = Vec::new();
    for (p, _) in files {
        if exempt(p) || direct.contains(p.as_str()) {
            continue;
        }
        let f = |level, msg: String, fix: Option<String>| Finding {
            sr: "SR-7",
            file: PathBuf::from(p),
            line: 1,
            level,
            msg,
            fix,
        };
        if traced_by_reference(p) {
            if mention(
                p,
                &files
                    .iter()
                    .filter(|(q, _)| direct.contains(q.as_str()))
                    .collect::<Vec<_>>(),
            ) {
                continue;
            }
            out.push(f(
                Level::Red,
                "no traceable document mentions this file (D-4)".into(),
                None,
            ));
        } else {
            out.push(f(
                Level::Red,
                "nothing traces this file to an R or a Goal (C-38, C-142)".into(),
                Some(format!("add `{p}` as a check in the sr-map, name it in backticks in a dossier row (for example a decision's Compliance), or load it with `mod` from a traced file")),
            ));
        }
    }
    out
}

/// Những gì truy tệp `target` (hay `tệp#hàm`) về lời hứa, mỗi mục một dòng: đích của
/// bảng SR → check `map` (ở `map_path`) kèm R, C, G mà SR ấy truy về; dòng hồ sơ nhắc đường
/// dẫn tệp trong backtick; tệp Rust nạp nó bằng `mod`.
pub fn by_path(
    d: &Dossier,
    map_path: &str,
    map: &BTreeMap<String, (usize, Vec<String>)>,
    files: &[(String, Option<String>)],
    target: &str,
) -> Vec<String> {
    let file = target.split('#').next().unwrap_or(target);
    let g = Graph::new(d);
    let mut out = Vec::new();
    for (sr, (line, ts)) in map {
        for t in ts {
            if t == target || (file == target && t.split('#').next() == Some(file)) {
                let up: Vec<&str> = g
                    .edges
                    .get(sr)
                    .into_iter()
                    .flatten()
                    .map(String::as_str)
                    .filter(|c| ["R-", "C-", "G-"].iter().any(|x| c.starts_with(x)))
                    .collect();
                out.push(format!(
                    "check {map_path}:{line}  {sr} → {t}  ({})",
                    up.join(", ")
                ));
            }
        }
    }
    for t in &d.tables {
        for row in &t.rows {
            if row.cells.iter().skip(1).any(|c| names_path(c, file)) {
                let id = row.cells.first().map(|c| c.trim()).unwrap_or("");
                out.push(format!("row  {}:{}  {id}", t.file.display(), row.line));
            }
        }
    }
    let have: BTreeSet<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
    for (p, t) in files {
        if let Some(t) = t.as_deref().filter(|_| p.ends_with(".rs")) {
            if mod_children(p, t, &|x| have.contains(x))
                .iter()
                .any(|c| c == file)
            {
                out.push(format!("module  {p}  loads {file}"));
            }
        }
    }
    out
}

/// Một đích trong bảng ánh xạ: `đường/dẫn` hoặc `đường/dẫn#tên` (hàm `fn tên` hay `def tên`).
fn target_ok(root: &Path, target: &str) -> Result<(), String> {
    let (path, name) = match target.split_once('#') {
        Some((p, n)) => (p, Some(n)),
        None => (target, None),
    };
    let text =
        std::fs::read_to_string(root.join(path)).map_err(|_| format!("`{path}` does not exist"))?;
    match name {
        Some(n) if !(text.contains(&format!("fn {n}(")) || text.contains(&format!("def {n}("))) => {
            Err(format!("`{path}` has no function `{n}`"))
        }
        _ => Ok(()),
    }
}

/// Đọc `sr-map.toml`: các mục `[SR-n]` với `checks = ["…", …]` (có thể nhiều dòng).
pub fn parse_map(text: &str) -> BTreeMap<String, (usize, Vec<String>)> {
    let mut out: BTreeMap<String, (usize, Vec<String>)> = BTreeMap::new();
    let mut cur: Option<String> = None;
    for (i, raw) in text.lines().enumerate() {
        let l = raw.split(" #").next().unwrap_or(raw).trim();
        if l.starts_with('#') || l.is_empty() {
            continue;
        }
        if let Some(h) = l.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
            let id = h.trim().trim_matches('"').to_string();
            out.insert(id.clone(), (i + 1, Vec::new()));
            cur = Some(id);
            continue;
        }
        if let Some(id) = &cur {
            let entry = out.get_mut(id).unwrap();
            let mut rest = l;
            while let Some(s) = rest.find('"') {
                let after = &rest[s + 1..];
                let Some(e) = after.find('"') else { break };
                entry.1.push(after[..e].to_string());
                rest = &after[e + 1..];
            }
        }
    }
    out
}

/// Bảng SR → check khai ở khoá `sr_map`, đọc dưới `root`; không khai thì rỗng.
pub fn map_at(root: &Path, sr_map: Option<&str>) -> BTreeMap<String, (usize, Vec<String>)> {
    sr_map
        .map(|m| parse_map(&std::fs::read_to_string(root.join(m)).unwrap_or_default()))
        .unwrap_or_default()
}

/// SR-18 với bảng SR → check ở `map_path` (tương đối với `root`; SR-29).
pub fn sr18_at(root: &Path, d: &Dossier, map_path: &Path) -> Vec<Finding> {
    let map_path = map_path.to_path_buf();
    let shown = map_path.display().to_string();
    let f = |line, level, msg: String, fix: String| Finding {
        sr: "SR-18",
        file: map_path.clone(),
        line,
        level,
        msg,
        fix: Some(crate::assurance_case::proof1::fix_for(level, fix)),
    };
    let text = match std::fs::read_to_string(root.join(&map_path)) {
        Ok(t) => t,
        Err(e) => {
            return vec![f(
                1,
                Level::Red,
                format!("cannot read the mapping table: {e}"),
                format!(
                    "create {shown} with one [SR-n] section per SR, or correct `sr_map` in acf.toml (an owner file) to the right path"
                ),
            )]
        }
    };
    let map = parse_map(&text);
    let unknown = d.unknown_codes();
    let srs: BTreeSet<String> = d
        .defined()
        .into_iter()
        .filter(|c| c.starts_with("SR-"))
        .collect();
    let level = |sr: &str| {
        if unknown.contains(sr) {
            Level::Exempt
        } else {
            Level::Red
        }
    };
    let mut out = Vec::new();
    for sr in &srs {
        match map.get(sr) {
            None => out.push(f(
                1,
                level(sr),
                format!("{sr} is not in the mapping table"),
                format!(
                    "add a [{sr}] section with checks = [\"<file>#<function>\"] to {shown}, or add {sr} to the Codes cell of an Unknowns row while it has no check"
                ),
            )),
            Some((line, t)) if t.is_empty() => out.push(f(
                *line,
                level(sr),
                format!("{sr} has no check yet"),
                format!(
                    "write a check for {sr} and list it under [{sr}] ({shown}:{line}) as checks = [\"<file>#<function>\"], or add {sr} to the Codes cell of an Unknowns row while it has none"
                ),
            )),
            Some((line, targets)) => {
                for t in targets {
                    if let Err(e) = target_ok(root, t) {
                        out.push(f(
                            *line,
                            Level::Red,
                            format!("{sr} points to a check that does not exist: {e}"),
                            format!(
                                "correct `{t}` under [{sr}] ({shown}:{line}), or create the file or function it names"
                            ),
                        ));
                    }
                }
            }
        }
    }
    for (id, (line, _)) in &map {
        if !srs.contains(id) && !id.starts_with("AC-") {
            out.push(f(
                *line,
                Level::Red,
                format!("`{id}` is not an SR in the Specification"),
                format!(
                    "remove the [{id}] section ({shown}:{line}), or add an {id} row to the system requirements table if the SR is real"
                ),
            ));
        }
    }
    out
}

/// Tệp mà `acf check` chạy: `acf/src/main.rs` cùng mọi module nó khai, lần theo từng
/// tầng (`mod x;` hay `pub mod x;` ở đầu dòng là `x.rs` hay `x/mod.rs` cạnh tệp khai; C-121,
/// C-122). Module viết liền (`mod x {`) nằm trong chính tệp. `read` đọc một tệp theo đường dẫn
/// từ gốc repo.
pub fn acf_files(read: &dyn Fn(&str) -> Option<String>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut todo = vec![ACF_RS.to_string()];
    while let Some(f) = todo.pop() {
        let Some(text) = read(&f) else {
            out.insert(f);
            continue;
        };
        if !out.insert(f.clone()) {
            continue;
        }
        todo.extend(mod_children(&f, &text, &|p| read(p).is_some()));
    }
    out
}

/// `acf_files` trên đĩa, dưới `root`.
pub fn acf_files_at(root: &Path) -> BTreeSet<String> {
    acf_files(&|p: &str| std::fs::read_to_string(root.join(p)).ok())
}

/// Tệp chạy `acf`.
pub const ACF_RS: &str = "acf/src/main.rs";

/// Chỗ D-28 miễn: cổng R-2, workflow, cấu hình hook, test tích hợp gọi tệp chạy.
const D28_EXEMPT: &[&str] = &[
    "acf/guard/",
    ".github/",
    ".claude/settings.json",
    "acf/tests/",
];

/// Đường dẫn `target` (bỏ `#hàm`) khớp `prefix` theo từng phần đường dẫn.
pub fn path_under(target: &str, prefix: &str) -> bool {
    let t = target.split('#').next().unwrap_or(target);
    let p = prefix
        .split('#')
        .next()
        .unwrap_or(prefix)
        .trim_end_matches('/');
    !p.is_empty() && (t == p || t.starts_with(&format!("{p}/")))
}

/// Đích trong bảng ánh xạ nằm ngoài code `acf` chạy, không được miễn. Trả (dòng, đích,
/// có khớp Replacee của một dòng PC `open` không).
pub fn d28_outside(
    map: &BTreeMap<String, (usize, Vec<String>)>,
    acf: &BTreeSet<String>,
    replacees: &[String],
) -> Vec<(usize, String, bool)> {
    let mut out = Vec::new();
    for (line, targets) in map.values() {
        for t in targets {
            let file = t.split('#').next().unwrap_or(t);
            if acf.contains(file) || D28_EXEMPT.iter().any(|e| path_under(file, e) || file == *e) {
                continue;
            }
            let old = replacees.iter().any(|r| path_under(file, r));
            out.push((*line, t.clone(), old));
        }
    }
    out
}

/// Với `--base`, cho mọi dự án: đích mới trong bảng SR → check (`now` có mà
/// `before` ở merge-base chưa có) nằm dưới Replacee của một dòng PC `open`. Luật mới không
/// được vào thứ đang bị thay.
pub fn sr53_new(before: &str, now: &str, replacees: &[String]) -> Vec<(usize, String)> {
    let old: BTreeSet<String> = parse_map(before)
        .into_values()
        .flat_map(|(_, t)| t)
        .collect();
    let mut out = Vec::new();
    for (line, targets) in parse_map(now).into_values() {
        for t in targets {
            if !old.contains(&t) && replacees.iter().any(|r| path_under(&t, r)) {
                out.push((line, t));
            }
        }
    }
    out
}

/// Quy tắc riêng của repo này, không phải lời hứa của `acf`. Đích ngoài code
/// `acf` mà khớp Replacee của dòng PC `open` thì chỉ báo; còn lại thì đỏ.
pub fn d28(root: &Path, d: &Dossier) -> Vec<Finding> {
    let map_path = Path::new("acf/sr-map.toml");
    let map = parse_map(&std::fs::read_to_string(root.join(map_path)).unwrap_or_default());
    let acf = acf_files_at(root);
    let reps = crate::assurance_case::decision::open_replacees(d);
    d28_outside(&map, &acf, &reps)
        .into_iter()
        .map(|(line, t, old)| Finding {
            sr: "D-28",
            file: map_path.to_path_buf(),
            line,
            level: if old { Level::Exempt } else { Level::Red },
            msg: if old {
                format!("`{t}` is in a program being replaced (an open Parallel changes row)")
            } else {
                format!("`{t}` is not code that `acf check` runs")
            },
            fix: Some(format!(
                "move the check into a file that {ACF_RS} loads, and point the sr-map entry there"
            )),
        })
        .collect()
}

/// Đọc mọi tệp git theo dõi.
/// Tệp của dự án trong repo git: tệp git theo dõi cộng tệp chưa theo dõi mà `.gitignore`
/// không bỏ (`git ls-files --cached --others --exclude-standard`), chỉ tệp còn trên đĩa,
/// đã xếp. Ngoài repo git (hay không có git) thì `None`, để nơi gọi duyệt thư mục như cũ.
pub fn project_paths(root: &Path) -> Option<Vec<String>> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let mut paths: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter(|p| !p.is_empty() && root.join(p).is_file())
        .map(str::to_string)
        .collect();
    paths.sort();
    paths.dedup();
    Some(paths)
}

/// Tên ở gốc của các tệp dự án (`project_paths`): thành phần đầu của mỗi đường dẫn.
pub fn project_root_names(root: &Path) -> Option<std::collections::BTreeSet<String>> {
    project_paths(root).map(|ps| {
        ps.iter()
            .map(|p| p.split('/').next().unwrap_or(p).to_string())
            .collect()
    })
}

pub fn load_files(root: &Path) -> Result<Vec<(String, Option<String>)>, String> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z"])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(|p| (p.to_string(), std::fs::read_to_string(root.join(p)).ok()))
        .collect())
}

/// SR-12 với bảng ở `map_path`.
pub fn sr12_at(root: &Path, d: &Dossier, map_path: &Path) -> Vec<Finding> {
    let map_path = map_path.to_path_buf();
    let map = std::fs::read_to_string(root.join(&map_path))
        .map(|t| parse_map(&t))
        .unwrap_or_default();
    let unknown = d.unknown_codes();
    let mut out = Vec::new();
    for ac in d.defined().into_iter().filter(|c| c.starts_with("AC-")) {
        let level = if unknown.contains(&ac) {
            Level::Exempt
        } else {
            Level::Red
        };
        let f = |line, level, msg: String| Finding {
            sr: "SR-12",
            file: map_path.clone(),
            line,
            level,
            msg,
            fix: None,
        };
        match map.get(&ac) {
            Some((line, targets)) if !targets.is_empty() => {
                for t in targets {
                    if let Err(e) = target_ok(root, t) {
                        out.push(f(
                            *line,
                            Level::Red,
                            format!("{ac}: fitness function does not exist: {e}"),
                        ));
                    }
                }
            }
            Some((line, _)) => {
                out.push(f(*line, level, format!("{ac} has no fitness function yet")))
            }
            None => out.push(f(1, level, format!("{ac} is not in the mapping table"))),
        }
    }
    out
}

/// Mọi dòng hồ sơ, đích trong bảng ánh xạ và tệp truy về `r` (để xét lại khi R bị bỏ
/// hay đổi). Trả về các dòng chữ để in.
pub fn impact(
    root: &Path,
    d: &Dossier,
    files: &[(String, Option<String>)],
    r: &str,
) -> Vec<String> {
    // Một bước: dòng nhắc thẳng tới R (SR có R ở Trace, K có R ở Used by, C có R ở Rationale…).
    // Đi xa hơn thì gần như cả hồ sơ đều "truy về" mọi R qua BP-1, nên danh sách vô dụng.
    let g = Graph::new(d);
    let via: BTreeSet<String> = g
        .edges
        .iter()
        .filter(|(c, e)| *c != r && e.contains(r))
        .map(|(c, _)| c.clone())
        .collect();
    let mut out = Vec::new();
    for t in &d.tables {
        for row in &t.rows {
            let id = row.cells.first().map(|c| c.trim()).unwrap_or("");
            if via.contains(id) || id == r {
                out.push(format!("row  {}:{}  {id}", t.file.display(), row.line));
            }
        }
    }
    if let Ok(text) = std::fs::read_to_string(root.join("acf/sr-map.toml")) {
        for (id, (line, targets)) in parse_map(&text) {
            if via.contains(&id) {
                for x in targets {
                    out.push(format!("check acf/sr-map.toml:{line}  {id} → {x}"));
                }
            }
        }
    }
    for (p, text) in files {
        if exempt(p) || p.ends_with(".md") {
            continue;
        }
        if let Some(t) = text {
            let hit: BTreeSet<String> = codes(t)
                .into_iter()
                .filter(|c| c == r || via.contains(c))
                .collect();
            if !hit.is_empty() {
                out.push(format!(
                    "file  {p}  ({})",
                    hit.into_iter().collect::<Vec<_>>().join(", ")
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn d28_code_acf_chay() {
        let files: BTreeMap<&str, &str> = BTreeMap::from([
            (
                ACF_RS,
                "mod x;\n#[cfg(test)]\nmod a;\n    mod b;\nmod tests {\n",
            ),
            ("acf/src/a/mod.rs", "pub mod c;\n"),
            ("acf/src/a/c.rs", "mod d;\n"),
        ]);
        let acf = acf_files(&|p: &str| files.get(p).map(|t| t.to_string()));
        assert_eq!(
            acf.into_iter().collect::<Vec<_>>(),
            vec![
                "acf/src/a/c.rs",
                "acf/src/a/c/d.rs",
                "acf/src/a/mod.rs",
                "acf/src/main.rs",
                "acf/src/x.rs"
            ]
        );
        assert!(
            path_under("old/x.rs#f", "old")
                && path_under("old", "old/")
                && path_under("a.rs#f", "a.rs#g")
        );
        assert!(!path_under("older/x.rs", "old") && !path_under("x", "") && !path_under("a", "#f"));
    }

    #[test]
    fn d28_dich_ngoai_acf() {
        let map = parse_map("[SR-1]\nchecks = [\"acf/src/a.rs#f\", \"acf/src/main.rs#g\", \"acf/src/old.rs#h\", \"acf/src/new.rs\", \"acf/guard/main.rs#k\", \".github/workflows/c.yml\", \".claude/settings.json\", \"acf/tests/t.rs#m\"]\n");
        let acf = acf_files(&|p: &str| (p == ACF_RS).then(|| "mod a;\n".to_string()));
        let reps = vec!["acf/src/old.rs".to_string()];
        assert_eq!(
            d28_outside(&map, &acf, &reps),
            vec![
                (1, "acf/src/old.rs#h".to_string(), true),
                (1, "acf/src/new.rs".to_string(), false)
            ]
        );
    }

    #[test]
    fn sr53_dich_moi_vao_replacee() {
        let reps = vec!["src/old".to_string(), "lib/a.rs".to_string()];
        let now = "[SR-1]\nchecks = [\"src/old/x.rs#f\", \"src/older.rs\", \"lib/a.rs#g\"]\n[SR-2]\nchecks = [\"src/new.rs\"]\n";
        assert_eq!(
            sr53_new("", now, &reps),
            vec![
                (1, "src/old/x.rs#f".to_string()),
                (1, "lib/a.rs#g".to_string())
            ]
        );
        assert_eq!(
            sr53_new("[SR-9]\nchecks = [\"src/old/x.rs#f\"]\n", now, &reps),
            vec![(1, "lib/a.rs#g".to_string())],
            "đích đã có ở merge-base thì không tính"
        );
        assert!(sr53_new("", now, &[]).is_empty());
    }

    #[test]
    fn d28_tren_ho_so() {
        let pc = "| ID | Replacee | Replacer | Rationale | Closes with | Status |\n|---|---|---|---|---|---|\n| PC-1 | `acf/src/old.rs` | x | C-1 | SL-1 | open |\n| PC-2 | acf/src/new.rs | x | C-1 | SL-1 | closed |\n";
        let root = crate::testutil::dir(&[
            (
                "acf/sr-map.toml",
                "[SR-1]\nchecks = [\"acf/src/old.rs#h\", \"acf/src/new.rs\", \"acf/src/a.rs\"]\n",
            ),
            ("acf/src/main.rs", "mod a;\n"),
        ]);
        let d = Dossier::from_texts(&[("solution-space/design.md", pc)]);
        let got: Vec<(Level, String)> = d28(&root, &d)
            .into_iter()
            .map(|f| (f.level, f.msg))
            .collect();
        assert_eq!(
            got,
            vec![
                (Level::Exempt, "`acf/src/old.rs#h` is in a program being replaced (an open Parallel changes row)".to_string()),
                (Level::Red, "`acf/src/new.rs` is not code that `acf check` runs".to_string()),
            ]
        );
    }

    fn dossier() -> Dossier {
        Dossier::from_texts(&[(
            "s.md",
            "| ID | Text | Trace |\n|---|---|---|\n| R-1 | x | G-1 |\n| SR-1 | y | R-1 |\n| SR-2 | z | R-1 |\n| KL-1 | w | |\n",
        )])
    }

    fn file(p: &str, t: &str) -> (String, Option<String>) {
        (p.to_string(), Some(t.to_string()))
    }

    #[test]
    fn tep_truy_duoc() {
        assert!(exempt(".github/x") && exempt("acf/Cargo.lock") && !exempt("drafts/a.md"));
        assert!(!exempt("a.rs") && !exempt("acf/src/x.rs"));
        let g = Graph::new(&dossier());
        let lone = vec![file("figures/t.svg", "R-1 figures/t.svg")];
        assert_eq!(
            sr7(&g, &dossier(), &BTreeMap::new(), &lone).len(),
            1,
            "hình tự nhắc tên mình không tính"
        );
    }

    #[test]
    fn bang_anh_xa_tren_thu_muc() {
        let d = crate::testutil::dir(&[
            ("a.rs", "fn f() {}"),
            ("acf/sr-map.toml", "[SR-1]\nchecks = [\"a.rs#f\"]\n[SR-2]\nchecks = [\"a.rs#g\", \"b.rs\"]\n[SR-9]\nchecks = []\n[AC-1]\nchecks = []\n"),
        ]);
        assert!(target_ok(&d, "a.rs#f").is_ok());
        assert!(target_ok(&d, "a.rs").is_ok());
        assert!(target_ok(&d, "a.rs#g").is_err());
        assert!(target_ok(&d, "b.rs").is_err());
        let ds = Dossier::from_texts(&[(
            "s.md",
            "| ID | X | Trace |\n|---|---|---|\n| SR-1 | y | R-1 |\n| SR-2 | z | R-1 |\n| SR-3 | z | R-1 |\n| SR-9 | z | R-1 |\n| AC-1 | a | R-1 |\n| AC-2 | a | R-1 |\n\n| Codes | Unknown (TBD/TBR) | Answered by |\n|---|---|---|\n| SR-3, AC-2 | x | y |\n",
        )]);
        let f18 = sr18_at(&d, &ds, Path::new("acf/sr-map.toml"));
        let red: Vec<&str> = f18
            .iter()
            .filter(|f| f.level == Level::Red)
            .map(|f| f.msg.as_str())
            .collect();
        assert_eq!(red.len(), 3, "{red:?}");
        assert!(red
            .iter()
            .any(|m| m.contains("SR-2") && m.contains("function `g`")));
        assert!(red.iter().any(|m| m.contains("SR-9 has no check yet")));
        assert_eq!(f18.iter().filter(|f| f.level == Level::Exempt).count(), 1);
        let f12 = sr12_at(&d, &ds, Path::new("acf/sr-map.toml"));
        assert_eq!(f12.iter().filter(|f| f.level == Level::Red).count(), 1);
        assert_eq!(f12.iter().filter(|f| f.level == Level::Exempt).count(), 1);
        let ok = crate::testutil::dir(&[
            ("a.rs", "fn f() {}"),
            (
                "acf/sr-map.toml",
                "[SR-1]\nchecks = [\"a.rs#f\"]\n[AC-1]\nchecks = [\"a.rs#f\"]\n",
            ),
        ]);
        let ds1 = Dossier::from_texts(&[(
            "s.md",
            "| ID | X | Trace |\n|---|---|---|\n| SR-1 | y | R-1 |\n| AC-1 | a | R-1 |\n",
        )]);
        assert!(sr18_at(&ok, &ds1, Path::new("acf/sr-map.toml")).is_empty());
        assert!(sr12_at(&ok, &ds1, Path::new("acf/sr-map.toml")).is_empty());
        let missing = crate::testutil::dir(&[("acf/sr-map.toml", "[AC-1]\nchecks = [\"x.rs\"]\n")]);
        assert_eq!(
            sr12_at(&missing, &ds1, Path::new("acf/sr-map.toml")).len(),
            1
        );
    }

    #[test]
    fn tep_truy_duoc_cu() {
        let g = Graph::new(&dossier());
        assert!(g.reaches_goal("SR-1"));
        assert!(!g.reaches_goal("KL-1"));
        assert!(!g.reaches_goal("SR-9"));
        let files = vec![
            file("a.rs", "// SR-1"),
            file("b.rs", "// KL-1, SR-9"),
            file("README.md", "R-1 ![h](figures/x.svg)"),
            file("figures/x.svg", "<svg/>"),
            file("figures/y.svg", "<svg/>"),
            file("figures/z.svg", "<svg/>"),
            file("n.md", "figures/z.svg"),
            file("acf/Cargo.lock", ""),
        ];
        let out = sr7(&g, &dossier(), &BTreeMap::new(), &files);
        let red: Vec<_> = out
            .iter()
            .filter(|f| f.level == Level::Red)
            .map(|f| f.file.display().to_string())
            .collect();
        // Hình chỉ tài liệu không truy được nhắc tới thì đỏ, như tài liệu đó.
        assert_eq!(red, vec!["b.rs", "figures/y.svg", "figures/z.svg", "n.md"]);
    }

    #[test]
    fn sr7_truy_theo_bang_dong_va_module() {
        let d = Dossier::from_texts(&[(
            "s.md",
            "| ID | Text | Trace |\n|---|---|---|\n| R-1 | x | G-1 |\n| SR-1 | y | R-1 |\n| SR-9 | z | |\n| D-1 | `src/d.rs` | SR-1 |\n| D-2 | `src/e.rs` | |\n",
        )]);
        let g = Graph::new(&d);
        let map =
            parse_map("[SR-1]\nchecks = [\"src/main.rs#f\"]\n[SR-9]\nchecks = [\"src/n.rs\"]\n");
        let files = vec![
            file("src/main.rs", "mod a;\npub mod b;\n"),
            file("src/a.rs", "fn x() {}"),
            file("src/b/mod.rs", "mod c;\n"),
            file("src/b/c.rs", ""),
            file("src/d.rs", "mod k;\n"),
            file("src/d/k.rs", ""),
            file("src/e.rs", ""),
            file("src/n.rs", ""),
            file("src/lone.rs", "mod a;\n"),
            file("src/dd.rs", ""),
        ];
        let red: Vec<String> = sr7(&g, &d, &map, &files)
            .into_iter()
            .map(|f| f.file.display().to_string())
            .collect();
        assert_eq!(
            red,
            vec!["src/e.rs", "src/n.rs", "src/lone.rs", "src/dd.rs"]
        );
        let l = by_path(&d, "m.toml", &map, &files, "src/main.rs");
        assert_eq!(l, vec!["check m.toml:1  SR-1 → src/main.rs#f  (R-1)"]);
        assert_eq!(
            by_path(&d, "m.toml", &map, &files, "src/main.rs#g"),
            Vec::<String>::new()
        );
        assert_eq!(
            by_path(&d, "m.toml", &map, &files, "src/main.rs#f").len(),
            1
        );
        assert_eq!(
            by_path(&d, "m.toml", &map, &files, "src/d.rs"),
            vec!["row  s.md:6  D-1"]
        );
        assert_eq!(
            by_path(&d, "m.toml", &map, &files, "src/b/c.rs"),
            vec!["module  src/b/mod.rs  loads src/b/c.rs"]
        );
        assert!(names_path("x `a.rs#f` y", "a.rs") && !names_path("`aa.rs`", "a.rs"));
    }

    #[test]
    fn doc_bang_theo_khoa() {
        let root = crate::testutil::dir(&[("m.toml", "[SR-1]\nchecks = [\"a.rs\"]\n")]);
        assert_eq!(map_at(&root, Some("m.toml")).len(), 1);
        assert!(map_at(&root, None).is_empty());
        assert!(map_at(&root, Some("nope.toml")).is_empty());
    }

    #[test]
    fn anh_huong_cua_r() {
        let d = dossier();
        let files = vec![
            file("a.rs", "// SR-1"),
            file("b.rs", "// KL-1"),
            file("n.md", "SR-1"),
        ];
        let out = impact(Path::new("."), &d, &files, "R-1");
        assert!(out.iter().any(|l| l.ends_with("SR-1")));
        assert!(out.iter().any(|l| l.ends_with("SR-2")));
        assert!(out.iter().any(|l| l.contains("a.rs")));
        assert!(!out.iter().any(|l| l.contains("b.rs") || l.contains("n.md")));
        assert!(impact(Path::new("."), &d, &files, "R-1")
            .iter()
            .any(|l| l.ends_with(" R-1")));
    }

    #[test]
    fn doc_bang_anh_xa() {
        let m = parse_map(
            "# x\n[SR-1]\nchecks = [\"a.rs#f\", # c\n  \"b.yml\"]\n[SR-2]\nchecks = []\n",
        );
        assert_eq!(m["SR-1"].1, vec!["a.rs#f", "b.yml"]);
        assert!(m["SR-2"].1.is_empty());
    }

    #[test]
    fn sr43_fix_sr18() {
        let root = std::env::temp_dir().join(format!("acf-sr43-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("m.toml"),
            "[SR-1]\nchecks = []\n\n[SR-2]\nchecks = [\"x.rs#f\"]\n\n[SR-9]\nchecks = []\n",
        )
        .unwrap();
        let d = Dossier::from_texts(&[
            (
                "s.md",
                "| ID | System requirement | Trace |\n|---|---|---|\n| SR-1 | x | R-1 |\n| SR-2 | y | R-1 |\n| SR-3 | z | R-1 |\n",
            ),
            (
                "u.md",
                "| Unknown (TBD/TBR) | Codes |\n|---|---|\n| x | SR-3 |\n",
            ),
        ]);
        let got: Vec<String> = sr18_at(&root, &d, Path::new("m.toml"))
            .into_iter()
            .filter_map(|f| f.fix)
            .collect();
        assert_eq!(
            got,
            [
                "write a check for SR-1 and list it under [SR-1] (m.toml:1) as checks = [\"<file>#<function>\"], or add SR-1 to the Codes cell of an Unknowns row while it has none",
                "correct `x.rs#f` under [SR-2] (m.toml:4), or create the file or function it names",
                "none needed now (exempt by an Unknowns row); when it is answered, add a [SR-3] section with checks = [\"<file>#<function>\"] to m.toml, or add SR-3 to the Codes cell of an Unknowns row while it has no check",
                "remove the [SR-9] section (m.toml:7), or add an SR-9 row to the system requirements table if the SR is real",
            ]
        );
        let got: Vec<String> = sr18_at(&root, &d, Path::new("nope.toml"))
            .into_iter()
            .filter_map(|f| f.fix)
            .collect();
        assert_eq!(
            got,
            ["create nope.toml with one [SR-n] section per SR, or correct `sr_map` in acf.toml (an owner file) to the right path"]
        );
        std::fs::remove_dir_all(&root).ok();
    }
}
