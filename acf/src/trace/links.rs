//! SR-13, documentation debt "tài liệu lỗi thời" (D-18): link nội bộ gãy trong tệp `.md`.
//! Theo Martraire, *Living Documentation*, `isbn-9780134689418` mục 247: dùng broken link
//! checker để phát hiện link gãy trước người đọc; đó là một reconciliation mechanism (mục 95).
//!
//! Xét link markdown `[chữ](đích)` và `![chữ](đích)`, trừ đích có scheme (`http:`, `mailto:`…).
//! Đích là đường dẫn tương đối với thư mục của tệp, phải là tệp git đang theo dõi hoặc thư mục
//! chứa tệp đó; phần `#neo` phải khớp một tiêu đề của tệp `.md` đích (slug kiểu GitHub).
//! Link trong khối mã hay trong backtick không xét.

use crate::assurance_case::proof1::{Finding, Level};

/// Các link (dòng, đích) của một văn bản markdown.
pub fn links(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut fenced = false;
    for (i, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let mut ticks = 0;
        let mut rest = line;
        let mut offset = 0;
        while let Some(j) = rest.find("](") {
            ticks += rest[..j].matches('`').count();
            let after = &rest[j + 2..];
            let Some(end) = after.find(')') else { break };
            if ticks % 2 == 0 {
                out.push((i + 1, after[..end].trim().to_string()));
            }
            ticks += after[..end].matches('`').count();
            offset += j + 2 + end;
            rest = &line[offset..];
        }
    }
    out
}

/// Slug của tiêu đề theo GitHub: chữ thường, bỏ dấu câu trừ `-` và `_`, khoảng trắng thành `-`.
pub fn slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

fn anchors(text: &str) -> Vec<String> {
    let mut fenced = false;
    let mut out = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if !fenced && line.starts_with('#') {
            out.push(slug(line.trim_start_matches('#')));
        }
    }
    out
}

/// Ghép `base` (thư mục của tệp) với đích tương đối; `None` nếu đi ra ngoài gốc repo.
fn join(base: &str, target: &str) -> Option<String> {
    let mut parts: Vec<&str> = base.split('/').filter(|p| !p.is_empty()).collect();
    for p in target.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            p => parts.push(p),
        }
    }
    Some(parts.join("/"))
}

fn has_scheme(target: &str) -> bool {
    target.split_once(':').is_some_and(|(s, _)| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
    })
}

/// Lỗi của một link, hoặc None nếu đúng.
pub fn problem(from: &str, target: &str, files: &[(String, Option<String>)]) -> Option<String> {
    if target.is_empty() || has_scheme(target) {
        return None;
    }
    let target = target.split_whitespace().next().unwrap_or("");
    let (path, anchor) = target.split_once('#').unwrap_or((target, ""));
    let dir = from.rsplit_once('/').map_or("", |(d, _)| d);
    let resolved = if path.is_empty() {
        from.to_string()
    } else {
        match join(dir, path) {
            Some(p) => p,
            None => return Some(format!("link `{target}` points outside the repo")),
        }
    };
    let file = files.iter().find(|(p, _)| *p == resolved);
    let is_dir = files
        .iter()
        .any(|(p, _)| p.starts_with(&format!("{}/", resolved.trim_end_matches('/'))));
    if file.is_none() && !is_dir {
        return Some(format!("link `{target}`: `{resolved}` does not exist"));
    }
    if anchor.is_empty() {
        return None;
    }
    match file {
        Some((p, Some(text))) if p.ends_with(".md") => (!anchors(text).iter().any(|a| a == anchor))
            .then(|| format!("link `{target}`: no heading `#{anchor}` in `{p}`")),
        _ => None,
    }
}

