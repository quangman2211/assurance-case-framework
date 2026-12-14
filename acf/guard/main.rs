//! Check giữ R-2. Là một tệp chạy riêng, không dùng mã nào ngoài thư mục
//! này, để chỉ cần khoá thư mục này (cùng `acf/Cargo.toml`) là agent không sửa được nó
//! mà không qua chủ dự án duyệt.
//!
//! - `guard check [gốc]`: fitness function của AC-1 và SR-17. Đỏ thì mã thoát 1.
//! - `guard write <gốc> <đường dẫn>`: lõi của SR-3, cảnh báo khi agent sắp ghi vào tệp khoá.
//!   Chỉ cảnh báo, luôn thoát 0.
//! - `guard sr-map <nhánh gốc> [gốc]`: `acf/sr-map.toml` chỉ được thêm, không được bỏ,
//!   trừ khi có lựa chọn của chủ dự án.
//!
//! Có `acf.toml` thì danh sách tệp phải khoá, bảng SR → check và hồ sơ đọc từ đó.

mod acftoml;
mod codeowners;
mod srmap;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

/// Các tệp chứa mục được bảo vệ (Specification, định nghĩa "Mục được bảo vệ"; BP-1), khi
/// repo không có `acf.toml`. Danh sách nằm ở đây, trong thư mục khoá, nên agent không thu
/// hẹp được nó một mình. Đường dẫn kết thúc bằng `/` là cả thư mục.
const MUST_BE_LOCKED: &[&str] = &[
    "choices.md",
    "problem-space/requirements.md",
    "architecture-characteristics.md",
    ".github/",
    "acf/mutants.toml",
    "acf/guard/",
    "acf/Cargo.toml",
    ".claude/settings.json",
];

/// Gốc tin cậy của guard: luôn phải khoá, kể cả khi có `acf.toml`, vì đổi một trong
/// ba chỗ này là đổi chính danh sách hay chính check. Các tệp còn lại lấy từ `locked_files`.
const TRUST_ROOTS: &[&str] = &[acftoml::FILE, ".github/", "acf/guard/"];

/// Tệp phải khoá: không có `acf.toml` thì như cũ; có thì gốc tin cậy cộng `locked_files`.
/// Tệp của chủ dự án (`owner_files`) không phải khoá: lời chốt của chủ dự án ghi qua sổ lời
/// là đủ, máy chỉ đòi dòng `Choice:`.
fn must_be_locked(cfg: Option<&acftoml::AcfToml>) -> Vec<String> {
    match cfg {
        None => MUST_BE_LOCKED.iter().map(|s| s.to_string()).collect(),
        Some(c) => {
            let mut v: Vec<String> = TRUST_ROOTS.iter().map(|s| s.to_string()).collect();
            for f in &c.locked_files {
                if !v.contains(f) {
                    v.push(f.clone());
                }
            }
            v
        }
    }
}

/// Cấu hình bảo vệ nhánh mà R-2 cần. Thiếu một dòng là có đường vượt cổng.
const PROTECTION: &[(&str, &str)] = &[
    ("enforce_admins", "true"),
    ("require_code_owner_reviews", "true"),
    ("dismiss_stale_reviews", "true"),
    ("allow_force_pushes", "false"),
    ("allow_deletions", "false"),
];

/// Các job của `.github/workflows/checks.yml` phải là check bắt buộc. Thiếu một
/// job ở đây thì job đó đỏ mà PR vẫn merge được.
const REQUIRED_CHECKS: &[&str] = &["unit-tests", "guard", "proof1", "mutants"];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("check") => {
            let root = args.get(1).map(String::as_str).unwrap_or(".");
            check(Path::new(root))
        }
        Some("write") if args.len() == 3 => write_warning(Path::new(&args[1]), &args[2]),
        Some("hook") => hook(),
        Some("sr-map") if args.len() >= 2 => {
            let root = args.get(2).map(String::as_str).unwrap_or(".");
            match srmap::sr_map(Path::new(root), &args[1]) {
                Err(e) => {
                    eprintln!("sr-map: {e}");
                    ExitCode::from(2)
                }
                Ok(red) => {
                    for r in &red {
                        println!("RED   {r}");
                    }
                    println!(
                        "\nsr-map: {} — {} red",
                        if red.is_empty() { "green" } else { "red" },
                        red.len()
                    );
                    if red.is_empty() {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    }
                }
            }
        }
        _ => {
            eprintln!("Usage: guard check [root] | guard write <root> <path> | guard hook | guard sr-map <base branch> [root]");
            ExitCode::from(2)
        }
    }
}

