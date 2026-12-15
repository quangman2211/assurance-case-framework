//! SR-70 (C-153): `acf guard audit <owner>/<repo> --since <YYYY-MM-DD>` quét sau merge,
//! chạy ngoài repo được quét (ở repo này: phiên home, theo lịch), chỉ đọc qua API. Nơi không
//! có bảo vệ nhánh, check của SR-69 đỏ vẫn merge được: lần quét này là chỗ phát hiện, sau
//! merge, không chặn trước (KL-59).

use crate::choice::approval::{self, in_trust_root, Api};
use crate::json::Value;

/// Workflow gọi `acf guard approval` ở sự kiện `pull_request_target` (SR-69).
pub const APPROVAL_WORKFLOW: &str = ".github/workflows/acf-approval.yml";

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

/// Lần chạy workflow SR-69 cho PR `number` ở đúng head `head` có kết luận `success`.
fn check_green(runs: &[Value], number: f64, head: &str) -> bool {
    let mut found = None;
    for r in runs {
        let mine = matches!(r.get("pull_requests"), Some(Value::Arr(ps)) if ps.iter().any(|p| {
            p.get("number") == Some(&Value::Num(number))
                && p.get("head").map(|h| s(h, "sha")) == Some(head)
        }));
        if mine && s(r, "event") == "pull_request_target" && s(r, "path") == APPROVAL_WORKFLOW {
            // Danh sách mới trước: lần chạy đầu tiên gặp là lần cuối cùng.
            found.get_or_insert(s(r, "conclusion") == "success");
        }
    }
    found == Some(true)
}

/// Mọi lần chạy `pull_request_target` của workflow SR-69 (mới trước). Workflow chưa có
/// thì danh sách rỗng, nên mọi PR đều thiếu check.
fn workflow_runs(api: &dyn Api, repo: &str) -> Result<Vec<Value>, String> {
    let wf = APPROVAL_WORKFLOW.rsplit('/').next().unwrap_or("");
    let mut out = Vec::new();
    for page in 1.. {
        let path = format!(
            "repos/{repo}/actions/workflows/{wf}/runs?event=pull_request_target&per_page=100&page={page}"
        );
        let runs = match api.get(&path) {
            Ok(v) => match v.get("workflow_runs") {
                Some(Value::Arr(a)) => a.clone(),
                _ => return Err(format!("{path}: no workflow_runs")),
            },
            Err(e) if e.contains("HTTP 404") => Vec::new(),
            Err(e) => return Err(e),
        };
        let n = runs.len();
        out.extend(runs);
        if n < 100 {
            break;
        }
    }
    Ok(out)
}

/// Các dòng báo cho PR đã merge vào `main` từ `since`.
fn merged_prs(api: &dyn Api, repo: &str, main: &str, since: &str) -> Result<Vec<String>, String> {
    let runs = workflow_runs(api, repo)?;
    let mut out = Vec::new();
    for p in approval::list(api, &format!("repos/{repo}/pulls?state=closed&base={main}"))? {
        let merged = s(&p, "merged_at");
        // So theo ngày (10 ký tự đầu của thời điểm ISO).
        if merged.is_empty() || merged.get(..10).unwrap_or(merged) < since {
            continue;
        }
        let Some(Value::Num(n)) = p.get("number") else {
            continue;
        };
        let head = p.get("head").map(|h| s(h, "sha")).unwrap_or("");
        let (text, ok) = approval::run(api, repo, &format!("{n}"), Some(head))?;
        if !ok {
            let why = text
                .lines()
                .last()
                .unwrap_or("")
                .trim_start_matches("approval: ");
            out.push(format!("PR #{n}: {why}"));
        }
        if !check_green(&runs, *n, head) {
            out.push(format!(
                "PR #{n}: no green run of {APPROVAL_WORKFLOW} on {head}"
            ));
        }
    }
    Ok(out)
}

