//! Phạm vi đọc của một lần cold read (SR-15, C-27; viết lại bằng Rust theo C-39).
//!
//! Đọc nhật ký (JSONL) của phiên agent cold read, lấy mọi lần gọi công cụ, so tệp được
//! chạm với `acf/cold-read-allow.txt`. Chạm ngoài danh sách thì lần cold read đó không
//! được tính. Đỏ ở đây chỉ báo, không chặn merge.

use crate::json::{self, Value};
use std::path::Path;

/// Khớp glob kiểu `fnmatch`: `*` khớp mọi chuỗi (kể cả `/`), `?` khớp một ký tự.
pub fn glob(pattern: &str, s: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = s.chars().collect();
    let (mut pi, mut ti, mut star, mut mark) = (0, 0, None, 0);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ti;
            pi += 1;
        } else if let Some(sp) = star {
            pi = sp + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    p[pi..].iter().all(|c| *c == '*')
}

fn tool_calls(v: &Value, out: &mut Vec<(String, Value)>) {
    match v {
        Value::Obj(kv) => {
            if v.get("type").and_then(Value::as_str) == Some("tool_use") {
                if let Some(name) = v.get("name").and_then(Value::as_str) {
                    out.push((
                        name.to_string(),
                        v.get("input").cloned().unwrap_or(Value::Obj(vec![])),
                    ));
                }
            }
            for (_, x) in kv {
                tool_calls(x, out);
            }
        }
        Value::Arr(a) => a.iter().for_each(|x| tool_calls(x, out)),
        _ => {}
    }
}

/// Đường dẫn tương đối với gốc repo; `None` nếu nằm ngoài repo.
fn relative(path: &str, root: &str) -> Option<String> {
    let mut p = path.replace('\\', "/");
    let r = root.replace('\\', "/");
    let r = r.trim_end_matches('/');
    if p.to_lowercase()
        .starts_with(&format!("{}/", r.to_lowercase()))
    {
        p = p[r.len() + 1..].to_string();
    } else if p.starts_with('/') || p.get(1..3) == Some(":/") {
        return None;
    }
    while let Some(rest) = p.strip_prefix("./") {
        p = rest.to_string();
    }
    Some(if p.is_empty() { ".".into() } else { p })
}

/// Các chỗ đọc vòng quanh danh sách tệp: qua GitHub API, lịch sử git, hay tệp thô.
fn detours(cmd: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (i, _) in cmd.match_indices("gh api ") {
        let arg = cmd[i + 7..].split_whitespace().next().unwrap_or("");
        for k in [
            "contents", "pulls", "commits", "git/", "compare", "issues", "tarball", "zipball",
        ] {
            if arg.contains(&format!("/{k}")) {
                out.push(k.trim_end_matches('/').to_string());
            }
        }
    }
    for k in [
        "log", "show", "diff", "ls-files", "ls-tree", "cat-file", "grep",
    ] {
        let w = format!("git {k}");
        if cmd.match_indices(&w).any(|(i, _)| {
            let after = cmd[i + w.len()..].chars().next();
            let before = cmd[..i].chars().last();
            !after.is_some_and(|c| c.is_alphanumeric() || c == '-')
                && !before.is_some_and(|c| c.is_alphanumeric())
        }) {
            out.push(k.to_string());
        }
    }
    if cmd.contains("raw.githubusercontent.com") {
        out.push("raw.githubusercontent.com".into());
    }
    out.sort();
    out.dedup();
    out
}

/// Trả về các chỗ lố. `Err` khi nhật ký không có lần gọi công cụ nào: không có bằng chứng
/// agent đã đọc gì thì không được coi là xanh.
pub fn breaches(
    transcript: &str,
    root: &str,
    patterns: &[String],
    files: &[String],
) -> Result<Vec<String>, String> {
    let mut calls = Vec::new();
    for line in transcript.lines() {
        if let Ok(v) = json::parse(line) {
            tool_calls(&v, &mut calls);
        }
    }
    if calls.is_empty() {
        return Err("the log has no tool calls, or is the wrong file".into());
    }
    let ok = |rel: &str| patterns.iter().any(|p| glob(p, rel));
    let arg = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let mut out = Vec::new();
    for (name, input) in &calls {
        match name.as_str() {
            "Read" | "NotebookRead" => {
                let key = if name == "Read" {
                    "file_path"
                } else {
                    "notebook_path"
                };
                let raw = arg(input, key);
                if !relative(&raw, root).is_some_and(|r| ok(&r)) {
                    out.push(format!("{name}: {raw}"));
                }
            }
            "Grep" | "Glob" => {
                let raw = arg(input, "path");
                let target = relative(if raw.is_empty() { "." } else { &raw }, root)
                    .unwrap_or("<outside the repo>".into());
                if !ok(&target) {
                    out.push(format!(
                        "{name} on '{target}' (searches wider than the allowed list)"
                    ));
                }
            }
            "Bash" | "PowerShell" => {
                let cmd = arg(input, "command").replace('\\', "/");
                let d = detours(&cmd);
                if !d.is_empty() {
                    out.push(format!("{name}: reads around via {}", d.join(", ")));
                }
                let mut touched: Vec<&String> = files
                    .iter()
                    .filter(|f| cmd.contains(f.as_str()) && !ok(f))
                    .collect();
                touched.sort();
                touched.dedup();
                if !touched.is_empty() {
                    let t: Vec<&str> = touched.iter().map(|s| s.as_str()).collect();
                    out.push(format!("{name}: touches {}", t.join(", ")));
                }
            }
            "Edit" | "Write" | "NotebookEdit" | "MultiEdit" => {
                out.push(format!("{name}: a cold read may only read"))
            }
            _ => {}
        }
    }
    Ok(out)
}

