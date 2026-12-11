//! Check giữ R-2 (C-31, C-41, D-5). Là một tệp chạy riêng, không dùng mã nào ngoài thư mục
//! này, để chỉ cần khoá thư mục này (cùng `checks/Cargo.toml`) là agent không sửa được nó
//! mà không qua chủ dự án duyệt.
//!
//! - `guard check [gốc]`: fitness function của AC-1 và SR-17. Đỏ thì mã thoát 1.
//! - `guard write <gốc> <đường dẫn>`: lõi của SR-3, cảnh báo khi agent sắp ghi vào tệp khoá.
//!   Chỉ cảnh báo, luôn thoát 0 (C-29).

mod codeowners;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

/// Các tệp chứa mục được bảo vệ (Specification, định nghĩa "Mục được bảo vệ"; BP-1).
/// Danh sách nằm ở đây, trong thư mục khoá, nên agent không thu hẹp được nó một mình.
/// Đường dẫn kết thúc bằng `/` là cả thư mục.
const MUST_BE_LOCKED: &[&str] = &[
    "choices.md",
    "problem-space/requirements.md",
    "architecture-characteristics.md",
    ".github/",
    "checks/sr-map.toml",
    "checks/mutants.toml",
    "checks/src/bin/guard/",
    "checks/Cargo.toml",
];

/// Cấu hình bảo vệ nhánh mà R-2 cần (K-8, SR-2). Thiếu một dòng là có đường vượt cổng.
const PROTECTION: &[(&str, &str)] = &[
    ("enforce_admins", "true"),
    ("require_code_owner_reviews", "true"),
    ("dismiss_stale_reviews", "true"),
    ("require_last_push_approval", "true"),
    ("allow_force_pushes", "false"),
    ("allow_deletions", "false"),
];

/// Các job của `.github/workflows/checks.yml` phải là check bắt buộc (SR-1). Thiếu một
/// job ở đây thì job đó đỏ mà PR vẫn merge được.
const REQUIRED_CHECKS: &[&str] = &["unit-tests", "guard", "proof1"];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("check") => {
            let root = args.get(1).map(String::as_str).unwrap_or(".");
            check(Path::new(root))
        }
        Some("write") if args.len() == 3 => write_warning(Path::new(&args[1]), &args[2]),
        _ => {
            eprintln!("Cách dùng: guard check [gốc repo] | guard write <gốc repo> <đường dẫn>");
            ExitCode::from(2)
        }
    }
}

