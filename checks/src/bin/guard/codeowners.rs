//! Đọc `.github/CODEOWNERS` và tìm ai giữ một đường dẫn (AC-1, SR-2).
//!
//! GitHub lấy luật khớp **cuối cùng** cho mỗi tệp, nên một dòng thêm ở cuối có thể gỡ
//! chủ dự án khỏi một tệp đã khoá. Hàm `owners_of` làm đúng như vậy để bắt được kiểu đó.

#[derive(Debug, Clone)]
pub struct Rule {
    pub line: usize,
    pub pattern: String,
    pub owners: Vec<String>,
}

pub fn parse(text: &str) -> Vec<Rule> {
    text.lines()
        .enumerate()
        .filter_map(|(i, l)| {
            let l = l.trim();
            if l.is_empty() || l.starts_with('#') {
                return None;
            }
            let mut parts = l.split_whitespace();
            let pattern = parts.next()?.to_string();
            let owners = parts
                .take_while(|p| !p.starts_with('#'))
                .map(String::from)
                .collect();
            Some(Rule {
                line: i + 1,
                pattern,
                owners,
            })
        })
        .collect()
}

/// Mẫu mà check hiểu chắc chắn. Mẫu khác (dấu `*` giữa đường dẫn, `**`, `?`, `[`) bị
/// coi là không hiểu, vì hiểu sai một mẫu là để lọt một tệp khoá.
pub fn supported(pattern: &str) -> bool {
    let p = pattern.trim_start_matches('/');
    if p == "*" {
        return true;
    }
    if let Some(ext) = p.strip_prefix("*.") {
        return !ext.contains(['*', '?', '[', '/']);
    }
    !p.contains(['*', '?', '['])
}

/// Mẫu có khớp đường dẫn (tương đối với gốc repo, dùng `/`) không.
pub fn matches(pattern: &str, path: &str) -> bool {
    let anchored = pattern.starts_with('/');
    let p = pattern.trim_start_matches('/');
    if p == "*" {
        return true;
    }
    if let Some(ext) = p.strip_prefix("*.") {
        return path.ends_with(&format!(".{ext}"));
    }
    let candidates: Vec<&str> = if anchored || p.contains('/') && !p.ends_with('/') {
        vec![path]
    } else {
        // Mẫu không neo khớp ở mọi tầng thư mục.
        let mut v = vec![path];
        v.extend(path.match_indices('/').map(|(i, _)| &path[i + 1..]));
        v
    };
    candidates.iter().any(|c| {
        if let Some(dir) = p.strip_suffix('/') {
            c.starts_with(&format!("{dir}/"))
        } else {
            *c == p || c.starts_with(&format!("{p}/"))
        }
    })
}

/// Người giữ một đường dẫn: chủ của luật khớp cuối cùng. `None` khi không luật nào khớp.
pub fn owners_of<'a>(rules: &'a [Rule], path: &str) -> Option<&'a Rule> {
    rules.iter().rev().find(|r| matches(&r.pattern, path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mau_neo_va_thu_muc() {
        assert!(matches("/choices.md", "choices.md"));
        assert!(!matches("/choices.md", "x/choices.md"));
        assert!(matches("/.github/", ".github/CODEOWNERS"));
        assert!(!matches("/.github/", ".githubx/a"));
        assert!(matches(
            "/checks/src/bin/guard/",
            "checks/src/bin/guard/main.rs"
        ));
        assert!(matches("docs", "a/docs/x.md"));
        assert!(matches("*.md", "a/b.md"));
        assert!(matches("*", "bất kỳ"));
    }

    #[test]
    fn luat_cuoi_cung_thang() {
        let r = parse("/choices.md @chu\n# chú thích\n*.md\n");
        assert_eq!(owners_of(&r, "choices.md").unwrap().owners.len(), 0);
        let r = parse("*.md\n/choices.md @chu\n");
        assert_eq!(owners_of(&r, "choices.md").unwrap().owners, vec!["@chu"]);
    }

    #[test]
    fn mau_khong_hieu() {
        assert!(supported("/a/b.md"));
        assert!(supported("*.md"));
        assert!(!supported("/docs/**/x"));
        assert!(!supported("/a/*/b"));
    }
}