fn check(root: &Path) -> ExitCode {
    let mut red = Vec::new();
    let locked = match acftoml::load(root) {
        Ok(cfg) => must_be_locked(cfg.as_ref()),
        Err(e) => {
            red.push(format!("SR-51: {e}"));
            must_be_locked(None)
        }
    };
    match fs::read_to_string(root.join(".github/CODEOWNERS")) {
        Ok(text) => red.extend(check_codeowners(&text, &locked)),
        Err(e) => red.push(format!("AC-1: cannot read .github/CODEOWNERS: {e}")),
    }
    match fs::read_to_string(root.join(".github/branch-protection.json")) {
        Ok(text) => red.extend(check_protection(&text)),
        Err(e) => red.push(format!(
            "SR-2: cannot read .github/branch-protection.json: {e}"
        )),
    }
    match (
        fs::read_to_string(root.join(".github/public-names.txt")),
        tracked_root_names(root),
    ) {
        (Ok(list), Ok(actual)) => red.extend(check_root_names(&list, &actual)),
        (Err(e), _) => red.push(format!("SR-17: cannot read .github/public-names.txt: {e}")),
        (_, Err(e)) => red.push(format!("SR-17: cannot get the file list from git: {e}")),
    }
    for r in &red {
        println!("RED   {r}");
    }
    println!(
        "\nR-2 guard: {} — {} red",
        if red.is_empty() { "green" } else { "red" },
        red.len()
    );
    if red.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Mọi tệp chứa mục được bảo vệ đều do chủ dự án giữ, theo luật khớp cuối cùng.
/// Chủ dự án là người giữ `/.github/` (dòng tự bảo vệ).
fn check_codeowners(text: &str, locked: &[String]) -> Vec<String> {
    let rules = codeowners::parse(text);
    let mut red = Vec::new();
    for r in rules.iter().filter(|r| !codeowners::supported(&r.pattern)) {
        red.push(format!(
            "AC-1: CODEOWNERS line {}: the check cannot reliably interpret pattern `{}`",
            r.line, r.pattern
        ));
    }
    let owner = match codeowners::owners_of(&rules, ".github/CODEOWNERS") {
        Some(r) if !r.owners.is_empty() => r.owners.clone(),
        _ => {
            red.push("AC-1: `.github/` has no owner, so CODEOWNERS could be edited freely".into());
            return red;
        }
    };
    for path in locked {
        // Với thư mục, xét một tệp bên trong: luật khớp tệp đó mới là luật GitHub dùng.
        let probe = if path.ends_with('/') {
            format!("{path}x")
        } else {
            path.to_string()
        };
        match codeowners::owners_of(&rules, &probe) {
            Some(r) if owner.iter().all(|o| r.owners.contains(o)) => {}
            Some(r) => red.push(format!(
                "AC-1: `{path}` per the rule on line {} is held by {:?}, not {:?}",
                r.line, r.owners, owner
            )),
            None => red.push(format!("AC-1: `{path}` is not locked by CODEOWNERS")),
        }
    }
    red
}

/// Giá trị của một khoá trong JSON phẳng. Không cần thư viện JSON: tệp cấu hình chỉ có
/// vài khoá true/false, và khoá vắng mặt cũng bị coi là sai.
fn json_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let at = text.find(&format!("\"{key}\""))?;
    let rest = text[at + key.len() + 2..]
        .trim_start()
        .strip_prefix(':')?
        .trim_start();
    let end = rest.find([',', '}', '\n']).unwrap_or(rest.len());
    Some(rest[..end].trim())
}

