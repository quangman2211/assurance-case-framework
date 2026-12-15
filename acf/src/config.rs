//! `acf.toml`: cấu hình của một dự án dùng `acf`.
//! Chỉ đọc dạng `khoá = "chuỗi"` và `khoá = ["a", "b"]` trên một dòng; không cần thư viện ngoài.

use crate::assurance_case::proof1::{Finding, Level};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Cấu hình đã đọc. `present` là có tệp `acf.toml` hay không.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub present: bool,
    pub dossier: String,
    pub sr_map: Option<String>,
    pub public_names: Option<String>,
    pub owner_files: Vec<String>,
    /// Tệp CODEOWNERS phải khoá, ngoài `acf.toml` và `.github/`.
    pub locked_files: Vec<String>,
    pub methods: Vec<String>,
    pub references: String,
    pub reference_command: Option<Vec<String>>,
    pub references_unlocked_until: Option<String>,
    /// Gốc đếm cấp, loại tên cho từng cấp, danh sách tên của ba loại có danh sách.
    pub partitioning_roots: Vec<String>,
    pub partitioning_levels: BTreeMap<usize, Vec<String>>,
    pub partitioning_lists: BTreeMap<String, Vec<String>>,
    /// SR-7 bật hay tắt; thiếu khoá là tắt.
    pub require_trace: bool,
    /// SR-71 (C-154): xoá hay đổi chữ một dòng SR cần lời chốt của chủ dự án.
    pub sr_change_needs_choice: bool,
    /// Tệp giải thích mutant tương đương.
    pub mutants_explained: Option<String>,
    /// Danh sách tệp phiên cold read được đọc.
    pub cold_read_allow: Option<String>,
    /// Thư mục hồ sơ cũ: chỉ được bớt dòng hay đổi dòng thành lời trỏ (SR-62, C-149).
    pub legacy_records: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            present: false,
            dossier: ".".into(),
            sr_map: None,
            public_names: None,
            owner_files: Vec::new(),
            locked_files: Vec::new(),
            methods: Vec::new(),
            references: "references".into(),
            reference_command: None,
            references_unlocked_until: None,
            partitioning_roots: Vec::new(),
            partitioning_levels: BTreeMap::new(),
            partitioning_lists: BTreeMap::new(),
            require_trace: false,
            sr_change_needs_choice: false,
            mutants_explained: None,
            cold_read_allow: None,
            legacy_records: Vec::new(),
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

/// Đường dẫn tương đối, không có `..`.
fn relative(v: &str) -> bool {
    let p = Path::new(v);
    !v.is_empty()
        && !p.is_absolute()
        && !v.starts_with('/')
        && !v.starts_with('\\')
        && p.components().all(|c| {
            matches!(
                c,
                std::path::Component::Normal(_) | std::path::Component::CurDir
            )
        })
}

/// Năm loại tên thư mục.
pub const PARTITION_KINDS: &[&str] = &["domain", "technical", "feature", "element", "container"];

/// Số cấp của khoá `partitioning_level_<n>`: n ≥ 1, không số 0 đứng đầu.
fn level_number(k: &str) -> Option<usize> {
    let n = k.strip_prefix("partitioning_level_")?;
    if n.starts_with('0') || !n.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    n.parse().ok()
}