/// Các dòng báo cho commit vào `main` từ `since` không thuộc PR nào mà chạm gốc tin cậy.
fn direct_commits(
    api: &dyn Api,
    repo: &str,
    main: &str,
    since: &str,
) -> Result<Vec<String>, String> {
    let toml =
        approval::content(api, repo, "acf.toml", main)?.ok_or(format!("no acf.toml on {main}"))?;
    let cfg = crate::config::parse(&toml).map_err(|(l, m)| format!("acf.toml:{l}: {m}"))?;
    let mut out = Vec::new();
    for c in approval::list(
        api,
        &format!("repos/{repo}/commits?sha={main}&since={since}T00:00:00Z"),
    )? {
        let sha = s(&c, "sha");
        if !approval::list(api, &format!("repos/{repo}/commits/{sha}/pulls"))?.is_empty() {
            continue;
        }
        let detail = api.get(&format!("repos/{repo}/commits/{sha}"))?;
        let Some(Value::Arr(files)) = detail.get("files") else {
            return Err(format!("commit {sha}: no file list"));
        };
        let touched: Vec<&str> = files
            .iter()
            .flat_map(|f| [s(f, "filename"), s(f, "previous_filename")])
            .filter(|p| !p.is_empty() && in_trust_root(&cfg, p))
            .collect();
        if !touched.is_empty() {
            out.push(format!(
                "commit {sha}: on {main} without a pull request, touches {}",
                touched.join(", ")
            ));
        }
    }
    Ok(out)
}