/// Cấu hình bảo vệ nhánh trong repo đủ các khoá R-2 cần. Đây là cấu hình mong muốn;
/// cấu hình thật trên GitHub chỉ đọc được bằng danh tính quản trị.
fn check_protection(text: &str) -> Vec<String> {
    let mut red: Vec<String> = PROTECTION
        .iter()
        .filter_map(|(k, want)| match json_value(text, k) {
            Some(v) if v == *want => None,
            Some(v) => Some(format!(
                "SR-2: branch-protection.json `{k}` is {v}, needs {want}"
            )),
            None => Some(format!("SR-2: branch-protection.json lacks `{k}`")),
        })
        .collect();
    let contexts = text
        .find("\"contexts\"")
        .and_then(|at| {
            let rest = &text[at..];
            let open = rest.find('[')?;
            let close = rest[open..].find(']')? + open;
            Some(rest[open..close].to_string())
        })
        .unwrap_or_default();
    for c in REQUIRED_CHECKS {
        if !contexts.contains(&format!("\"{c}\"")) {
            red.push(format!(
                "SR-1: check `{c}` is not required in branch-protection.json"
            ));
        }
    }
    red
}

fn tracked_root_names(root: &Path) -> Result<BTreeSet<String>, String> {
    let out = Command::new("git")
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
        .map(|p| p.split('/').next().unwrap_or(p).to_string())
        .collect())
}

/// Tên ở gốc repo (theo git) phải đúng bằng danh sách tên công khai.
fn check_root_names(list: &str, actual: &BTreeSet<String>) -> Vec<String> {
    let listed: BTreeSet<String> = list
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(String::from)
        .collect();
    let mut red: Vec<String> = actual
        .difference(&listed)
        .map(|n| format!("SR-17: `{n}` is at the repo root but not in .github/public-names.txt"))
        .collect();
    red.extend(listed.difference(actual).map(|n| {
        format!("SR-17: `{n}` is in .github/public-names.txt but no longer at the repo root")
    }));
    red
}

/// Lời cảnh báo nếu đường dẫn agent sắp ghi thuộc tệp khoá; `None` nếu không.
fn warning(root: &Path, path: &str) -> Option<String> {
    let rules = codeowners::parse(&fs::read_to_string(root.join(".github/CODEOWNERS")).ok()?);
    let rel = relative(root, path);
    let r = codeowners::owners_of(&rules, &rel)?;
    if r.owners.is_empty() {
        return None;
    }
    Some(format!(
        "Warning (SR-3): `{rel}` is a locked file, held by {}. A change can only merge once the owner approves the PR (SR-2). If this changes a choice, a C row is needed (SR-4).",
        r.owners.join(", ")
    ))
}

/// SR-3 từ dòng lệnh: cảnh báo ra stderr, luôn thoát 0.
fn write_warning(root: &Path, path: &str) -> ExitCode {
    if let Some(w) = warning(root, path) {
        eprintln!("{w}");
    }
    ExitCode::SUCCESS
}

/// Adapter hook PreToolUse của Claude Code: đọc JSON từ stdin, lấy
/// `tool_input.file_path`, trả cảnh báo qua `hookSpecificOutput.additionalContext` để agent
/// thấy mà không bị chặn. Gốc repo lấy từ `CLAUDE_PROJECT_DIR`. Luôn thoát 0.
fn hook() -> ExitCode {
    let mut input = String::new();
    let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut input);
    let root = std::env::var("CLAUDE_PROJECT_DIR").unwrap_or_else(|_| ".".into());
    let path = json_string_field(&input, "file_path")
        .or_else(|| json_string_field(&input, "notebook_path"));
    if let Some(w) = path.and_then(|p| warning(Path::new(&root), &p)) {
        println!(
            "{{\"hookSpecificOutput\": {{\"hookEventName\": \"PreToolUse\", \"additionalContext\": \"{}\"}}}}",
            json_escape(&w)
        );
    }
    ExitCode::SUCCESS
}

