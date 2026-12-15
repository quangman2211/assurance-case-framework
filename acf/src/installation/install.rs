//! `acf guard install`: sinh CODEOWNERS và workflow CI cho một
//! dự án dùng `acf`, rồi in hướng dẫn mà chủ dự án tự làm bằng danh tính của mình.

use crate::config::Config;
use std::path::Path;

/// Chỗ GitHub nhận tệp CODEOWNERS, và tệp workflow `acf` sinh ra.
pub const OWNERS_PLACES: [&str; 3] = [".github/CODEOWNERS", "CODEOWNERS", "docs/CODEOWNERS"];
pub const WORKFLOW: &str = ".github/workflows/acf.yml";
/// Tên job, cũng là tên check bắt buộc.
pub const CHECK: &str = "acf";
/// Repo chứa Action.
pub const ACTION_REPO: &str = "quangman2211/assurance-case-framework";

/// Tài khoản dạng `@ten`.
pub fn handle(account: &str) -> String {
    format!("@{}", account.trim_start_matches('@'))
}

/// CODEOWNERS khoá `acf.toml`, `.github/`, các tệp trong `locked_files` và thư mục kho.
/// Tệp của chủ dự án không khoá: lời chốt ghi qua sổ lời là đủ.
pub fn codeowners(account: &str, cfg: &Config) -> String {
    let h = handle(account);
    let mut s = String::from(
        "# Owner files (acf guard install, SR-30): changes need the owner's approval.\n",
    );
    let refs = format!("{}/", cfg.references.trim_end_matches('/'));
    for p in ["acf.toml", ".github/"]
        .into_iter()
        .chain(cfg.locked_files.iter().map(String::as_str))
        .chain([refs.trim_start_matches("./")])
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

/// Lệnh bật bảo vệ nhánh; chủ dự án tự chạy.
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

/// Hạn chờ một lệnh git của `default_branch`, kể cả khi hỏi `origin` (mọi giao thức).
const ASK_LIMIT: std::time::Duration = std::time::Duration::from_secs(10);

/// Chạy `git -C root args`, chờ tối đa `limit`: quá hạn thì dừng cả cây tiến trình (git và các
/// tiến trình con như `git-remote-https`, `ssh`) và trả `None`; lỗi cũng `None`. Trên Unix git
/// chạy trong nhóm tiến trình riêng để dừng cả nhóm; trên Windows dùng `taskkill /T`. Hạn chờ của
/// ssh và http vẫn đặt, làm lớp chặn thêm. Stdout đọc ở luồng riêng, nên output lớn không kẹt.
fn git_within(root: &Path, args: &[&str], limit: std::time::Duration) -> Option<String> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(root)
        .env("GIT_TERMINAL_PROMPT", "0")
        .args([
            "-c",
            "core.sshCommand=ssh -o BatchMode=yes -o ConnectTimeout=10",
            "-c",
            "http.lowSpeedLimit=1",
            "-c",
            "http.lowSpeedTime=10",
        ])
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut child = cmd.spawn().ok()?;
    let mut so = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut out = String::new();
        so.read_to_string(&mut out).ok().map(|_| out)
    });
    let start = std::time::Instant::now();
    let status = loop {
        match child.try_wait().ok()? {
            Some(s) => break s,
            None if start.elapsed() >= limit => {
                kill_tree(child.id());
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            None => std::thread::sleep(std::time::Duration::from_millis(20)),
        }
    };
    let out = reader.join().ok()??;
    status.success().then(|| out.trim().to_string())
}

/// Dừng tiến trình `pid` cùng mọi tiến trình con của nó.
fn kill_tree(pid: u32) {
    #[cfg(unix)]
    let _ = std::process::Command::new("kill")
        .args(["-KILL", "--", &format!("-{pid}")])
        .status();
    #[cfg(windows)]
    let _ = std::process::Command::new("taskkill")
        .args(["/T", "/F", "/PID", &pid.to_string()])
        .status();
}