/// Quét `repo` từ ngày `since` (YYYY-MM-DD): (lời in, số dòng báo).
pub fn audit(api: &dyn Api, repo: &str, since: &str) -> Result<(String, usize), String> {
    if !crate::config::date(since) {
        return Err(format!("--since {since}: must be a date YYYY-MM-DD"));
    }
    let r = api.get(&format!("repos/{repo}"))?;
    let main = r
        .get("default_branch")
        .and_then(Value::as_str)
        .ok_or("no default branch")?;
    let mut lines = merged_prs(api, repo, main, since)?;
    lines.extend(direct_commits(api, repo, main, since)?);
    let mut text: String = lines.iter().map(|l| format!("{l}\n")).collect();
    text += &format!(
        "audit: {} — {} finding(s) on {main} since {since}\n",
        if lines.is_empty() { "green" } else { "red" },
        lines.len()
    );
    Ok((text, lines.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json;
    use std::collections::BTreeMap;

    struct Fake(BTreeMap<String, String>);

    impl Api for Fake {
        fn get(&self, path: &str) -> Result<Value, String> {
            match self.0.get(path) {
                Some(t) => match t.strip_prefix("ERR:") {
                    Some(e) => Err(e.to_string()),
                    None => json::parse(t),
                },
                None => Err(format!("gh api {path}: Not Found (HTTP 404)")),
            }
        }
    }

    fn b64(s: &str) -> String {
        const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for ch in s.as_bytes().chunks(3) {
            let n = ch
                .iter()
                .enumerate()
                .fold(0u32, |a, (i, b)| a | (*b as u32) << (16 - 8 * i));
            for i in 0..4 {
                out.push(if i <= ch.len() {
                    A[(n >> (18 - 6 * i) & 63) as usize] as char
                } else {
                    '='
                });
            }
        }
        out
    }

    fn run_json(n: u32, head: &str, event: &str, path: &str, conclusion: &str) -> String {
        format!(
            r#"{{"event":"{event}","path":"{path}","conclusion":"{conclusion}","pull_requests":[{{"number":{n},"head":{{"sha":"{head}"}}}}]}}"#
        )
    }

    #[test]
    fn sr70_lan_chay_xanh() {
        let w = APPROVAL_WORKFLOW;
        let runs = |items: &[String]| match json::parse(&format!("[{}]", items.join(","))) {
            Ok(Value::Arr(a)) => a,
            _ => panic!(),
        };
        let ok = run_json(1, "h", "pull_request_target", w, "success");
        assert!(check_green(&runs(std::slice::from_ref(&ok)), 1.0, "h"));
        // Lần chạy mới nhất (đứng đầu) đỏ thì không xanh, dù lần trước xanh.
        let red = run_json(1, "h", "pull_request_target", w, "failure");
        assert!(!check_green(&runs(&[red, ok.clone()]), 1.0, "h"));
        assert!(!check_green(&runs(std::slice::from_ref(&ok)), 2.0, "h"));
        assert!(!check_green(&runs(&[ok]), 1.0, "x"));
        // Check trùng tên từ workflow khác hay sự kiện `pull_request`: không tính.
        assert!(!check_green(
            &runs(&[run_json(1, "h", "pull_request", w, "success")]),
            1.0,
            "h"
        ));
        let other = run_json(
            1,
            "h",
            "pull_request_target",
            ".github/workflows/x.yml",
            "success",
        );
        assert!(!check_green(&runs(&[other]), 1.0, "h"));
        assert!(!check_green(&[], 1.0, "h"));
    }

    /// Repo giả `u/r`: PR 1 (src, có check xanh), PR 2 (merge trước mốc), PR 3 (đóng không
    /// merge), PR 4 (đổi `acf.toml`, không duyệt, không check); commit c1 thuộc PR, c2 đẩy
    /// thẳng đổi `acf.toml`, c3 đẩy thẳng đổi `src/`.
    fn repo() -> Fake {
        let mut m = BTreeMap::new();
        let mut put = |k: &str, v: String| {
            m.insert(k.to_string(), v);
        };
        let file = |t: &str| format!(r#"{{"encoding":"base64","content":"{}"}}"#, b64(t));
        put("repos/u/r", r#"{"default_branch":"main"}"#.into());
        put(
            "repos/u/r/contents/acf.toml?ref=main",
            file("locked_files = []\n"),
        );
        put(
            "repos/u/r/contents/.github/CODEOWNERS?ref=main",
            file("/acf.toml @o\n"),
        );
        put(
            "repos/u/r/pulls?state=closed&base=main&per_page=100&page=1",
            r#"[{"number":1,"merged_at":"2026-12-16T01:00:00Z","head":{"sha":"h1"}},
                {"number":2,"merged_at":"2026-12-01T01:00:00Z","head":{"sha":"h2"}},
                {"number":3,"merged_at":null,"head":{"sha":"h3"}},
                {"number":4,"merged_at":"2026-12-15T09:00:00Z","head":{"sha":"h4"}}]"#
                .into(),
        );
        for (n, f) in [(1, "src/a.rs"), (4, "acf.toml")] {
            put(
                &format!("repos/u/r/pulls/{n}"),
                format!(r#"{{"head":{{"sha":"h{n}"}},"base":{{"sha":"b"}},"changed_files":1}}"#),
            );
            put(
                &format!("repos/u/r/compare/b...h{n}"),
                r#"{"merge_base_commit":{"sha":"m"}}"#.into(),
            );
            put(
                &format!("repos/u/r/pulls/{n}/files?per_page=100&page=1"),
                format!(r#"[{{"filename":"{f}","status":"modified"}}]"#),
            );
            put(
                &format!("repos/u/r/pulls/{n}/reviews?per_page=100&page=1"),
                "[]".into(),
            );
        }
        put(
            "repos/u/r/contents/acf.toml?ref=m",
            file("locked_files = []\n"),
        );
        put(
            "repos/u/r/contents/acf.toml?ref=h4",
            file("locked_files = []\nrequire_trace = true\n"),
        );
        put(
            "repos/u/r/actions/workflows/acf-approval.yml/runs?event=pull_request_target&per_page=100&page=1",
            format!(
                r#"{{"workflow_runs":[{}]}}"#,
                run_json(1, "h1", "pull_request_target", APPROVAL_WORKFLOW, "success")
            ),
        );
        put(
            "repos/u/r/commits?sha=main&since=2026-12-15T00:00:00Z&per_page=100&page=1",
            r#"[{"sha":"c1"},{"sha":"c2"},{"sha":"c3"}]"#.into(),
        );
        put(
            "repos/u/r/commits/c1/pulls?per_page=100&page=1",
            r#"[{"number":1}]"#.into(),
        );
        for (c, f) in [("c2", "acf.toml"), ("c3", "src/b.rs")] {
            put(
                &format!("repos/u/r/commits/{c}/pulls?per_page=100&page=1"),
                "[]".into(),
            );
            put(
                &format!("repos/u/r/commits/{c}"),
                format!(r#"{{"files":[{{"filename":"{f}"}}]}}"#),
            );
        }
        Fake(m)
    }

    #[test]
    fn sr70_quet_sau_merge() {
        let (text, n) = audit(&repo(), "u/r", "2026-12-15").unwrap();
        assert_eq!(n, 3, "{text}");
        assert!(
            text.contains("PR #4: red — 1 file(s) need the owner; no approval by @o on h4\n"),
            "{text}"
        );
        assert!(
            text.contains("PR #4: no green run of .github/workflows/acf-approval.yml on h4\n"),
            "{text}"
        );
        assert!(
            text.contains("commit c2: on main without a pull request, touches acf.toml\n"),
            "{text}"
        );
        assert!(!text.contains("PR #1") && !text.contains("PR #2") && !text.contains("PR #3"));
        assert!(!text.contains("c3") && !text.contains("c1"));
        assert!(text.ends_with("audit: red — 3 finding(s) on main since 2026-12-15\n"));
        assert!(audit(&repo(), "u/r", "15/12/2026").is_err());
        let mut f = repo();
        f.0.insert(
            "repos/u/r/actions/workflows/acf-approval.yml/runs?event=pull_request_target&per_page=100&page=1".into(),
            "ERR:gh api: (HTTP 500)".into(),
        );
        assert!(audit(&f, "u/r", "2026-12-15").is_err());
        // Lỗi API (khác 404) thì lỗi, không xanh.
        let mut f = repo();
        f.0.insert(
            "repos/u/r/commits/c3".into(),
            "ERR:gh api: (HTTP 500)".into(),
        );
        assert!(audit(&f, "u/r", "2026-12-15").is_err());
        // Lần chạy xanh của PR 1 nằm ở trang 2 của danh sách lần chạy.
        let mut f = repo();
        let p1 = "repos/u/r/actions/workflows/acf-approval.yml/runs?event=pull_request_target&per_page=100&page=1";
        let green = f.0[p1].clone();
        let filler: Vec<String> = (0..100)
            .map(|_| run_json(9, "x", "pull_request_target", APPROVAL_WORKFLOW, "failure"))
            .collect();
        f.0.insert(
            p1.into(),
            format!(r#"{{"workflow_runs":[{}]}}"#, filler.join(",")),
        );
        f.0.insert(p1.replace("&page=1", "&page=2"), green);
        let (text, n) = audit(&f, "u/r", "2026-12-15").unwrap();
        assert_eq!(n, 3, "{text}");
        // Mốc là ngày 16: PR 4 (merge ngày 15) không còn trong lần quét.
        assert_eq!(merged_prs(&repo(), "u/r", "main", "2026-12-16"), Ok(vec![]));
        // Chưa có workflow SR-69 (404): mọi PR merge đều thiếu check.
        let mut f = repo();
        f.0.remove("repos/u/r/actions/workflows/acf-approval.yml/runs?event=pull_request_target&per_page=100&page=1");
        let (text, _) = audit(&f, "u/r", "2026-12-15").unwrap();
        assert!(text.contains("PR #1: no green run"), "{text}");
    }
}