/// Giá trị chuỗi đầu tiên của một khoá trong JSON (đủ cho dữ liệu hook; guard không dùng mã
/// ngoài thư mục này, D-5).
fn json_string_field(text: &str, key: &str) -> Option<String> {
    let at = text.find(&format!("\"{key}\""))?;
    let rest = text[at + key.len() + 2..]
        .trim_start()
        .strip_prefix(':')?
        .trim_start()
        .strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'u' => {
                    let h: String = chars.by_ref().take(4).collect();
                    out.push(
                        char::from_u32(u32::from_str_radix(&h, 16).ok()?).unwrap_or('\u{FFFD}'),
                    );
                }
                o => out.push(o),
            },
            o => out.push(o),
        }
    }
    None
}

fn json_escape(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            '"' => vec!['\\', '"'],
            '\\' => vec!['\\', '\\'],
            '\n' => vec!['\\', 'n'],
            o => vec![o],
        })
        .collect()
}

/// Đường dẫn tương đối với gốc repo, dấu `/`, để so với CODEOWNERS.
fn relative(root: &Path, path: &str) -> String {
    let p = path.replace('\\', "/");
    let r = root.to_string_lossy().replace('\\', "/");
    let r = r.trim_end_matches('/');
    let stripped = if !r.is_empty()
        && r != "."
        && p.to_lowercase()
            .starts_with(&format!("{}/", r.to_lowercase()))
    {
        p[r.len() + 1..].to_string()
    } else {
        p
    };
    stripped.trim_start_matches("./").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "/choices.md @chu\n/problem-space/requirements.md @chu\n/architecture-characteristics.md @chu\n\
                        /acf/sr-map.toml @chu\n/acf/mutants.toml @chu\n/acf/guard/ @chu\n/acf/Cargo.toml @chu\n/.claude/settings.json @chu\n/.github/ @chu\n";

    fn old() -> Vec<String> {
        must_be_locked(None)
    }

    #[test]
    fn danh_sach_tu_acf_toml() {
        let c = acftoml::parse(
            "owner_files = [\"x.md\"]\nlocked_files = [\"docs/choices.md\", \".github/\"]\n",
        )
        .unwrap();
        let v = must_be_locked(Some(&c));
        assert_eq!(v, ["acf.toml", ".github/", "acf/guard/", "docs/choices.md"]);
        let t = "/docs/choices.md @chu\n/acf/guard/ @chu\n/.github/ @chu\n";
        let red = check_codeowners(t, &v);
        assert_eq!(red.len(), 1, "{red:?}");
        assert!(red[0].contains("`acf.toml`"));
        assert!(check_codeowners(&format!("{t}/acf.toml @chu\n"), &v).is_empty());
        // Tệp cũ ngoài locked_files, và tệp chỉ có trong owner_files, không phải khoá.
        assert!(!v.contains(&"choices.md".to_string()));
        assert!(!v.contains(&"x.md".to_string()));
    }

    #[test]
    fn acf_toml_hong_thi_do() {
        let d = std::env::temp_dir().join(format!("guard-sr51-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("acf.toml"), "locked_files = [x]\n").unwrap();
        assert!(acftoml::load(&d).is_err());
        assert_eq!(check(&d), ExitCode::FAILURE);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn codeowners_du_thi_xanh() {
        assert!(check_codeowners(GOOD, &old()).is_empty());
    }

    #[test]
    fn codeowners_thieu_mot_tep_thi_do() {
        let t = GOOD.replace("/acf/Cargo.toml @chu\n", "");
        let red = check_codeowners(&t, &old());
        assert_eq!(red.len(), 1);
        assert!(red[0].contains("acf/Cargo.toml"));
    }

    #[test]
    fn codeowners_dong_cuoi_go_chu_du_an_thi_do() {
        let t = format!("{GOOD}/choices.md @agent\n");
        assert!(check_codeowners(&t, &old())
            .iter()
            .any(|r| r.contains("choices.md")));
    }

    #[test]
    fn codeowners_khong_giu_github_thi_do() {
        let t = GOOD.replace("/.github/ @chu\n", "");
        assert!(check_codeowners(&t, &old())[0].contains("`.github/` has no owner"));
        // Dòng `/.github/` không ghi người giữ cũng là không có người giữ.
        let t = GOOD.replace("/.github/ @chu\n", "/.github/\n");
        let red = check_codeowners(&t, &old());
        assert_eq!(red.len(), 1, "{red:?}");
        assert!(red[0].contains("`.github/` has no owner"));
    }

    #[test]
    fn codeowners_mau_la_thi_do() {
        let t = format!("{GOOD}/docs/**/x @chu\n");
        assert!(check_codeowners(&t, &old())
            .iter()
            .any(|r| r.contains("cannot reliably interpret")));
    }

    #[test]
    fn bao_ve_nhanh() {
        let good = r#"{"required_status_checks": {"strict": true, "contexts": ["unit-tests", "guard", "proof1", "mutants"]}, "enforce_admins": true, "required_pull_request_reviews": {"require_code_owner_reviews": true, "dismiss_stale_reviews": true}, "allow_force_pushes": false, "allow_deletions": false}"#;
        assert!(check_protection(good).is_empty());
        let bad = good.replace("\"enforce_admins\": true", "\"enforce_admins\": false");
        assert_eq!(check_protection(&bad).len(), 1);
        let missing = good.replace("\"allow_deletions\": false", "\"x\": 1");
        assert!(check_protection(&missing)[0].contains("lacks `allow_deletions`"));
        // Danh sách check nằm sau các khoá khác: đọc đúng từ `[` tới `]` của nó.
        let late = format!(r#"{{"x": 1, {}"#, &good[1..]);
        assert!(
            check_protection(&late).is_empty(),
            "{:?}",
            check_protection(&late)
        );
        let no_guard = good.replace(", \"guard\"", "");
        assert_eq!(
            check_protection(&no_guard),
            vec!["SR-1: check `guard` is not required in branch-protection.json"]
        );
    }

    #[test]
    fn ten_o_goc() {
        let actual: BTreeSet<String> = ["README.md", "checks"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert!(check_root_names("# x\nREADME.md\nchecks\n", &actual).is_empty());
        let red = check_root_names("README.md\ncu\n", &actual);
        assert_eq!(red.len(), 2);
    }

    #[test]
    fn doc_du_lieu_hook() {
        let j = r#"{"tool_name": "Write", "tool_input": {"file_path": "C:\\repo\\choices.md", "content": "a\"b"}}"#;
        assert_eq!(
            json_string_field(j, "file_path").as_deref(),
            Some("C:\\repo\\choices.md")
        );
        assert_eq!(json_escape("a\"b\\c"), "a\\\"b\\\\c");
    }

    #[test]
    fn canh_bao_tep_khoa() {
        let d = std::env::temp_dir().join(format!("guard-test-{}", std::process::id()));
        std::fs::create_dir_all(d.join(".github")).unwrap();
        std::fs::write(d.join(".github/CODEOWNERS"), "/choices.md @chu\n/free.md\n").unwrap();
        let w = warning(&d, "choices.md").unwrap();
        assert!(w.starts_with("Warning (SR-3): `choices.md` is a locked file, held by @chu."));
        assert_eq!(warning(&d, "free.md"), None, "luật không người giữ");
        assert_eq!(warning(&d, "README.md"), None);
        assert_eq!(warning(&d.join("khong-co"), "choices.md"), None);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn duong_dan_ngoai_goc() {
        assert_eq!(relative(Path::new(""), "/a/b"), "/a/b");
        assert_eq!(relative(Path::new("C:/r"), "D:/x/y"), "D:/x/y");
        assert_eq!(relative(Path::new("."), "C:/r/x"), "C:/r/x");
        assert_eq!(relative(Path::new("C:/R/"), "c:/r/a.md"), "a.md");
    }

    #[test]
    fn duong_dan_tuong_doi() {
        assert_eq!(
            relative(Path::new("C:/repo"), "C:\\repo\\choices.md"),
            "choices.md"
        );
        assert_eq!(relative(Path::new("."), "./a/b.md"), "a/b.md");
    }
}
