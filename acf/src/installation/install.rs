//! `acf guard install` (SR-30, R-2, R-7; C-70, C-83): sinh CODEOWNERS và workflow CI cho một
//! dự án dùng `acf`, rồi in hướng dẫn mà chủ dự án tự làm bằng danh tính của mình.

use crate::config::Config;
use std::path::Path;

/// Chỗ GitHub nhận tệp CODEOWNERS, và tệp workflow `acf` sinh ra.
pub const OWNERS_PLACES: [&str; 3] = [".github/CODEOWNERS", "CODEOWNERS", "docs/CODEOWNERS"];
pub const WORKFLOW: &str = ".github/workflows/acf.yml";
/// Tên job, cũng là tên check bắt buộc.
pub const CHECK: &str = "acf";
/// Repo chứa Action (SR-31).
pub const ACTION_REPO: &str = "quangman2211/assurance-case-framework";

/// Tài khoản dạng `@ten`.
pub fn handle(account: &str) -> String {
    format!("@{}", account.trim_start_matches('@'))
}

/// CODEOWNERS khoá `acf.toml`, `.github/`, các tệp của chủ dự án và thư mục kho (SR-42).
pub fn codeowners(account: &str, cfg: &Config) -> String {
    let h = handle(account);
    let mut s = String::from(
        "# Owner files (acf guard install, SR-30): changes need the owner's approval.\n",
    );
    let refs = format!("{}/", cfg.references.trim_end_matches('/'));
    // Sổ lời chỉ thêm, khoá như kho, không vào `owner_files` (SR-48).
    let d = cfg.dossier.trim_end_matches('/').trim_start_matches("./");
    let ledger = match d {
        "" | "." => "problem-space/stakeholder-statements.md".to_string(),
        d => format!("{d}/problem-space/stakeholder-statements.md"),
    };
    for p in ["acf.toml", ".github/"]
        .into_iter()
        .chain(cfg.owner_files.iter().map(String::as_str))
        .chain([ledger.as_str(), refs.trim_start_matches("./")])
    {
        s += &format!("/{} {h}\n", p.trim_start_matches('/'));
    }
    s
}

/// Workflow gọi Action ở tag trùng phiên bản của `acf`.
pub fn workflow(version: &str) -> String {
    format!(
        "name: acf\non:\n  pull_request:\njobs:\n  {CHECK}:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n        with:\n          fetch-depth: 0\n      - uses: {ACTION_REPO}@v{version}\n"
    )
}

/// Lệnh bật bảo vệ nhánh; chủ dự án tự chạy (K-2, K-8).
pub fn protection_command(branch: &str) -> String {
    format!(
        "gh api -X PUT repos/{{owner}}/{{repo}}/branches/{branch}/protection \
-F required_status_checks[strict]=true -f required_status_checks[contexts][]={CHECK} \
-F enforce_admins=true \
-F required_pull_request_reviews[require_code_owner_reviews]=true \
-F required_pull_request_reviews[dismiss_stale_reviews]=true \
-F restrictions=null"
    )
}

/// Nhánh hiện tại theo `.git/HEAD`; không đọc được thì `main`.
pub fn branch(root: &Path) -> String {
    std::fs::read_to_string(root.join(".git/HEAD"))
        .ok()
        .and_then(|h| h.trim().strip_prefix("ref: refs/heads/").map(String::from))
        .unwrap_or_else(|| "main".into())
}

/// Lời dặn in ra sau khi ghi tệp.
pub fn instructions(account: &str, branch: &str) -> String {
    format!(
        "Next steps, done by the owner ({}), not by the agent:\n\
1. Give the agent its own GitHub account (a bot), and let it push and open PRs only with that account. \
If the agent uses your account it can approve its own changes, and the gate means nothing (C-83).\n\
2. Commit the two files, then turn on branch protection for `{branch}` with your own account:\n   {}\n\
   On a private repository the free plan refuses this (403); the gate then does not exist.\n",
        handle(account),
        protection_command(branch)
    )
}

/// Kết quả của `install`.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Written(Vec<&'static str>),
    Exists(Vec<&'static str>),
    NotGit,
}