fn check(root: &Path) -> ExitCode {
    let mut red = Vec::new();
    match fs::read_to_string(root.join(".github/CODEOWNERS")) {
        Ok(text) => red.extend(check_codeowners(&text)),
        Err(e) => red.push(format!("AC-1: không đọc được .github/CODEOWNERS: {e}")),
    }
    match fs::read_to_string(root.join(".github/branch-protection.json")) {
        Ok(text) => red.extend(check_protection(&text)),
        Err(e) => red.push(format!("SR-2: không đọc được .github/branch-protection.json: {e}")),
    }
    match (fs::read_to_string(root.join(".github/public-names.txt")), tracked_root_names(root)) {
        (Ok(list), Ok(actual)) => red.extend(check_root_names(&list, &actual)),
        (Err(e), _) => red.push(format!("SR-17: không đọc được .github/public-names.txt: {e}")),
        (_, Err(e)) => red.push(format!("SR-17: không lấy được danh sách tệp từ git: {e}")),
    }
    for r in &red {
        println!("ĐỎ    {r}");
    }
    println!("\nGiữ R-2: {} — {} đỏ", if red.is_empty() { "xanh" } else { "đỏ" }, red.len());
    if red.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// AC-1: mọi tệp chứa mục được bảo vệ đều do chủ dự án giữ, theo luật khớp cuối cùng.
/// Chủ dự án là người giữ `/.github/` (dòng tự bảo vệ).
fn check_codeowners(text: &str) -> Vec<String> {
    let rules = codeowners::parse(text);
    let mut red = Vec::new();
    for r in rules.iter().filter(|r| !codeowners::supported(&r.pattern)) {
        red.push(format!("AC-1: CODEOWNERS dòng {}: mẫu `{}` check không hiểu chắc", r.line, r.pattern));
    }
    let owner = match codeowners::owners_of(&rules, ".github/CODEOWNERS") {
        Some(r) if !r.owners.is_empty() => r.owners.clone(),
        _ => {
            red.push("AC-1: `.github/` không có người giữ, nên CODEOWNERS tự sửa được".into());
            return red;
        }
    };
    for path in MUST_BE_LOCKED {
        // Với thư mục, xét một tệp bên trong: luật khớp tệp đó mới là luật GitHub dùng.
        let probe = if path.ends_with('/') { format!("{path}x") } else { path.to_string() };
        match codeowners::owners_of(&rules, &probe) {
            Some(r) if owner.iter().all(|o| r.owners.contains(o)) => {}
            Some(r) => red.push(format!(
                "AC-1: `{path}` theo luật dòng {} do {:?} giữ, không phải {:?}",
                r.line, r.owners, owner
            )),
            None => red.push(format!("AC-1: `{path}` không được CODEOWNERS khoá")),
        }
    }
    red
}

/// Giá trị của một khoá trong JSON phẳng. Không cần thư viện JSON: tệp cấu hình chỉ có
/// vài khoá true/false, và khoá vắng mặt cũng bị coi là sai.
fn json_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let at = text.find(&format!("\"{key}\""))?;
    let rest = text[at + key.len() + 2..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest.find([',', '}', '\n']).unwrap_or(rest.len());
    Some(rest[..end].trim())
}

/// SR-2: cấu hình bảo vệ nhánh trong repo đủ các khoá R-2 cần. Đây là cấu hình mong muốn;
/// cấu hình thật trên GitHub chỉ đọc được bằng danh tính quản trị (KL-18).
fn check_protection(text: &str) -> Vec<String> {
    let mut red: Vec<String> = PROTECTION
        .iter()
        .filter_map(|(k, want)| match json_value(text, k) {
            Some(v) if v == *want => None,
            Some(v) => Some(format!("SR-2: branch-protection.json `{k}` là {v}, cần {want}")),
            None => Some(format!("SR-2: branch-protection.json thiếu `{k}`")),
        })
        .collect();
    let contexts = text
        .find("\"contexts\"")
        .and_then(|at| {
            let rest = &text[at..];
            let open = rest.find('[')?;
            let close = rest[open..].find(']')? + open;
            Some(rest[open + 1..close].to_string())
        })
        .unwrap_or_default();
    for c in REQUIRED_CHECKS {
        if !contexts.contains(&format!("\"{c}\"")) {
            red.push(format!("SR-1: check `{c}` chưa bắt buộc trong branch-protection.json"));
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

/// SR-17: tên ở gốc repo (theo git) phải đúng bằng danh sách tên công khai (C-35).
fn check_root_names(list: &str, actual: &BTreeSet<String>) -> Vec<String> {
    let listed: BTreeSet<String> = list
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(String::from)
        .collect();
    let mut red: Vec<String> = actual
        .difference(&listed)
        .map(|n| format!("SR-17: `{n}` ở gốc repo nhưng không có trong .github/public-names.txt"))
        .collect();
    red.extend(
        listed
            .difference(actual)
            .map(|n| format!("SR-17: `{n}` có trong .github/public-names.txt nhưng không còn ở gốc repo")),
    );
    red
}

/// SR-3: đường dẫn agent sắp ghi có thuộc tệp khoá không. Cảnh báo ra stderr, thoát 0.
fn write_warning(root: &Path, path: &str) -> ExitCode {
    let rules = match fs::read_to_string(root.join(".github/CODEOWNERS")) {
        Ok(t) => codeowners::parse(&t),
        Err(_) => return ExitCode::SUCCESS,
    };
    let rel = relative(root, path);
    if let Some(r) = codeowners::owners_of(&rules, &rel) {
        if !r.owners.is_empty() {
            eprintln!(
                "Cảnh báo (SR-3): `{rel}` là tệp khoá, do {} giữ. Thay đổi chỉ merge được khi chủ dự án duyệt PR (SR-2). Nếu đây là đổi một lựa chọn, cần một dòng C (SR-4).",
                r.owners.join(", ")
            );
        }
    }
    ExitCode::SUCCESS
}

/// Đường dẫn tương đối với gốc repo, dấu `/`, để so với CODEOWNERS.
fn relative(root: &Path, path: &str) -> String {
    let p = path.replace('\\', "/");
    let r = root.to_string_lossy().replace('\\', "/");
    let r = r.trim_end_matches('/');
    let stripped = if !r.is_empty() && r != "." && p.to_lowercase().starts_with(&format!("{}/", r.to_lowercase())) {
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
                        /checks/sr-map.toml @chu\n/checks/mutants.toml @chu\n/checks/src/bin/guard/ @chu\n/checks/Cargo.toml @chu\n/.github/ @chu\n";

    #[test]
    fn codeowners_du_thi_xanh() {
        assert!(check_codeowners(GOOD).is_empty());
    }

    #[test]
    fn codeowners_thieu_mot_tep_thi_do() {
        let t = GOOD.replace("/checks/Cargo.toml @chu\n", "");
        let red = check_codeowners(&t);
        assert_eq!(red.len(), 1);
        assert!(red[0].contains("checks/Cargo.toml"));
    }

    #[test]
    fn codeowners_dong_cuoi_go_chu_du_an_thi_do() {
        let t = format!("{GOOD}/choices.md @agent\n");
        assert!(check_codeowners(&t).iter().any(|r| r.contains("choices.md")));
    }

    #[test]
    fn codeowners_khong_giu_github_thi_do() {
        let t = GOOD.replace("/.github/ @chu\n", "");
        assert!(check_codeowners(&t)[0].contains("`.github/` không có người giữ"));
    }

    #[test]
    fn codeowners_mau_la_thi_do() {
        let t = format!("{GOOD}/docs/**/x @chu\n");
        assert!(check_codeowners(&t).iter().any(|r| r.contains("không hiểu chắc")));
    }

    #[test]
    fn bao_ve_nhanh() {
        let good = r#"{"required_status_checks": {"strict": true, "contexts": ["unit-tests", "guard", "proof1"]}, "enforce_admins": true, "required_pull_request_reviews": {"require_code_owner_reviews": true, "dismiss_stale_reviews": true, "require_last_push_approval": true}, "allow_force_pushes": false, "allow_deletions": false}"#;
        assert!(check_protection(good).is_empty());
        let bad = good.replace("\"enforce_admins\": true", "\"enforce_admins\": false");
        assert_eq!(check_protection(&bad).len(), 1);
        let missing = good.replace("\"allow_deletions\": false", "\"x\": 1");
        assert!(check_protection(&missing)[0].contains("thiếu `allow_deletions`"));
        let no_guard = good.replace(", \"guard\"", "");
        assert_eq!(check_protection(&no_guard), vec!["SR-1: check `guard` chưa bắt buộc trong branch-protection.json"]);
    }

    #[test]
    fn ten_o_goc() {
        let actual: BTreeSet<String> = ["README.md", "checks"].iter().map(|s| s.to_string()).collect();
        assert!(check_root_names("# x\nREADME.md\nchecks\n", &actual).is_empty());
        let red = check_root_names("README.md\ncu\n", &actual);
        assert_eq!(red.len(), 2);
    }

    #[test]
    fn duong_dan_tuong_doi() {
        assert_eq!(relative(Path::new("C:/repo"), "C:\\repo\\choices.md"), "choices.md");
        assert_eq!(relative(Path::new("."), "./a/b.md"), "a/b.md");
    }
}