/// Nhánh chính, để bảo vệ: nhánh `origin/HEAD` trỏ tới; không có (repo tạo ở máy rồi push) thì
/// hỏi `origin` (`git ls-remote --symref origin HEAD`); không có nữa thì `main` hay `master` ở máy,
/// rồi ở `origin`. Không đoán được thì `None`: không lấy nhánh đang đứng, vì agent hay chạy lệnh
/// trên nhánh làm việc, chép lệnh in ra thì bảo vệ nhầm nhánh.
pub fn default_branch(root: &Path) -> Option<String> {
    let git = |args: &[&str]| git_within(root, args, ASK_LIMIT);
    let origin_head = || {
        git(&[
            "symbolic-ref",
            "--quiet",
            "--short",
            "refs/remotes/origin/HEAD",
        ])
        .and_then(|r| r.strip_prefix("origin/").map(String::from))
    };
    let remote_head = || {
        git(&["ls-remote", "--symref", "origin", "HEAD"]).and_then(|o| {
            o.lines().find_map(|l| {
                l.strip_prefix("ref: refs/heads/")
                    .and_then(|r| r.strip_suffix("\tHEAD"))
                    .map(String::from)
            })
        })
    };
    let named = || {
        ["refs/heads", "refs/remotes/origin"].iter().find_map(|at| {
            ["main", "master"]
                .into_iter()
                .find(|b| {
                    git(&["rev-parse", "--verify", "--quiet", &format!("{at}/{b}")]).is_some()
                })
                .map(String::from)
        })
    };
    origin_head().or_else(remote_head).or_else(named)
}

/// Lời dặn in ra sau khi ghi các tệp `written`. Không biết nhánh chính thì lệnh để chỗ trống
/// `<main branch>` và nói rõ phải điền.
pub fn instructions(account: &str, branch: Option<&str>, written: &[&str]) -> String {
    let files = written
        .iter()
        .map(|f| format!("`{f}`"))
        .collect::<Vec<_>>()
        .join(" and ");
    let (name, note) = match branch {
        Some(b) => (b.to_string(), String::new()),
        None => (
            "<main branch>".to_string(),
            "   acf could not tell the main branch: write its name in place of <main branch>.\n"
                .to_string(),
        ),
    };
    format!(
        "Next steps, done by the owner ({}), not by the agent:\n\
1. Give the agent its own GitHub account (a bot), and let it push and open PRs only with that account. \
If the agent uses your account it can approve its own changes, and the gate means nothing (C-83).\n\
2. Commit {files}, then turn on branch protection for `{name}` with your own account:\n   {}\n{note}\
   On a private repository the free plan refuses this (403); the gate then does not exist.\n",
        handle(account),
        protection_command(&name)
    )
}

/// Kết quả của `install`.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// Tệp đã ghi, và tệp đã có nên giữ nguyên.
    Written {
        written: Vec<&'static str>,
        kept: Vec<&'static str>,
    },
    Exists(Vec<&'static str>),
    /// Có tệp không ghi được (như `.github` là một tệp): tệp đã ghi, tệp hỏng. Thiếu workflow mà
    /// bật bảo vệ nhánh với check `acf` thì mọi PR kẹt, nên không in lời dặn.
    Failed {
        written: Vec<&'static str>,
        kept: Vec<&'static str>,
        failed: Vec<&'static str>,
    },
    NotGit,
}