/// SR-30: ghi hai tệp nếu chưa có tệp nào; không ghi gì nếu đã có.
pub fn install(root: &Path, account: &str, cfg: &Config, version: &str) -> Outcome {
    if !root.join(".git").exists() {
        return Outcome::NotGit;
    }
    let existing: Vec<&'static str> = OWNERS_PLACES
        .into_iter()
        .chain([WORKFLOW])
        .filter(|p| root.join(p).exists())
        .collect();
    if !existing.is_empty() {
        return Outcome::Exists(existing);
    }
    let files = [
        (OWNERS_PLACES[0], codeowners(account, cfg)),
        (WORKFLOW, workflow(version)),
    ];
    let mut written = Vec::new();
    for (p, text) in files {
        let f = root.join(p);
        if let Some(d) = f.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if std::fs::write(&f, text).is_ok() {
            written.push(p);
        }
    }
    Outcome::Written(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noi_dung_codeowners() {
        let cfg = Config {
            owner_files: vec!["choices.md".into(), "/problem-space/requirements.md".into()],
            ..Config::default()
        };
        assert_eq!(handle("@an"), "@an");
        assert_eq!(handle("an"), "@an");
        let s = codeowners("an", &cfg);
        let lines: Vec<_> = s.lines().skip(1).collect();
        assert_eq!(
            lines,
            [
                "/acf.toml @an",
                "/.github/ @an",
                "/choices.md @an",
                "/problem-space/requirements.md @an",
                "/problem-space/stakeholder-statements.md @an",
                "/references/ @an"
            ]
        );
        let cfg = Config {
            references: "./docs/refs/".into(),
            ..Config::default()
        };
        assert!(codeowners("an", &cfg).ends_with("\n/docs/refs/ @an\n"));
        let cfg = Config {
            dossier: "./docs/".into(),
            ..Config::default()
        };
        assert!(codeowners("an", &cfg)
            .contains("\n/docs/problem-space/stakeholder-statements.md @an\n"));
        assert!(s.starts_with('#'));
    }

    #[test]
    fn workflow_va_lenh() {
        let w = workflow("0.1.0");
        assert!(w.contains("  acf:\n"), "{w}");
        assert!(
            w.contains("uses: quangman2211/assurance-case-framework@v0.1.0\n"),
            "{w}"
        );
        assert!(w.contains("fetch-depth: 0"));
        assert!(w.contains("pull_request"));
        let c = protection_command("main");
        for part in [
            "branches/main/protection",
            "[strict]=true",
            "[contexts][]=acf",
            "enforce_admins=true",
            "require_code_owner_reviews]=true",
            "dismiss_stale_reviews]=true",
            "restrictions=null",
        ] {
            assert!(c.contains(part), "{part}: {c}");
        }
        let i = instructions("an", "dev");
        assert!(
            i.contains("(@an)")
                && i.contains("branches/dev/protection")
                && i.contains("C-83")
                && i.contains("403"),
            "{i}"
        );
    }

    #[test]
    fn nhanh_hien_tai() {
        let d = crate::testutil::dir(&[(".git/HEAD", "ref: refs/heads/trunk\n")]);
        assert_eq!(branch(&d), "trunk");
        let d = crate::testutil::dir(&[(".git/HEAD", "abc123\n")]);
        assert_eq!(branch(&d), "main");
        assert_eq!(branch(&d.join("khong")), "main");
    }

    #[test]
    fn cai_khong_ghi_de() {
        let cfg = Config::default();
        let d = crate::testutil::dir(&[]);
        assert_eq!(install(&d, "an", &cfg, "0.1.0"), Outcome::NotGit);
        std::fs::create_dir_all(d.join(".git")).unwrap();
        assert_eq!(
            install(&d, "an", &cfg, "0.1.0"),
            Outcome::Written(vec![".github/CODEOWNERS", WORKFLOW])
        );
        assert!(std::fs::read_to_string(d.join(".github/CODEOWNERS"))
            .unwrap()
            .contains("/acf.toml @an"));
        assert_eq!(
            install(&d, "x", &cfg, "0.1.0"),
            Outcome::Exists(vec![".github/CODEOWNERS", WORKFLOW])
        );
        assert!(!std::fs::read_to_string(d.join(".github/CODEOWNERS"))
            .unwrap()
            .contains("@x"));
        for place in ["CODEOWNERS", "docs/CODEOWNERS"] {
            let e = crate::testutil::dir(&[(".git/HEAD", "x"), (place, "* @y\n")]);
            assert_eq!(
                install(&e, "an", &cfg, "0.1.0"),
                Outcome::Exists(vec![place])
            );
            assert!(!e.join(WORKFLOW).exists());
        }
    }
}
