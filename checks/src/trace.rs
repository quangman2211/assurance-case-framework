//! SR-7 (mỗi tệp truy được về một R hay một Goal, C-38, D-4) và SR-18 (mỗi SR có check
//! trong bảng ánh xạ `checks/sr-map.toml`, C-41). Chạy trong job proof1 (D-8).

use crate::proof1::{codes, Dossier, Finding, Level};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};

/// Tệp cấu hình công cụ, miễn SR-7 (C-38, D-4).
fn exempt(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    path.starts_with("drafts/")
        || path.starts_with(".github/")
        || matches!(name, ".gitignore" | "Cargo.toml" | "Cargo.lock" | "rustfmt.toml" | "clippy.toml" | ".editorconfig")
}

/// Tệp chỉ truy được qua tài liệu nhắc tới đường dẫn của nó: hình, và ví dụ (mã trong ví
/// dụ là mã của dự án ví dụ, không phải của repo này).
fn traced_by_reference(path: &str) -> bool {
    path.ends_with(".svg") || path.starts_with("examples/")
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
        if !self.edges.contains_key(start) {
            return false;
        }
        let mut seen = BTreeSet::new();
        let mut q = VecDeque::from([start.to_string()]);
        while let Some(c) = q.pop_front() {
            if !seen.insert(c.clone()) || !self.edges.contains_key(&c) {
                continue;
            }
            if c.starts_with("R-") || c.starts_with("G-") {
                return true;
            }
            q.extend(self.edges[&c].iter().cloned());
        }
        false
    }
}

/// `files`: (đường dẫn, nội dung; None nếu không đọc được thành chữ).
pub fn sr7(g: &Graph, files: &[(String, Option<String>)]) -> Vec<Finding> {
    let direct: BTreeSet<&str> = files
        .iter()
        .filter(|(p, _)| !exempt(p) && !traced_by_reference(p))
        .filter(|(_, t)| t.as_deref().map_or(false, |t| codes(t).iter().any(|c| g.reaches_goal(c))))
        .map(|(p, _)| p.as_str())
        .collect();
    let mention = |p: &str, among: &[&(String, Option<String>)]| {
        let name = p.rsplit('/').next().unwrap_or(p);
        let dir = p.strip_prefix("examples/").and_then(|r| r.split('/').next()).map(|d| format!("examples/{d}"));
        among.iter().any(|(q, t)| {
            q != p
                && t.as_deref().map_or(false, |t| t.contains(name) || dir.as_deref().map_or(false, |d| t.contains(d)))
        })
    };
    let mut out = Vec::new();
    for (p, _) in files {
        if exempt(p) || direct.contains(p.as_str()) {
            continue;
        }
        let f = |level, msg: String| Finding { sr: "SR-7", file: PathBuf::from(p), line: 1, level, msg };
        if traced_by_reference(p) {
            if mention(p, &files.iter().filter(|(q, _)| direct.contains(q.as_str())).collect::<Vec<_>>()) {
                continue;
            }
            if mention(p, &files.iter().filter(|(q, _)| q.starts_with("drafts/")).collect::<Vec<_>>()) {
                out.push(f(Level::Mark, "chỉ bản nháp dùng; miễn như drafts/ (D-4)".into()));
                continue;
            }
            out.push(f(Level::Red, "không tài liệu nào truy được nhắc tới tệp này (D-4)".into()));
        } else {
            out.push(f(Level::Red, "không nhắc tới mã nào truy được về một R hay một Goal (C-38)".into()));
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
    let text = std::fs::read_to_string(root.join(path)).map_err(|_| format!("`{path}` không có"))?;
    match name {
        Some(n) if !(text.contains(&format!("fn {n}(")) || text.contains(&format!("def {n}("))) => {
            Err(format!("`{path}` không có hàm `{n}`"))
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

pub fn sr18(root: &Path, d: &Dossier) -> Vec<Finding> {
    let map_path = PathBuf::from("checks/sr-map.toml");
    let f = |line, level, msg: String| Finding { sr: "SR-18", file: map_path.clone(), line, level, msg };
    let text = match std::fs::read_to_string(root.join(&map_path)) {
        Ok(t) => t,
        Err(e) => return vec![f(1, Level::Red, format!("không đọc được bảng ánh xạ: {e}"))],
    };
    let map = parse_map(&text);
    let unknown = d.unknown_codes();
    let srs: BTreeSet<String> = d.defined().into_iter().filter(|c| c.starts_with("SR-")).collect();
    let level = |sr: &str| if unknown.contains(sr) { Level::Exempt } else { Level::Red };
    let mut out = Vec::new();
    for sr in &srs {
        match map.get(sr) {
            None => out.push(f(1, level(sr), format!("{sr} không có trong bảng ánh xạ"))),
            Some((line, t)) if t.is_empty() => out.push(f(*line, level(sr), format!("{sr} chưa có check nào"))),
            Some((line, targets)) => {
                for t in targets {
                    if let Err(e) = target_ok(root, t) {
                        out.push(f(*line, Level::Red, format!("{sr} trỏ tới check không tồn tại: {e}")));
                    }
                }
            }
        }
    }
    for (id, (line, _)) in &map {
        if !srs.contains(id) {
            out.push(f(*line, Level::Red, format!("`{id}` không phải SR có trong Specification")));
        }
    }
    out
}

/// Đọc mọi tệp git theo dõi (kể cả drafts/, để biết hình nào chỉ bản nháp dùng).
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

#[cfg(test)]
mod tests {
    use super::*;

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
        let g = Graph::new(&dossier());
        assert!(g.reaches_goal("SR-1"));
        assert!(!g.reaches_goal("KL-1"));
        assert!(!g.reaches_goal("SR-9"));
        let files = vec![
            file("a.rs", "// SR-1"),
            file("b.rs", "// KL-1, SR-9"),
            file("README.md", "R-1 ![h](figures/x.svg) examples/vd"),
            file("figures/x.svg", "<svg/>"),
            file("figures/y.svg", "<svg/>"),
            file("figures/z.svg", "<svg/>"),
            file("drafts/n.md", "figures/z.svg"),
            file("examples/vd/p.md", "R-1"),
            file("checks/Cargo.lock", ""),
        ];
        let out = sr7(&g, &files);
        let red: Vec<_> = out.iter().filter(|f| f.level == Level::Red).map(|f| f.file.display().to_string()).collect();
        assert_eq!(red, vec!["b.rs", "figures/y.svg"]);
        assert_eq!(out.iter().filter(|f| f.level == Level::Mark).count(), 1);
    }

    #[test]
    fn doc_bang_anh_xa() {
        let m = parse_map("# x\n[SR-1]\nchecks = [\"a.rs#f\", # c\n  \"b.yml\"]\n[SR-2]\nchecks = []\n");
        assert_eq!(m["SR-1"].1, vec!["a.rs#f", "b.yml"]);
        assert!(m["SR-2"].1.is_empty());
    }
}