/// Ghi từng tệp còn thiếu (CODEOWNERS khi chưa có ở chỗ nào GitHub nhận; workflow khi chưa có),
/// giữ nguyên tệp đã có. Repo đã có workflow từ trước vẫn nhận CODEOWNERS khoá. Cả hai đã có thì
/// không ghi gì.
pub fn install(root: &Path, account: &str, cfg: &Config, version: &str) -> Outcome {
    if !root.join(".git").exists() {
        return Outcome::NotGit;
    }
    let kept: Vec<&'static str> = OWNERS_PLACES
        .into_iter()
        .chain([WORKFLOW])
        .filter(|p| root.join(p).exists())
        .collect();
    let owners = OWNERS_PLACES.iter().any(|p| kept.contains(p));
    let mut files = Vec::new();
    if !owners {
        files.push((OWNERS_PLACES[0], codeowners(account, cfg)));
    }
    if !kept.contains(&WORKFLOW) {
        files.push((WORKFLOW, workflow(version)));
    }
    if files.is_empty() {
        return Outcome::Exists(kept);
    }
    let mut written = Vec::new();
    let mut failed = Vec::new();
    for (p, text) in files {
        let f = root.join(p);
        if let Some(d) = f.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if std::fs::write(&f, text).is_ok() {
            written.push(p);
        } else {
            failed.push(p);
        }
    }
    if !failed.is_empty() {
        return Outcome::Failed {
            written,
            kept,
            failed,
        };
    }
    Outcome::Written { written, kept }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noi_dung_codeowners() {
        let cfg = Config {
            owner_files: vec!["choices.md".into()],
            locked_files: vec!["acf/mutants.toml".into(), "/acf/Cargo.toml".into()],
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
                "/acf/mutants.toml @an",
                "/acf/Cargo.toml @an",
                "/references/ @an"
            ]
        );
        let cfg = Config {
            references: "./docs/refs/".into(),
            ..Config::default()
        };
        assert!(codeowners("an", &cfg).ends_with("\n/docs/refs/ @an\n"));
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
        let i = instructions("an", Some("dev"), &[".github/CODEOWNERS"]);
        assert!(
            i.contains("(@an)")
                && i.contains("branches/dev/protection")
                && i.contains("Commit `.github/CODEOWNERS`, then")
                && i.contains("C-83")
                && i.contains("403")
                && !i.contains("<main branch>"),
            "{i}"
        );
        let i = instructions("an", None, &[".github/CODEOWNERS", WORKFLOW]);
        assert!(
            i.contains("branches/<main branch>/protection")
                && i.contains("could not tell the main branch")
                && i.contains("Commit `.github/CODEOWNERS` and `.github/workflows/acf.yml`"),
            "{i}"
        );
    }

    #[test]
    fn nhanh_chinh() {
        use crate::testutil::{git as g, repo};
        // Không có `origin`, không có `main`/`master`: không đoán, không lấy nhánh đang đứng.
        let d = repo(&[("a", "x\n")]);
        g(&d, &["checkout", "-q", "-b", "lam-viec"]);
        assert_eq!(default_branch(&d), None);
        // Repo tạo ở máy rồi push lên: không có `origin/HEAD`, hỏi `origin`.
        let bare = std::path::PathBuf::from(format!("{}-goc.git", d.display()));
        let _ = std::fs::remove_dir_all(&bare);
        g(
            &d,
            &[
                "init",
                "-q",
                "--bare",
                "-b",
                "trunk",
                bare.to_str().unwrap(),
            ],
        );
        g(&d, &["remote", "add", "origin", bare.to_str().unwrap()]);
        g(&d, &["push", "-q", "origin", "base:trunk"]);
        assert_eq!(default_branch(&d).as_deref(), Some("trunk"));
        g(&d, &["remote", "remove", "origin"]);
        // `master` ở máy thắng `main` chỉ còn sót ở `origin`.
        g(&d, &["branch", "master"]);
        g(&d, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        assert_eq!(default_branch(&d).as_deref(), Some("master"));
        g(&d, &["branch", "-q", "-D", "master"]);
        assert_eq!(default_branch(&d).as_deref(), Some("main"));
        // `origin/HEAD` nói nhánh chính thì theo nó.
        g(&d, &["update-ref", "refs/remotes/origin/dev", "HEAD"]);
        g(
            &d,
            &[
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/dev",
            ],
        );
        assert_eq!(default_branch(&d).as_deref(), Some("dev"));
        // `origin` không trả lời: dừng sau hạn chờ, không treo (mọi giao thức).
        // Tiến trình con của git (ở đây `sleep`) cũng phải dừng, không bị bỏ lại chạy tiếp.
        g(&d, &["config", "protocol.ext.allow", "always"]);
        let pid_file = std::path::PathBuf::from(format!("{}-pid", d.display()));
        let url = format!(
            "ext::sh -c echo% $$% >{}% ;% exec% sleep% 30",
            pid_file.display()
        );
        g(&d, &["remote", "add", "cham", &url]);
        let t = std::time::Instant::now();
        assert_eq!(
            git_within(
                &d,
                &["ls-remote", "cham"],
                std::time::Duration::from_millis(500)
            ),
            None
        );
        assert!(
            t.elapsed() < std::time::Duration::from_secs(5),
            "{:?}",
            t.elapsed()
        );
        #[cfg(unix)]
        {
            let pid = std::fs::read_to_string(&pid_file)
                .unwrap()
                .trim()
                .to_string();
            std::thread::sleep(std::time::Duration::from_millis(200));
            let alive = std::process::Command::new("kill")
                .args(["-0", &pid])
                .status()
                .unwrap()
                .success();
            assert!(!alive, "sleep {pid} still runs");
        }
        let _ = std::fs::remove_file(&pid_file);
        assert_eq!(
            git_within(&d, &["rev-parse", "--abbrev-ref", "HEAD"], ASK_LIMIT).as_deref(),
            Some("lam-viec")
        );
        assert_eq!(git_within(&d, &["khong-co-lenh-nay"], ASK_LIMIT), None);
        let _ = std::fs::remove_dir_all(&bare);
    }

    #[test]
    fn cai_khong_ghi_de() {
        let cfg = Config::default();
        let d = crate::testutil::dir(&[]);
        assert_eq!(install(&d, "an", &cfg, "0.1.0"), Outcome::NotGit);
        std::fs::create_dir_all(d.join(".git")).unwrap();
        assert_eq!(
            install(&d, "an", &cfg, "0.1.0"),
            Outcome::Written {
                written: vec![".github/CODEOWNERS", WORKFLOW],
                kept: vec![]
            }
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
        // CODEOWNERS đã có ở chỗ khác: giữ nguyên, không ghi thêm bản thứ hai; vẫn ghi workflow.
        for place in ["CODEOWNERS", "docs/CODEOWNERS"] {
            let e = crate::testutil::dir(&[(".git/HEAD", "x"), (place, "* @y\n")]);
            assert_eq!(
                install(&e, "an", &cfg, "0.1.0"),
                Outcome::Written {
                    written: vec![WORKFLOW],
                    kept: vec![place]
                }
            );
            assert!(!e.join(".github/CODEOWNERS").exists());
            assert_eq!(std::fs::read_to_string(e.join(place)).unwrap(), "* @y\n");
        }
        // Không ghi được tệp nào (`.github` là một tệp): báo lỗi, không coi là đã ghi.
        let e = crate::testutil::dir(&[(".git/HEAD", "x"), (".github", "tep\n")]);
        assert_eq!(
            install(&e, "an", &cfg, "0.1.0"),
            Outcome::Failed {
                written: vec![],
                kept: vec![],
                failed: vec![".github/CODEOWNERS", WORKFLOW]
            }
        );
        // Ghi được CODEOWNERS mà workflow hỏng (`.github/workflows` là một tệp): vẫn là lỗi.
        let e = crate::testutil::dir(&[(".git/HEAD", "x"), (".github/workflows", "tep\n")]);
        assert_eq!(
            install(&e, "an", &cfg, "0.1.0"),
            Outcome::Failed {
                written: vec![".github/CODEOWNERS"],
                kept: vec![],
                failed: vec![WORKFLOW]
            }
        );
        // Repo đã có workflow từ trước (đã dùng ACF): vẫn nhận CODEOWNERS khoá.
        let e = crate::testutil::dir(&[(".git/HEAD", "x"), (WORKFLOW, "name: cu\n")]);
        assert_eq!(
            install(&e, "an", &cfg, "0.1.0"),
            Outcome::Written {
                written: vec![".github/CODEOWNERS"],
                kept: vec![WORKFLOW]
            }
        );
        assert_eq!(
            std::fs::read_to_string(e.join(WORKFLOW)).unwrap(),
            "name: cu\n"
        );
        assert!(std::fs::read_to_string(e.join(".github/CODEOWNERS"))
            .unwrap()
            .contains("/acf.toml @an"));
    }
}
