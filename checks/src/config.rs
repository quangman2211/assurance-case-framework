//! `acf.toml` (SR-29, R-7; C-70): cấu hình của một dự án dùng `acf`.
//! Chỉ đọc dạng `khoá = "chuỗi"` và `khoá = ["a", "b"]` trên một dòng; không cần thư viện ngoài (D-1).

use crate::proof1::{Finding, Level};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Cấu hình đã đọc. `present` là có tệp `acf.toml` hay không.
#[derive(Debug, PartialEq)]
pub struct Config {
    pub present: bool,
    pub dossier: String,
    pub sr_map: Option<String>,
    pub public_names: Option<String>,
    pub owner_files: Vec<String>,
    pub methods: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            present: false,
            dossier: ".".into(),
            sr_map: None,
            public_names: None,
            owner_files: Vec::new(),
            methods: Vec::new(),
        }
    }
}

/// Một chuỗi trong ngoặc kép, không chứa ngoặc kép.
fn string(v: &str) -> Option<String> {
    let s = v.strip_prefix('"')?.strip_suffix('"')?;
    (!s.contains('"')).then(|| s.to_string())
}

/// Một mảng chuỗi trên một dòng.
fn array(v: &str) -> Option<Vec<String>> {
    let inner = v.strip_prefix('[')?.strip_suffix(']')?.trim();
    if inner.is_empty() {
        return Some(Vec::new());
    }
    inner.split(',').map(|x| string(x.trim())).collect()
}

/// Đọc `acf.toml`. Lỗi trả (số dòng, lý do).
pub fn parse(text: &str) -> Result<Config, (usize, String)> {
    let mut c = Config {
        present: true,
        ..Config::default()
    };
    let mut seen = BTreeSet::new();
    for (i, raw) in text.lines().enumerate() {
        let n = i + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err((n, format!("expected `key = value`, got `{line}`")));
        };
        let (k, v) = (k.trim(), v.trim());
        if !seen.insert(k.to_string()) {
            return Err((n, format!("`{k}` is set twice")));
        }
        let bad = || (n, format!("`{k}`: value has the wrong form"));
        match k {
            "dossier" => c.dossier = string(v).ok_or_else(bad)?,
            "sr_map" => c.sr_map = Some(string(v).ok_or_else(bad)?),
            "public_names" => c.public_names = Some(string(v).ok_or_else(bad)?),
            "owner_files" => c.owner_files = array(v).ok_or_else(bad)?,
            "methods" => {
                c.methods = array(v).ok_or_else(bad)?;
                if let Some(m) = c.methods.iter().find(|m| crate::method::find(m).is_none()) {
                    return Err((
                        n,
                        format!("unknown method pack `{m}` (available: {})", crate::method::available()),
                    ));
                }
            }
            _ => {
                return Err((
                    n,
                    format!(
                        "unknown key `{k}` (allowed: dossier, sr_map, public_names, owner_files, methods)"
                    ),
                ))
            }
        }
    }
    Ok(c)
}

/// `acf.toml` ở `root`; không có thì cấu hình mặc định.
pub fn load(root: &Path) -> Result<Config, (usize, String)> {
    match std::fs::read_to_string(root.join("acf.toml")) {
        Ok(t) => parse(&t),
        Err(_) => Ok(Config::default()),
    }
}

/// Tên ở gốc dự án, trừ `.git` và `target`.
pub fn root_names(root: &Path) -> BTreeSet<String> {
    std::fs::read_dir(root)
        .map(|it| {
            it.flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|n| n != ".git" && n != "target")
                .collect()
        })
        .unwrap_or_default()
}