/// Ngày dạng `YYYY-MM-DD`.
pub fn date(v: &str) -> bool {
    let b = v.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let num = |r: std::ops::Range<usize>| {
        v.get(r)
            .filter(|s| s.bytes().all(|c| c.is_ascii_digit()))
            .and_then(|s| s.parse::<u32>().ok())
    };
    matches!((num(0..4), num(5..7), num(8..10)), (Some(_), Some(m), Some(d)) if (1..=12).contains(&m) && (1..=31).contains(&d))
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
            "mutants_explained" => c.mutants_explained = Some(string(v).ok_or_else(bad)?),
            "cold_read_allow" => c.cold_read_allow = Some(string(v).ok_or_else(bad)?),
            "owner_files" => c.owner_files = array(v).ok_or_else(bad)?,
            "locked_files" => c.locked_files = array(v).ok_or_else(bad)?,
            "legacy_records" => {
                c.legacy_records = array(v).ok_or_else(bad)?;
                if c.legacy_records.iter().any(|p| !relative(p)) {
                    return Err(bad());
                }
            }
            "methods" => {
                c.methods = array(v).ok_or_else(bad)?;
                if let Some(m) = c.methods.iter().find(|m| crate::assurance_case::method::find(m).is_none()) {
                    return Err((
                        n,
                        format!("unknown method pack `{m}` (available: {})", crate::assurance_case::method::available()),
                    ));
                }
            }
            "references" => {
                c.references = string(v).filter(|s| relative(s)).ok_or_else(|| {
                    (n, format!("`{k}`: must be a relative path without `..`"))
                })?
            }
            "reference_command" => {
                c.reference_command =
                    Some(array(v).filter(|a| !a.is_empty()).ok_or_else(bad)?)
            }
            "references_unlocked_until" => {
                c.references_unlocked_until =
                    Some(string(v).filter(|s| date(s)).ok_or_else(|| {
                        (n, format!("`{k}`: must be a date YYYY-MM-DD"))
                    })?)
            }
            "require_trace" => {
                c.require_trace = match v {
                    "true" => true,
                    "false" => false,
                    _ => return Err((n, format!("`{k}`: must be true or false"))),
                }
            }
            "sr_change_needs_choice" => {
                c.sr_change_needs_choice = match v {
                    "true" => true,
                    "false" => false,
                    _ => return Err((n, format!("`{k}`: must be true or false"))),
                }
            }
            "partitioning_roots" => {
                c.partitioning_roots = array(v)
                    .filter(|a| a.iter().all(|p| relative(p)))
                    .ok_or_else(bad)?
            }
            "partitioning_technical" | "partitioning_element" | "partitioning_container" => {
                let kind = k.trim_start_matches("partitioning_").to_string();
                c.partitioning_lists.insert(kind, array(v).ok_or_else(bad)?);
            }
            _ if level_number(k).is_some() => {
                let kinds = array(v)
                    .filter(|a| !a.is_empty() && a.iter().all(|x| PARTITION_KINDS.contains(&x.as_str())))
                    .ok_or_else(|| {
                        (n, format!("`{k}`: must be an array of kinds among {}", PARTITION_KINDS.join(", ")))
                    })?;
                c.partitioning_levels.insert(level_number(k).unwrap_or(0), kinds);
            }
            _ => {
                return Err((
                    n,
                    format!(
                        "unknown key `{k}` (allowed: dossier, sr_map, public_names, owner_files, locked_files, methods, references, reference_command, references_unlocked_until, partitioning_roots, partitioning_level_<n>, partitioning_technical, partitioning_element, partitioning_container, require_trace, sr_change_needs_choice, mutants_explained, cold_read_allow, legacy_records)"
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

/// Tên ở gốc dự án: tên gốc của các tệp dự án theo git (bỏ tệp `.gitignore` loại), ngoài
/// repo git thì mọi tên trừ `.git` và `target`.
pub fn root_names(root: &Path) -> BTreeSet<String> {
    if let Some(names) = crate::trace::project_root_names(root) {
        return names;
    }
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
        fix: None,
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
                locked_files: Vec::new(),
                methods: Vec::new(),
                references: "references".into(),
                reference_command: None,
                references_unlocked_until: None,
                partitioning_roots: Vec::new(),
                partitioning_levels: BTreeMap::new(),
                partitioning_lists: BTreeMap::new(),
                require_trace: false,
                sr_change_needs_choice: false,
                mutants_explained: None,
                cold_read_allow: None,
                legacy_records: Vec::new(),
            }
        );
        let e = parse("").unwrap();
        assert!(e.present);
        assert_eq!(e.dossier, ".");
        assert_eq!(
            parse("owner_files = []").unwrap().owner_files,
            Vec::<String>::new()
        );
        assert_eq!(
            parse("locked_files = [\"a\"]").unwrap().locked_files,
            vec!["a"]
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
        assert!(parse("require_trace = true").unwrap().require_trace);
        assert!(!parse("require_trace = false").unwrap().require_trace);
        assert!(!parse("").unwrap().require_trace);
        assert!(
            parse("sr_change_needs_choice = true")
                .unwrap()
                .sr_change_needs_choice
        );
        assert!(!parse("").unwrap().sr_change_needs_choice);
        assert!(
            !parse("sr_change_needs_choice = false")
                .unwrap()
                .sr_change_needs_choice
        );
        assert!(parse("sr_change_needs_choice = 1").is_err());
        assert_eq!(
            parse("require_trace = \"true\"").unwrap_err(),
            (1, "`require_trace`: must be true or false".into())
        );
        assert!(parse("methods = \"ddd\"")
            .unwrap_err()
            .1
            .contains("wrong form"));
        assert!(parse("bad = 1")
            .unwrap_err()
            .1
            .ends_with("mutants_explained, cold_read_allow, legacy_records)"));
        assert_eq!(
            parse("legacy_records = [\"docs\"]").unwrap().legacy_records,
            vec!["docs"]
        );
        assert!(parse("legacy_records = [\"/abs\"]").is_err());
        assert!(parse("legacy_records = \"docs\"").is_err());
        let c = parse("mutants_explained = \"m.toml\"\ncold_read_allow = \"a.txt\"").unwrap();
        assert_eq!(c.mutants_explained.as_deref(), Some("m.toml"));
        assert_eq!(c.cold_read_allow.as_deref(), Some("a.txt"));
    }

    #[test]
    fn khoa_kho() {
        let c = parse("references = \"docs/refs\"\nreference_command = [\"python\", \"b.py\"]\nreferences_unlocked_until = \"2026-12-20\"").unwrap();
        assert_eq!(c.references, "docs/refs");
        assert_eq!(
            c.reference_command,
            Some(vec!["python".to_string(), "b.py".into()])
        );
        assert_eq!(c.references_unlocked_until.as_deref(), Some("2026-12-20"));
        assert_eq!(parse("references = \"./r\"").unwrap().references, "./r");
        for bad in ["../r", "/abs", "a/../b", "", "\\\\x"] {
            let e = parse(&format!("references = \"{bad}\"")).unwrap_err();
            assert!(e.1.contains("relative path"), "{bad}: {e:?}");
        }
        assert!(parse("reference_command = []")
            .unwrap_err()
            .1
            .contains("wrong form"));
        assert!(parse("reference_command = \"x\"")
            .unwrap_err()
            .1
            .contains("wrong form"));
        for bad in [
            "2026-13-01",
            "2026-12-32",
            "2026-1-01",
            "26-12-01x",
            "2026/12/01",
            "2026-00-10",
            "2026-12-00",
            "abcd-12-01",
        ] {
            assert!(
                parse(&format!("references_unlocked_until = \"{bad}\"")).is_err(),
                "{bad}"
            );
        }
        assert!(date("2026-01-31") && date("0000-12-01"));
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