/// Mọi tệp trong repo, đường dẫn tương đối dùng `/`: tệp dự án theo git
/// (`trace::project_paths`), ngoài repo git thì mọi tệp trừ `.git/` và `target/`.
pub fn repo_files(root: &Path) -> Vec<String> {
    if let Some(paths) = crate::trace::project_paths(root) {
        return paths;
    }
    fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name();
            if name == ".git" || name == "target" {
                continue;
            }
            if p.is_dir() {
                walk(&p, root, out);
            } else if let Ok(rel) = p.strip_prefix(root) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out
}

/// SR-15 trong `acf check --cold-read <nhật ký>`: mỗi chỗ đọc lố là một MARK, chỉ báo,
/// không chặn merge. Nhật ký không có lần gọi công cụ nào cũng là một MARK.
pub fn sr15(
    log_path: &str,
    log: &str,
    root: &Path,
    allow: &str,
) -> Vec<crate::assurance_case::proof1::Finding> {
    let root_abs = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let root_str = root_abs
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .to_string();
    let msgs = match breaches(log, &root_str, &patterns(allow), &repo_files(&root_abs)) {
        Err(e) => vec![e],
        Ok(b) => b
            .into_iter()
            .map(|x| format!("read outside the allowed list: {x}"))
            .collect(),
    };
    msgs.into_iter()
        .map(|msg| crate::assurance_case::proof1::Finding {
            sr: "SR-15",
            file: log_path.into(),
            line: 0,
            level: crate::assurance_case::proof1::Level::Mark,
            msg,
            fix: None,
        })
        .collect()
}

pub fn patterns(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(name: &str, input: &str) -> String {
        format!(
            r#"{{"message": {{"content": [{{"type": "tool_use", "name": "{name}", "input": {input}}}]}}}}"#
        )
    }

    #[test]
    fn khop_glob() {
        assert!(glob("a*c", "abbc"));
        assert!(glob("*?", "a*"), "chữ `*` trong đường dẫn");
        assert!(glob("a*bc", "abxbc"));
        assert!(!glob("ab", "a"));
        assert!(!glob("a*c", "abd"));
        assert!(glob("*", ""));
    }

    #[test]
    fn duong_dan_ngoai_repo() {
        assert_eq!(relative("D:/x/y.md", "C:/r"), None);
        assert_eq!(relative("/etc/x", "C:/r"), None);
        assert_eq!(relative("a/b.md", "C:/r").as_deref(), Some("a/b.md"));
        assert_eq!(relative("C:/r", "C:/r/").as_deref(), None);
    }

    #[test]
    fn tep_va_mau() {
        let d = crate::testutil::dir(&[
            ("a.md", "x"),
            ("s/b.rs", "y"),
            ("target/t", "z"),
            (".git/c", "w"),
        ]);
        let mut f = repo_files(&d);
        f.sort();
        assert_eq!(f, vec!["a.md", "s/b.rs"]);
        assert_eq!(patterns("# chú\n\n a.md \n#b\nc/*\n"), vec!["a.md", "c/*"]);
    }

    #[test]
    fn khop_glob_cu() {
        assert!(glob("README.md", "README.md"));
        assert!(glob("problem-space/*", "problem-space/a/b.md"));
        assert!(!glob("README.md", "readme.md"));
        assert!(glob("*.md", "a.md"));
    }

    #[test]
    fn pham_vi() {
        let pats = vec!["README.md".to_string(), "choices.md".to_string()];
        let files = vec!["README.md".to_string(), "acf/src/main.rs".to_string()];
        let log = [
            call("Read", r#"{"file_path": "C:\\r\\README.md"}"#),
            call("Read", r#"{"file_path": "C:\\r\\checks\\src\\main.rs"}"#),
            call("Grep", r#"{"pattern": "x"}"#),
            call(
                "Bash",
                r#"{"command": "git log -p && cat acf/src/main.rs"}"#,
            ),
            call("Bash", r#"{"command": "gh api repos/o/r/contents/x"}"#),
            call("Write", r#"{"file_path": "x"}"#),
        ]
        .join("\n");
        let b = breaches(&log, "C:/r", &pats, &files).unwrap();
        assert_eq!(b.len(), 6, "{b:?}");
        assert!(b[0].contains("main.rs"));
        assert!(b[1].contains("'.'"));
        assert!(b[2].contains("log"));
        assert!(b[3].contains("touches acf/src/main.rs"));
        assert!(b[4].contains("contents"));
        assert!(b[5].contains("may only read"));
    }

    #[test]
    fn sr15_chi_bao() {
        let d = crate::testutil::dir(&[("a.md", "x"), ("b.md", "y")]);
        let log = [
            call("Read", r#"{"file_path": "a.md"}"#),
            call("Read", r#"{"file_path": "b.md"}"#),
        ]
        .join("\n");
        let f = sr15("log.jsonl", &log, &d, "a.md\n");
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].sr, f[0].level),
            ("SR-15", crate::assurance_case::proof1::Level::Mark)
        );
        assert_eq!(f[0].msg, "read outside the allowed list: Read: b.md");
        assert_eq!(f[0].file, std::path::PathBuf::from("log.jsonl"));
        assert!(sr15("log.jsonl", &log, &d, "*.md\n").is_empty());
        let e = sr15("log.jsonl", "{}", &d, "");
        assert_eq!(e.len(), 1);
        assert!(e[0].msg.contains("no tool calls"), "{}", e[0].msg);
    }

    #[test]
    fn nhat_ky_rong_thi_do() {
        assert!(breaches("{}\n", "C:/r", &[], &[]).is_err());
    }

    #[test]
    fn git_logx_khong_tinh() {
        assert!(detours("git logx; xgit show").is_empty());
        assert_eq!(detours("git show HEAD"), vec!["show"]);
    }
}
