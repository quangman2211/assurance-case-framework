//! Guard đọc chỗ đặt hồ sơ, bảng SR → check và tệp phải khoá từ `acf.toml`
//! (khoá `dossier`, `sr_map`, `locked_files`). Guard không dùng mã ngoài thư mục
//! này, nên có bộ đọc riêng, chỉ hiểu đủ ba khoá ấy: chuỗi `"…"` và mảng chuỗi
//! `["…", "…"]` (mảng có thể xuống dòng). Khoá khác bỏ qua: `acf check` mới kiểm khoá lạ.

use std::path::Path;

pub const FILE: &str = "acf.toml";

#[derive(Debug, PartialEq)]
pub struct AcfToml {
    pub dossier: String,
    pub sr_map: Option<String>,
    pub locked_files: Vec<String>,
}

/// `Ok(None)` khi không có `acf.toml`: guard làm như cũ.
pub fn load(root: &Path) -> Result<Option<AcfToml>, String> {
    match std::fs::read_to_string(root.join(FILE)) {
        Ok(t) => parse(&t).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("cannot read {FILE}: {e}")),
    }
}

pub fn parse(text: &str) -> Result<AcfToml, String> {
    let mut c = AcfToml {
        dossier: ".".into(),
        sr_map: None,
        locked_files: Vec::new(),
    };
    let mut lines = text.lines().enumerate();
    while let Some((i, line)) = lines.next() {
        // Dòng trống, dòng chú thích (`# …`) và dòng `[bảng]` không có khoá nào trong ba khoá.
        let Some((k, v)) = line.trim().split_once('=') else {
            continue;
        };
        let (k, mut v) = (k.trim(), v.trim().to_string());
        if !matches!(k, "dossier" | "sr_map" | "locked_files") {
            continue;
        }
        let bad = || format!("{FILE}:{}: `{k}` has a value guard cannot read", i + 1);
        if k == "locked_files" {
            while !v.contains(']') {
                let (_, more) = lines.next().ok_or_else(bad)?;
                v.push(' ');
                v.push_str(more.trim());
            }
            let inner = v
                .strip_prefix('[')
                .and_then(|r| r.split_once(']'))
                .map(|(a, _)| a)
                .ok_or_else(bad)?;
            c.locked_files = inner
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| unquote(s).ok_or_else(bad))
                .collect::<Result<_, _>>()?;
        } else {
            let s = unquote(&v).ok_or_else(bad)?;
            if k == "dossier" {
                c.dossier = s;
            } else {
                c.sr_map = Some(s);
            }
        }
    }
    Ok(c)
}

/// `"x"` (có thể kèm chú thích `# …` phía sau) thành `x`.
fn unquote(s: &str) -> Option<String> {
    let rest = s.strip_prefix('"')?;
    let end = rest.find('"')?;
    let tail = rest[end + 1..].trim();
    if !(tail.is_empty() || tail.starts_with('#')) {
        return None;
    }
    Some(rest[..end].to_string())
}

impl AcfToml {
    /// Đường dẫn (tính từ gốc repo) của một tệp trong hồ sơ.
    pub fn in_dossier(&self, rel: &str) -> String {
        match self.dossier.trim_end_matches('/') {
            "" | "." => rel.to_string(),
            d => format!("{d}/{rel}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_ba_khoa() {
        let c = parse(
            "# x\n# dossier = \"y\"\n[t]\ndossier = \"docs\" # hồ sơ\nsr_map = \"m.toml\"\nrequire_trace = true\n\
             owner_files = [\"x.md\"]\nlocked_files = [\"a.md\",\n  \"b/c.md\", ]\n",
        )
        .unwrap();
        assert_eq!(c.dossier, "docs");
        assert_eq!(c.sr_map.as_deref(), Some("m.toml"));
        assert_eq!(c.locked_files, vec!["a.md", "b/c.md"]);
        assert_eq!(c.in_dossier("choices.md"), "docs/choices.md");
        let d = parse("").unwrap();
        assert_eq!(
            (
                d.dossier.as_str(),
                d.sr_map.as_deref(),
                d.locked_files.len()
            ),
            (".", None, 0)
        );
        assert_eq!(d.in_dossier("choices.md"), "choices.md");
    }

    #[test]
    fn gia_tri_la_thi_loi() {
        assert!(parse("dossier = docs\n").unwrap_err().contains(":1:"));
        assert!(parse("locked_files = [\"a\"\n").is_err());
        assert!(parse("locked_files = [a]\n").is_err());
        assert!(parse("sr_map = \"a\" b\n").is_err());
    }

    #[test]
    fn khong_co_tep() {
        let d = std::env::temp_dir().join(format!("acftoml-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(load(&d).unwrap(), None);
        std::fs::write(d.join(FILE), "dossier = \"x\"\n").unwrap();
        assert_eq!(load(&d).unwrap().unwrap().dossier, "x");
        std::fs::remove_dir_all(&d).unwrap();
        // Có mà không đọc được (ở đây là thư mục) thì lỗi, không coi như vắng.
        std::fs::create_dir_all(d.join(FILE)).unwrap();
        assert!(load(&d).is_err());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
