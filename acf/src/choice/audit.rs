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
fn workflow_runs(api: &dyn Api, repo: &str, since: &str) -> Result<Vec<Value>, String> {
    let wf = APPROVAL_WORKFLOW.rsplit('/').next().unwrap_or("");
    let mut out = Vec::new();
    for page in 1.. {
        let path = format!(
            "repos/{repo}/actions/workflows/{wf}/runs?event=pull_request_target&created=%3E%3D{since}&per_page=100&page={page}"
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
    let runs = workflow_runs(api, repo, since)?;
    let cfg = trust_config(api, repo, main)?;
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
        // Chỉ PR chạm gốc tin cậy mới cần xếp và đọc lượt duyệt (đỡ gọi API cho mọi PR).
        let ok = if touches_trust_root(api, repo, *n, &cfg)? {
            let (text, ok) = approval::run(api, repo, &format!("{n}"), Some(head))?;
            Some((text, ok))
        } else {
            None
        };
        if let Some((text, false)) = ok {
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

/// `acf.toml` của nhánh chính, cho danh sách gốc tin cậy.
fn trust_config(api: &dyn Api, repo: &str, main: &str) -> Result<crate::config::Config, String> {
    let toml =
        approval::content(api, repo, "acf.toml", main)?.ok_or(format!("no acf.toml on {main}"))?;
    crate::config::parse(&toml).map_err(|(l, m)| format!("acf.toml:{l}: {m}"))
}

/// PR `n` đổi (hay đổi tên) một tệp gốc tin cậy. Số tệp đọc được phải bằng `changed_files`.
fn touches_trust_root(
    api: &dyn Api,
    repo: &str,
    n: f64,
    cfg: &crate::config::Config,
) -> Result<bool, String> {
    let p = api.get(&format!("repos/{repo}/pulls/{n}"))?;
    let Some(Value::Num(count)) = p.get("changed_files") else {
        return Err(format!("pull request {n} has no changed_files"));
    };
    let files = approval::list(api, &format!("repos/{repo}/pulls/{n}/files"))?;
    if files.len() != *count as usize {
        return Err(format!(
            "pull request {n} changes {count} files, the API listed {}",
            files.len()
        ));
    }
    Ok(files.iter().any(|f| {
        [s(f, "filename"), s(f, "previous_filename")]
            .iter()
            .any(|p| !p.is_empty() && in_trust_root(cfg, p))
    }))
}

/// Tệp mà commit `sha` đổi (gồm tên cũ khi đổi tên), đọc hết các trang. API trả tối đa 3000
/// tệp: đủ 3000 thì có thể đã thiếu, nên lỗi.
fn commit_files(api: &dyn Api, repo: &str, sha: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for page in 1.. {
        let c = api.get(&format!(
            "repos/{repo}/commits/{sha}?per_page=100&page={page}"
        ))?;
        let Some(Value::Arr(files)) = c.get("files") else {
            return Err(format!("commit {sha}: no file list"));
        };
        for f in files {
            out.extend(
                [s(f, "filename"), s(f, "previous_filename")]
                    .into_iter()
                    .filter(|p| !p.is_empty())
                    .map(String::from),
            );
        }
        if files.len() < 100 {
            break;
        }
        if page * 100 >= 3000 {
            return Err(format!("commit {sha}: 3000 files or more, list may be cut"));
        }
    }
    Ok(out)
}

/// Commit có ở `after` mà không có ở `before`, đọc hết các trang; số đọc được phải bằng
/// `total_commits`.
fn pushed_commits(
    api: &dyn Api,
    repo: &str,
    before: &str,
    after: &str,
) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut total = 0;
    for page in 1.. {
        let c = api.get(&format!(
            "repos/{repo}/compare/{before}...{after}?per_page=100&page={page}"
        ))?;
        if let Some(Value::Num(n)) = c.get("total_commits") {
            total = *n as usize;
        }
        let Some(Value::Arr(cs)) = c.get("commits") else {
            return Err(format!("compare {before}...{after}: no commits"));
        };
        out.extend(cs.iter().map(|x| s(x, "sha").to_string()));
        if cs.len() < 100 {
            break;
        }
    }
    if out.len() != total {
        return Err(format!(
            "compare {before}...{after}: {total} commits, read {}",
            out.len()
        ));
    }
    Ok(out)
}

/// Mọi commit với tới được từ `sha` (lịch sử mới hoàn toàn sau force push), tối đa 3000;
/// nhiều hơn thì lỗi, vì không đọc hết.
fn history_of(api: &dyn Api, repo: &str, sha: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for page in 1..=30 {
        let Value::Arr(cs) = api.get(&format!(
            "repos/{repo}/commits?sha={sha}&per_page=100&page={page}"
        ))?
        else {
            return Err(format!("commits of {sha}: not a list"));
        };
        out.extend(cs.iter().map(|c| s(c, "sha").to_string()));
        if cs.len() < 100 {
            return Ok(out);
        }
    }
    Err(format!("history of {sha}: 3000 commits or more"))
}

/// Lần đẩy lên `main` từ `since` mà không phải merge PR (theo lịch sử hoạt động GitHub ghi,
/// thời điểm do GitHub đặt, người đẩy không sửa được): force push thì báo; commit được đẩy
/// mà chạm gốc tin cậy thì báo.
fn pushes(api: &dyn Api, repo: &str, main: &str, since: &str) -> Result<Vec<String>, String> {
    let cfg = trust_config(api, repo, main)?;
    let history = api.get_all(&format!(
        "repos/{repo}/activity?ref=refs/heads/{main}&per_page=100"
    ))?;
    // Lịch sử GitHub giữ có hạn: phải có một lần trước mốc, hay lần cũ nhất là tạo nhánh;
    // không thì phần đầu từ mốc có thể đã bị cắt, mà lệnh lại báo xanh.
    let day = |a: &Value| s(a, "timestamp").get(..10).unwrap_or("").to_string();
    let reaches = history.iter().any(|a| day(a).as_str() < since)
        || history
            .iter()
            .min_by_key(|a| s(a, "timestamp").to_string())
            .is_some_and(|a| s(a, "activity_type") == "branch_creation");
    if !reaches {
        return Err(format!(
            "activity history of {main} does not reach {since}: it may have been cut"
        ));
    }
    let mut out = Vec::new();
    for a in history {
        let (kind, when) = (s(&a, "activity_type"), s(&a, "timestamp"));
        if when.len() < 10 {
            return Err(format!("activity {kind} without a timestamp"));
        }
        if when.get(..10).unwrap_or(when) < since
            || matches!(kind, "pr_merge" | "merge_queue_merge")
        {
            continue;
        }
        let who = a.get("actor").map(|x| s(x, "login")).unwrap_or("");
        let (before, after) = (s(&a, "before"), s(&a, "after"));
        if kind != "push" {
            out.push(format!(
                "{kind} on {main} by @{who} at {when}: {before}..{after}"
            ));
            if kind != "force_push" {
                continue;
            }
        }
        // Force push mà commit trước đã mất: so sánh không làm được; lần ấy đã được báo ở
        // trên, nên báo thêm là không đọc được commit, thay vì lỗi mãi cho mọi lần quét.
        let shas = match pushed_commits(api, repo, before, after) {
            Err(e) if kind == "force_push" && e.contains("HTTP 404") => {
                match api.get(&format!("repos/{repo}/commits/{before}")) {
                    // Commit trước đã mất: không so được, chỉ báo lần ấy.
                    Err(e) if e.contains("HTTP 404") => {
                        out.push(format!(
                            "force_push on {main} at {when}: commits not readable ({before} is gone)"
                        ));
                        continue;
                    }
                    Err(e) => return Err(e),
                    // Commit trước còn mà không có tổ tiên chung: mọi commit của `after` là mới.
                    Ok(_) => history_of(api, repo, after)?,
                }
            }
            r => r?,
        };
        for sha in shas {
            let touched: Vec<String> = commit_files(api, repo, &sha)?
                .into_iter()
                .filter(|p| in_trust_root(&cfg, p))
                .collect();
            if !touched.is_empty() {
                out.push(format!(
                    "commit {sha}: pushed to {main} without a pull request by @{who} at {when}, touches {}",
                    touched.join(", ")
                ));
            }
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
    lines.extend(pushes(api, repo, main, since)?);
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
            RUNS,
            format!(
                r#"{{"workflow_runs":[{}]}}"#,
                run_json(1, "h1", "pull_request_target", APPROVAL_WORKFLOW, "success")
            ),
        );
        // Lịch sử đẩy lên `main`: merge PR (bỏ qua), đẩy thẳng c2 (đổi `acf.toml`) và c3
        // (đổi `src/`), force push đưa c5 (đổi `.github/`), và một lần đẩy trước mốc.
        put(
            "repos/u/r/activity?ref=refs/heads/main&per_page=100",
            r#"[{"activity_type":"pr_merge","timestamp":"2026-12-16T02:00:00Z","before":"a0","after":"a1","actor":{"login":"bot"}},
                {"activity_type":"push","timestamp":"2026-12-15T03:00:00Z","before":"a1","after":"a2","actor":{"login":"bot"}},
                {"activity_type":"force_push","timestamp":"2026-12-15T04:00:00Z","before":"a2","after":"a3","actor":{"login":"bot"}},
                {"activity_type":"push","timestamp":"2026-12-14T23:59:59Z","before":"z0","after":"z1","actor":{"login":"bot"}}]"#
                .into(),
        );
        put(
            "repos/u/r/compare/a1...a2?per_page=100&page=1",
            r#"{"total_commits":2,"commits":[{"sha":"c2"},{"sha":"c3"}]}"#.into(),
        );
        put(
            "repos/u/r/compare/a2...a3?per_page=100&page=1",
            r#"{"total_commits":1,"commits":[{"sha":"c5"}]}"#.into(),
        );
        for (c, f) in [
            ("c2", "acf.toml"),
            ("c3", "src/b.rs"),
            ("c5", ".github/w.yml"),
        ] {
            put(
                &format!("repos/u/r/commits/{c}?per_page=100&page=1"),
                format!(r#"{{"files":[{{"filename":"{f}"}}]}}"#),
            );
        }
        Fake(m)
    }

    const RUNS: &str = "repos/u/r/actions/workflows/acf-approval.yml/runs?event=pull_request_target&created=%3E%3D2026-12-15&per_page=100&page=1";

    #[test]
    fn sr70_quet_sau_merge() {
        let (text, n) = audit(&repo(), "u/r", "2026-12-15").unwrap();
        for line in [
            "PR #4: red — 1 file(s) need the owner; no approval by @o on h4\n",
            "PR #4: no green run of .github/workflows/acf-approval.yml on h4\n",
            "commit c2: pushed to main without a pull request by @bot at 2026-12-15T03:00:00Z, touches acf.toml\n",
            "force_push on main by @bot at 2026-12-15T04:00:00Z: a2..a3\n",
            "commit c5: pushed to main without a pull request by @bot at 2026-12-15T04:00:00Z, touches .github/w.yml\n",
        ] {
            assert!(text.contains(line), "{line}\n{text}");
        }
        assert_eq!(n, 5, "{text}");
        assert!(!text.contains("PR #1") && !text.contains("PR #2") && !text.contains("PR #3"));
        // Tệp trong `locked_files` của nhánh chính cũng là gốc tin cậy.
        let mut f = repo();
        f.0.insert(
            "repos/u/r/contents/acf.toml?ref=main".into(),
            format!(
                r#"{{"encoding":"base64","content":"{}"}}"#,
                b64("locked_files = [\"src/b.rs\"]\n")
            ),
        );
        let (locked, _) = audit(&f, "u/r", "2026-12-15").unwrap();
        assert!(
            locked.contains("commit c3: pushed to main") && locked.contains("touches src/b.rs"),
            "{locked}"
        );
        // Số tệp API liệt kê nhiều hơn `changed_files`: lỗi.
        let mut f = repo();
        f.0.insert(
            "repos/u/r/pulls/1".into(),
            r#"{"head":{"sha":"h1"},"base":{"sha":"b"},"changed_files":0}"#.into(),
        );
        assert!(audit(&f, "u/r", "2026-12-15")
            .unwrap_err()
            .contains("changes 0 files"));
        // PR 1 chỉ đổi `src/`: không cần đọc lượt duyệt.
        let mut f = repo();
        f.0.remove("repos/u/r/pulls/1/reviews?per_page=100&page=1");
        f.0.remove("repos/u/r/compare/b...h1");
        assert_eq!(audit(&f, "u/r", "2026-12-15").unwrap().1, 5);
        // Merge PR không xét ở đây; đổi `src/` không báo; lần đẩy trước mốc không xét.
        assert!(!text.contains("a0..a1") && !text.contains("c3") && !text.contains("z1"));
        assert!(text.ends_with("audit: red — 5 finding(s) on main since 2026-12-15\n"));
        assert!(audit(&repo(), "u/r", "15/12/2026").is_err());
        // Mốc là ngày 16: PR 4 (merge ngày 15) không còn trong lần quét.
        let late = merged_prs(&repo(), "u/r", "main", "2026-12-16").unwrap();
        assert!(!late.iter().any(|l| l.contains("PR #4")), "{late:?}");
        // Chưa có workflow SR-69 (404): mọi PR merge đều thiếu check.
        let mut f = repo();
        f.0.remove(RUNS);
        let (text, _) = audit(&f, "u/r", "2026-12-15").unwrap();
        assert!(text.contains("PR #1: no green run"), "{text}");
        // Lần chạy xanh của PR 1 nằm ở trang 2 của danh sách lần chạy.
        let mut f = repo();
        let green = f.0[RUNS].clone();
        let filler: Vec<String> = (0..100)
            .map(|_| run_json(9, "x", "pull_request_target", APPROVAL_WORKFLOW, "failure"))
            .collect();
        f.0.insert(
            RUNS.into(),
            format!(r#"{{"workflow_runs":[{}]}}"#, filler.join(",")),
        );
        f.0.insert(RUNS.replace("&page=1", "&page=2"), green);
        assert_eq!(audit(&f, "u/r", "2026-12-15").unwrap().1, 5);
    }

    #[test]
    fn sr70_khong_bo_sot() {
        // Lỗi API khác 404: lỗi, không xanh.
        for path in [RUNS, "repos/u/r/commits/c3?per_page=100&page=1"] {
            let mut f = repo();
            f.0.insert(path.into(), "ERR:gh api: (HTTP 500)".into());
            assert!(audit(&f, "u/r", "2026-12-15").is_err(), "{path}");
        }
        // Commit 101 tệp, `acf.toml` ở trang 2: vẫn thấy.
        let mut f = repo();
        let many: Vec<String> = (0..100)
            .map(|i| format!(r#"{{"filename":"src/{i}.rs"}}"#))
            .collect();
        f.0.insert(
            "repos/u/r/commits/c3?per_page=100&page=1".into(),
            format!(r#"{{"files":[{}]}}"#, many.join(",")),
        );
        f.0.insert(
            "repos/u/r/commits/c3?per_page=100&page=2".into(),
            r#"{"files":[{"filename":"src/x.rs","previous_filename":"acf.toml"}]}"#.into(),
        );
        let (text, _) = audit(&f, "u/r", "2026-12-15").unwrap();
        assert!(
            text.contains("commit c3: pushed to main") && text.contains("touches acf.toml"),
            "{text}"
        );
        // Commit 3000 tệp trở lên: có thể đã thiếu, lỗi.
        let mut f = repo();
        for page in 1..=30 {
            f.0.insert(
                format!("repos/u/r/commits/c3?per_page=100&page={page}"),
                format!(r#"{{"files":[{}]}}"#, many.join(",")),
            );
        }
        assert!(audit(&f, "u/r", "2026-12-15")
            .unwrap_err()
            .contains("3000 files"));
        // Lần đẩy nhiều commit (kể cả merge commit), trang 2 của compare; số khác total: lỗi.
        let mut f = repo();
        let cs: Vec<String> = (0..100).map(|_| r#"{"sha":"c3"}"#.to_string()).collect();
        f.0.insert(
            "repos/u/r/compare/a1...a2?per_page=100&page=1".into(),
            format!(r#"{{"total_commits":101,"commits":[{}]}}"#, cs.join(",")),
        );
        f.0.insert(
            "repos/u/r/compare/a1...a2?per_page=100&page=2".into(),
            r#"{"total_commits":101,"commits":[{"sha":"c2"}]}"#.into(),
        );
        assert!(audit(&f, "u/r", "2026-12-15")
            .unwrap()
            .0
            .contains("commit c2: pushed"));
        f.0.insert(
            "repos/u/r/compare/a1...a2?per_page=100&page=2".into(),
            r#"{"total_commits":102,"commits":[{"sha":"c2"}]}"#.into(),
        );
        assert!(audit(&f, "u/r", "2026-12-15")
            .unwrap_err()
            .contains("102 commits, read 101"));

        f.0.insert(
            "repos/u/r/compare/a1...a2?per_page=100&page=2".into(),
            r#"{"total_commits":100,"commits":[{"sha":"c2"}]}"#.into(),
        );
        assert!(audit(&f, "u/r", "2026-12-15").is_err()); // Tạo hay xoá nhánh chính: báo, không đọc commit.
        let mut f = repo();
        f.0.insert(
            "repos/u/r/activity?ref=refs/heads/main&per_page=100".into(),
            r#"[{"activity_type":"branch_deletion","timestamp":"2026-12-15T05:00:00Z","before":"a3","after":"0","actor":{"login":"bot"}},
                {"activity_type":"branch_creation","timestamp":"2026-12-15T01:00:00Z","before":"0","after":"a0","actor":{"login":"o"}}]"#.into(),
        );
        let (text, _) = audit(&f, "u/r", "2026-12-15").unwrap();
        assert!(text.contains("branch_deletion on main by @bot"), "{text}");
    }

    #[test]
    fn sr70_lich_su_du_dai() {
        let path = "repos/u/r/activity?ref=refs/heads/main&per_page=100";
        let act = |kind: &str, ts: &str, before: &str, after: &str| {
            format!(
                r#"{{"activity_type":"{kind}","timestamp":"{ts}","before":"{before}","after":"{after}","actor":{{"login":"bot"}}}}"#
            )
        };
        // Lịch sử chỉ từ sau mốc, lần cũ nhất không phải tạo nhánh: có thể đã bị cắt.
        let mut f = repo();
        f.0.insert(
            path.into(),
            format!("[{}]", act("pr_merge", "2026-12-16T00:00:00Z", "a", "b")),
        );
        assert!(audit(&f, "u/r", "2026-12-15")
            .unwrap_err()
            .contains("does not reach 2026-12-15"));
        // Lần sớm nhất đúng ngày mốc chưa phải "trước mốc".
        f.0.insert(
            path.into(),
            format!("[{}]", act("pr_merge", "2026-12-15T00:00:00Z", "a", "b")),
        );
        assert!(audit(&f, "u/r", "2026-12-15").is_err());
        f.0.insert(path.into(), "[]".into());
        assert!(audit(&f, "u/r", "2026-12-15").is_err());
        // Lần cũ nhất là tạo nhánh (sau mốc): đủ, dù đứng giữa danh sách.
        f.0.insert(
            path.into(),
            format!(
                "[{},{}]",
                act("branch_creation", "2026-12-15T01:00:00Z", "0", "a0"),
                act("pr_merge", "2026-12-16T00:00:00Z", "a0", "a1")
            ),
        );
        // Hai dòng của PR 4 và chính lần tạo nhánh.
        let (text, n) = audit(&f, "u/r", "2026-12-15").unwrap();
        assert_eq!(n, 3, "{text}");
        assert!(text.contains("branch_creation on main"), "{text}");
    }

    #[test]
    fn sr70_force_push() {
        let path = "repos/u/r/activity?ref=refs/heads/main&per_page=100";
        let act = |kind: &str, ts: &str, before: &str, after: &str| {
            format!(
                r#"{{"activity_type":"{kind}","timestamp":"{ts}","before":"{before}","after":"{after}","actor":{{"login":"bot"}}}}"#
            )
        };
        let mut f = repo();
        // Force push mà commit trước đã mất: báo, không lỗi mãi.
        f.0.insert(
            path.into(),
            format!(
                "[{},{}]",
                act("force_push", "2026-12-15T02:00:00Z", "gone", "a9"),
                act("pr_merge", "2026-12-14T00:00:00Z", "x", "y")
            ),
        );
        let (text, _) = audit(&f, "u/r", "2026-12-15").unwrap();
        assert!(
            text.contains(
                "force_push on main at 2026-12-15T02:00:00Z: commits not readable (gone is gone)"
            ),
            "{text}"
        );
        // Force push không có tổ tiên chung mà commit trước vẫn còn: xét mọi commit của
        // `after` (lịch sử mới), không báo "đã mất".
        f.0.insert(
            path.into(),
            format!(
                "[{},{}]",
                act("force_push", "2026-12-15T02:00:00Z", "a2", "a9"),
                act("pr_merge", "2026-12-14T00:00:00Z", "x", "y")
            ),
        );
        f.0.insert("repos/u/r/commits/a2".into(), "{}".into());
        f.0.insert(
            "repos/u/r/commits?sha=a9&per_page=100&page=1".into(),
            r#"[{"sha":"c2"},{"sha":"c3"}]"#.into(),
        );
        let (text, _) = audit(&f, "u/r", "2026-12-15").unwrap();
        assert!(!text.contains("is gone"), "{text}");
        assert!(
            text.contains("commit c2: pushed to main") && !text.contains("commit c3"),
            "{text}"
        );
        // Lịch sử mới hơn 100 commit: đọc cả trang 2.
        let hundred: Vec<String> = (0..100).map(|_| r#"{"sha":"c3"}"#.to_string()).collect();
        f.0.insert(
            "repos/u/r/commits?sha=a9&per_page=100&page=1".into(),
            format!("[{}]", hundred.join(",")),
        );
        f.0.insert(
            "repos/u/r/commits?sha=a9&per_page=100&page=2".into(),
            r#"[{"sha":"c2"}]"#.into(),
        );
        assert!(audit(&f, "u/r", "2026-12-15")
            .unwrap()
            .0
            .contains("commit c2: pushed"));
        // Đọc commit trước lỗi khác 404: lỗi.
        f.0.insert(
            "repos/u/r/commits/a2".into(),
            "ERR:gh api: (HTTP 500)".into(),
        );
        assert!(audit(&f, "u/r", "2026-12-15").is_err());
        // Lần hoạt động không có thời điểm: lỗi.
        f.0.insert(
            path.into(),
            r#"[{"activity_type":"push","before":"a","after":"b","actor":{"login":"bot"}}]"#.into(),
        );
        assert!(audit(&f, "u/r", "2026-12-15")
            .unwrap_err()
            .contains("without a timestamp"));
        // Thời điểm chỉ có ngày (10 ký tự): đọc được.
        f.0.insert(
            path.into(),
            r#"[{"activity_type":"branch_creation","timestamp":"2026-12-14","before":"0","after":"a","actor":{"login":"o"}}]"#.into(),
        );
        assert!(audit(&f, "u/r", "2026-12-15").is_ok());
        // Lần đẩy thường mà so sánh 404: vẫn lỗi.
        f.0.insert(
            path.into(),
            format!(
                "[{},{}]",
                act("push", "2026-12-15T02:00:00Z", "gone", "a9"),
                act("pr_merge", "2026-12-14T00:00:00Z", "x", "y")
            ),
        );
        assert!(audit(&f, "u/r", "2026-12-15").is_err());
    }
}