pub fn sr13_links(files: &[(String, Option<String>)]) -> Vec<Finding> {
    let mut out = Vec::new();
    for (path, text) in files {
        let Some(text) = text.as_deref().filter(|_| path.ends_with(".md")) else {
            continue;
        };
        for (line, target) in links(text) {
            if let Some(msg) = problem(path, &target, files) {
                out.push(Finding {
                    sr: "SR-13",
                    file: path.into(),
                    line,
                    level: Level::Red,
                    msg,
                    fix: None,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files() -> Vec<(String, Option<String>)> {
        vec![
            (
                "README.md".into(),
                Some("# Title\n## Positioning and core\n```\n## Not a heading\n```\n".into()),
            ),
            ("docs/a.md".into(), Some("## A, b: c\n".into())),
            ("figures/x.svg".into(), None),
        ]
    }

    #[test]
    fn tim_link() {
        let t = "a [x](a.md) ![h](f/x.svg) `[y](no.md)` [z](b.md#c)\n```\n[w](q.md)\n```\n[e](  e.md  )";
        let l = links(t);
        assert_eq!(
            l,
            vec![
                (1, "a.md".to_string()),
                (1, "f/x.svg".to_string()),
                (1, "b.md#c".to_string()),
                (5, "e.md".to_string())
            ]
        );
        assert!(links("[a](b").is_empty());
        // Backtick trong đích được đếm: link sau nằm trong backtick nên không xét.
        assert_eq!(links("[a](x`y) [b](c.md)`"), vec![(1, "x`y".to_string())]);
        // Đích dài hơn đoạn trước nó: vị trí tìm tiếp phải đi qua cả đích.
        assert_eq!(
            links("[a](abcdefgh.md) [b](c.md)"),
            vec![(1, "abcdefgh.md".to_string()), (1, "c.md".to_string())]
        );
        assert_eq!(links("`a` [b](c.md)"), vec![(1, "c.md".to_string())]);
    }

    #[test]
    fn slug_kieu_github() {
        assert_eq!(slug(" Positioning and core"), "positioning-and-core");
        assert_eq!(slug("A, b: c"), "a-b-c");
        assert_eq!(slug("Choices: four quadrants"), "choices-four-quadrants");
        assert_eq!(slug("x_y-z"), "x_y-z");
    }

    #[test]
    fn noi_duong_dan() {
        assert_eq!(join("docs", "../README.md").as_deref(), Some("README.md"));
        assert_eq!(join("", "./a/b.md").as_deref(), Some("a/b.md"));
        assert_eq!(join("", "../x"), None);
    }

    #[test]
    fn tung_link() {
        let f = files();
        assert_eq!(problem("README.md", "figures/x.svg", &f), None);
        assert_eq!(problem("README.md", "docs/a.md#a-b-c", &f), None);
        assert_eq!(problem("README.md", "#positioning-and-core", &f), None);
        assert_eq!(problem("docs/a.md", "../README.md#title", &f), None);
        assert_eq!(problem("README.md", "docs/", &f), None);
        assert_eq!(problem("README.md", "docs", &f), None);
        assert_eq!(problem("README.md", "https://x.y/z", &f), None);
        assert_eq!(problem("README.md", "mailto:a@b", &f), None);
        assert_eq!(problem("README.md", "", &f), None);
        assert_eq!(problem("README.md", "figures/x.svg#a", &f), None);
        let mut g = f.clone();
        g.push(("n.txt".into(), Some("# h\n".into())));
        assert_eq!(problem("README.md", "n.txt#zz", &g), None);
        assert_eq!(
            problem("README.md", "a.md \"title\"", &f).unwrap(),
            "link `a.md`: `a.md` does not exist"
        );
        assert!(problem("README.md", "#not-a-heading", &f)
            .unwrap()
            .contains("no heading"));
        assert!(problem("README.md", "../x.md", &f)
            .unwrap()
            .contains("outside"));
        assert!(problem("docs/a.md", "README.md", &f)
            .unwrap()
            .contains("docs/README.md"));
    }

    #[test]
    fn scheme() {
        assert!(has_scheme("https://a"));
        assert!(has_scheme("git+ssh://a"));
        assert!(!has_scheme(":a"));
        assert!(!has_scheme("a b:c"));
        assert!(!has_scheme("a.md"));
    }

    #[test]
    fn bao_do_tren_tep_md() {
        let mut f = files();
        f.push(("b.md".into(), Some("[a](README.md)\n[b](gone.md)\n".into())));
        f.push(("c.txt".into(), Some("[b](gone.md)\n".into())));
        let r = sr13_links(&f);
        assert_eq!(r.len(), 1);
        assert_eq!(
            (r[0].file.to_str(), r[0].line, r[0].level),
            (Some("b.md"), 2, Level::Red)
        );
        assert_eq!(r[0].sr, "SR-13");
    }
}