/// SR-17 cho dự án dùng `acf`: tên ở gốc phải đúng bằng danh sách tên công khai.
pub fn sr17(list_path: &str, list: &str, actual: &BTreeSet<String>) -> Vec<Finding> {
    let listed: BTreeSet<String> = list
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(String::from)
        .collect();
    let f = |msg: String| Finding {
        sr: "SR-17",
        file: PathBuf::from(list_path),
        line: 1,
        level: Level::Red,
        msg,
    };
    let mut out: Vec<Finding> = actual
        .difference(&listed)
        .map(|n| {
            f(format!(
                "`{n}` is at the project root but not in {list_path}"
            ))
        })
        .collect();
    out.extend(listed.difference(actual).map(|n| {
        f(format!(
            "`{n}` is in {list_path} but not at the project root"
        ))
    }));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_du_khoa() {
        let c = parse("# x\n\ndossier = \"docs\"\nsr_map = \"m.toml\"\npublic_names = \"names.txt\"\nowner_files = [\"choices.md\", \"a/b.md\"]\n").unwrap();
        assert_eq!(
            c,
            Config {
                present: true,
                dossier: "docs".into(),
                sr_map: Some("m.toml".into()),
                public_names: Some("names.txt".into()),
                owner_files: vec!["choices.md".into(), "a/b.md".into()],
                methods: Vec::new(),
            }
        );
        let e = parse("").unwrap();
        assert!(e.present);
        assert_eq!(e.dossier, ".");
        assert_eq!(
            parse("owner_files = []").unwrap().owner_files,
            Vec::<String>::new()
        );
        assert!(!Config::default().present);
    }

    #[test]
    fn khoa_methods() {
        assert_eq!(
            parse("methods = [\"ddd\"]").unwrap().methods,
            vec!["ddd".to_string()]
        );
        assert_eq!(
            parse("dossier = \".\"\nmethods = [\"ddd\", \"x\"]").unwrap_err(),
            (2, "unknown method pack `x` (available: ddd)".into())
        );
        assert!(parse("methods = \"ddd\"")
            .unwrap_err()
            .1
            .contains("wrong form"));
        assert!(parse("bad = 1")
            .unwrap_err()
            .1
            .ends_with("owner_files, methods)"));
    }

    #[test]
    fn bao_dong_loi() {
        assert_eq!(parse("\nfoo = \"x\"").unwrap_err().0, 2);
        assert!(parse("foo = \"x\"")
            .unwrap_err()
            .1
            .contains("unknown key `foo`"));
        assert_eq!(
            parse("dossier = \"a\"\ndossier = \"b\"").unwrap_err(),
            (2, "`dossier` is set twice".into())
        );
        assert_eq!(parse("sr_map").unwrap_err().0, 1);
        for bad in [
            "dossier = x",
            "dossier = \"a",
            "dossier = \"a\"b\"",
            "sr_map = [\"a\"]",
            "public_names = 1",
            "owner_files = \"a\"",
            "owner_files = [a]",
            "owner_files = [\"a\"",
        ] {
            assert!(parse(bad).unwrap_err().1.contains("wrong form"), "{bad}");
        }
    }

    #[test]
    fn nap_tu_thu_muc() {
        let d = crate::testutil::dir(&[]);
        assert_eq!(load(&d).unwrap(), Config::default());
        std::fs::write(d.join("acf.toml"), "x = \"1\"").unwrap();
        assert!(load(&d).is_err());
        std::fs::create_dir_all(d.join(".git")).unwrap();
        std::fs::create_dir_all(d.join("target")).unwrap();
        std::fs::create_dir_all(d.join("src")).unwrap();
        let names = root_names(&d);
        assert_eq!(
            names,
            ["acf.toml", "src"].iter().map(|s| s.to_string()).collect()
        );
        assert!(root_names(&d.join("khong-co")).is_empty());
    }

    #[test]
    fn ten_o_goc() {
        let actual: BTreeSet<String> = ["a", "b"].iter().map(|s| s.to_string()).collect();
        assert!(sr17("n.txt", "# c\na\n\nb\n", &actual).is_empty());
        let f = sr17("n.txt", "a\nc\n", &actual);
        let m: Vec<_> = f.iter().map(|x| x.msg.as_str()).collect();
        assert_eq!(
            m,
            [
                "`b` is at the project root but not in n.txt",
                "`c` is in n.txt but not at the project root"
            ]
        );
        assert_eq!(
            (f[0].sr, f[0].level, f[0].file.clone()),
            ("SR-17", Level::Red, PathBuf::from("n.txt"))
        );
    }
}
