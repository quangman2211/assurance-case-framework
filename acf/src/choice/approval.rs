//! SR-69 (C-153, C-154): `acf guard approval <owner>/<repo> <PR>` xếp từng tệp gốc tin
//! cậy mà PR đổi thành "không đổi hành vi phép kiểm" hay "cần chủ dự án", rồi đỏ khi có
//! tệp cần chủ dự án mà chưa có lượt duyệt của chủ dự án trên head của PR. Máy xếp, agent
//! không tự khai; dạng nào máy không nhận ra chắc thì là cần chủ dự án.
//!
//! Mọi dữ liệu đọc qua API (`gh api`), không đọc cây làm việc: workflow chạy ở sự kiện
//! `pull_request_target`, không checkout code của PR.

use crate::config::Config;
use crate::json::{self, Value};
use std::process::Command;

// Cách đọc CODEOWNERS dùng chung với `guard` (tệp khoá), để hai bên hiểu mẫu như nhau.
use crate::choice::who::codeowners;

/// Gốc tin cậy chung với `guard` (SR-2): sửa bộ check giữ R-2 cũng cần chủ dự án.
const TRUST_ROOTS: &[&str] = &["acf.toml", ".github/", "acf/guard/"];

/// Repo ACF: Action gọi trong `uses:` và nơi kiểm tag, nhánh chính.
pub const ACF_REPO: &str = "quangman2211/assurance-case-framework";

/// Cách xếp một tệp.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Neutral(String),
    Owner(String),
    /// Chỉ đổi ghim Action ACF: còn phải hỏi API về tag và nhánh chính.
    Pins(Vec<(Pin, Pin)>),
}

/// Một chỗ ghim Action ACF: `@<SHA> # vX.Y.Z` hay `@vX.Y.Z`.
#[derive(Debug, Clone, PartialEq)]
pub struct Pin {
    pub sha: Option<String>,
    pub tag: String,
}

/// Đọc qua API GitHub.
pub trait Api {
    fn get(&self, path: &str) -> Result<Value, String>;

    /// Mọi phần tử của một danh sách phân trang bằng con trỏ (header `Link`).
    fn get_all(&self, path: &str) -> Result<Vec<Value>, String> {
        match self.get(path)? {
            Value::Arr(a) => Ok(a),
            _ => Err(format!("{path}: not a list")),
        }
    }
}

/// `gh api`, với `GH_TOKEN` của workflow.
pub struct Gh;

impl Api for Gh {
    fn get(&self, path: &str) -> Result<Value, String> {
        let out = Command::new("gh")
            .args(["api", "-H", "Accept: application/vnd.github+json", path])
            .output()
            .map_err(|e| format!("gh api {path}: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "gh api {path}: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        json::parse(&String::from_utf8_lossy(&out.stdout))
    }

    fn get_all(&self, path: &str) -> Result<Vec<Value>, String> {
        let out = Command::new("gh")
            .args([
                "api",
                "--paginate",
                "--slurp",
                "-H",
                "Accept: application/vnd.github+json",
                path,
            ])
            .output()
            .map_err(|e| format!("gh api {path}: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "gh api {path}: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        match json::parse(&String::from_utf8_lossy(&out.stdout))? {
            Value::Arr(pages) => {
                let mut out = Vec::new();
                for p in pages {
                    match p {
                        Value::Arr(a) => out.extend(a),
                        _ => return Err(format!("{path}: a page is not a list")),
                    }
                }
                Ok(out)
            }
            _ => Err(format!("{path}: not a list")),
        }
    }
}

/// Tệp thuộc gốc tin cậy (SR-2): `acf.toml`, `.github/`, `acf/guard/`, tệp CODEOWNERS,
/// `locked_files`.
pub fn in_trust_root(cfg: &Config, path: &str) -> bool {
    TRUST_ROOTS
        .iter()
        .any(|r| path == *r || (r.ends_with('/') && path.starts_with(r)))
        || path == "CODEOWNERS"
        || path == "docs/CODEOWNERS"
        || cfg.locked_files.iter().any(|l| {
            let l = l.trim_start_matches('/');
            path == l || (l.ends_with('/') && path.starts_with(l))
        })
}

/// Xếp một tệp theo trạng thái PR (`added`, `modified`, …) và hai bản.
pub fn classify(path: &str, status: &str, before: &str, after: &str) -> Verdict {
    if status != "modified" {
        return Verdict::Owner(format!("file {status}"));
    }
    if before == after {
        return Verdict::Owner("mode or other change with the same text".into());
    }
    if path == "acf.toml" {
        return toml_verdict(before, after);
    }
    if path == "acf/Cargo.toml" && only_package_version(before, after) {
        return Verdict::Neutral("only the version of [package] changed".into());
    }
    if path.starts_with(".github/workflows/") {
        if let Some(p) = pin_changes(before, after) {
            return Verdict::Pins(p);
        }
    }
    Verdict::Owner("change that may make a check run differently".into())
}

/// `acf.toml`: trung tính khi chỉ thêm đường dẫn vào `locked_files`.
fn toml_verdict(before: &str, after: &str) -> Verdict {
    let (Ok(b), Ok(a)) = (crate::config::parse(before), crate::config::parse(after)) else {
        return Verdict::Owner("acf.toml does not parse".into());
    };
    let added = a.locked_files.len() > b.locked_files.len()
        && b.locked_files.iter().all(|l| a.locked_files.contains(l));
    let rest_same = Config {
        locked_files: b.locked_files.clone(),
        ..a
    } == b;
    if added && rest_same {
        Verdict::Neutral("only paths added to locked_files".into())
    } else {
        Verdict::Owner("acf.toml changed beyond adding to locked_files".into())
    }
}

/// Mỗi dòng khác nhau đều là khoá `version` trong bảng `[package]`, số dòng giữ nguyên.
fn only_package_version(before: &str, after: &str) -> bool {
    let (b, a): (Vec<&str>, Vec<&str>) = (before.lines().collect(), after.lines().collect());
    if b.len() != a.len() {
        return false;
    }
    let mut table = "";
    let mut changed = 0;
    for (x, y) in b.iter().zip(&a) {
        if x.trim_start().starts_with('[') {
            if x != y {
                return false;
            }
            table = x.trim();
        }
        if x != y {
            let key = |l: &str| l.split('=').next().unwrap_or("").trim().to_string();
            if table != "[package]" || key(x) != "version" || key(y) != "version" {
                return false;
            }
            changed += 1;
        }
    }
    changed > 0
}

/// Đọc một dòng `uses: quangman2211/assurance-case-framework@…`.
pub fn pin(line: &str) -> Option<Pin> {
    let rest = line.trim().trim_start_matches("- ").trim();
    let rest = rest.strip_prefix("uses:")?.trim();
    let rest = rest.strip_prefix(ACF_REPO)?.strip_prefix('@')?;
    let (r, comment) = match rest.split_once('#') {
        Some((r, c)) => (r.trim(), Some(c.trim())),
        None => (rest.trim(), None),
    };
    if version(r).is_some() && comment.is_none() {
        return Some(Pin {
            sha: None,
            tag: r.into(),
        });
    }
    let sha = r.len() == 40
        && r.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_uppercase());
    let tag = comment.filter(|c| version(c).is_some())?;
    sha.then(|| Pin {
        sha: Some(r.into()),
        tag: tag.into(),
    })
}

/// `vX.Y.Z` thành ba số.
pub fn version(tag: &str) -> Option<(u64, u64, u64)> {
    let mut it = tag
        .strip_prefix('v')?
        .split('.')
        .map(|p| p.parse::<u64>().ok());
    let v = (it.next()??, it.next()??, it.next()??);
    it.next().is_none().then_some(v)
}

/// Mọi dòng khác nhau đều là dòng ghim Action ACF (số dòng giữ nguyên).
fn pin_changes(before: &str, after: &str) -> Option<Vec<(Pin, Pin)>> {
    let (b, a): (Vec<&str>, Vec<&str>) = (before.lines().collect(), after.lines().collect());
    if b.len() != a.len() {
        return None;
    }
    let mut out = Vec::new();
    for (x, y) in b.iter().zip(&a) {
        if x != y {
            // Phần trước `uses:` (thụt lề, `- `) giữ nguyên: chỉ đổi chỗ ghim.
            let head = |l: &str| l.split("uses:").next().map(String::from);
            if head(x) != head(y) {
                return None;
            }
            out.push((pin(x)?, pin(y)?));
        }
    }
    (!out.is_empty()).then_some(out)
}

/// Commit mà tag của repo ACF trỏ tới (tag annotated đổi về commit).
fn tag_commit(api: &dyn Api, tag: &str) -> Result<String, String> {
    let r = api.get(&format!("repos/{ACF_REPO}/git/ref/tags/{tag}"))?;
    let obj = r.get("object").ok_or("no object")?;
    let sha = obj.get("sha").and_then(Value::as_str).ok_or("no sha")?;
    if obj.get("type").and_then(Value::as_str) == Some("tag") {
        let t = api.get(&format!("repos/{ACF_REPO}/git/tags/{sha}"))?;
        let c = t.get("object").and_then(|o| o.get("sha"));
        return c
            .and_then(Value::as_str)
            .map(String::from)
            .ok_or("no sha".into());
    }
    Ok(sha.into())
}

/// Commit nằm trên nhánh chính của repo ACF.
fn on_main(api: &dyn Api, sha: &str) -> Result<bool, String> {
    let repo = api.get(&format!("repos/{ACF_REPO}"))?;
    let main = repo
        .get("default_branch")
        .and_then(Value::as_str)
        .ok_or("no default branch")?;
    let c = api.get(&format!("repos/{ACF_REPO}/compare/{main}...{sha}"))?;
    let status = c.get("status").and_then(Value::as_str);
    Ok(matches!(status, Some("behind" | "identical")))
}

/// Một đổi ghim là trung tính? `Ok(Err(lý do))` khi không.
pub fn pin_ok(api: &dyn Api, old: &Pin, new: &Pin) -> Result<Result<(), String>, String> {
    let Some(sha) = &new.sha else {
        return Ok(Err("pinned by tag, which can move after review".into()));
    };
    let (Some(vo), Some(vn)) = (version(&old.tag), version(&new.tag)) else {
        return Ok(Err("bad tag".into()));
    };
    let first = old.sha.is_none();
    if (first && vn != vo) || (!first && vn <= vo) {
        return Ok(Err(format!("{} to {} is not an upgrade", old.tag, new.tag)));
    }
    if tag_commit(api, &new.tag)? != *sha {
        return Ok(Err(format!("{} is not commit {sha}", new.tag)));
    }
    if let Some(o) = &old.sha {
        if tag_commit(api, &old.tag)? != *o {
            return Ok(Err(format!("{} is not commit {o}", old.tag)));
        }
    }
    if !on_main(api, sha)? {
        return Ok(Err(format!(
            "{sha} is not on the main branch of {ACF_REPO}"
        )));
    }
    Ok(Ok(()))
}

/// Chủ dự án đã duyệt đúng head: lượt duyệt cuối (bỏ qua lời bình) của chủ dự án trên
/// `head` là `APPROVED`.
pub fn approved(reviews: &Value, owner: &str, head: &str) -> bool {
    let Value::Arr(list) = reviews else {
        return false;
    };
    let field = |r: &Value, k: &str| r.get(k).and_then(Value::as_str).map(String::from);
    let mut last = None;
    for r in list {
        let login = r
            .get("user")
            .and_then(|u| u.get("login"))
            .and_then(Value::as_str);
        let state = field(r, "state").unwrap_or_default();
        if login.is_some_and(|l| l.eq_ignore_ascii_case(owner))
            && field(r, "commit_id").as_deref() == Some(head)
            && state != "COMMENTED"
        {
            last = Some(state);
        }
    }
    last.as_deref() == Some("APPROVED")
}

/// Tài khoản giữ `acf.toml` trong CODEOWNERS theo luật "dòng khớp cuối thắng" của GitHub
/// (đọc mẫu như `guard`). Lỗi khi một mẫu đứng sau mà máy không hiểu chắc (có thể khớp
/// `acf.toml`), khi không dòng nào khớp, hay khi dòng khớp không có đúng một tài khoản.
pub fn owner_of(codeowners: &str) -> Result<String, String> {
    for r in codeowners::parse(codeowners).iter().rev() {
        if !codeowners::supported(&r.pattern) {
            return Err(format!(
                "CODEOWNERS line {}: pattern `{}` not understood",
                r.line, r.pattern
            ));
        }
        if codeowners::matches(&r.pattern, "acf.toml") {
            return match r.owners.as_slice() {
                [o] if o.starts_with('@') && !o.contains('/') => Ok(o[1..].to_string()),
                _ => Err(format!(
                    "CODEOWNERS line {}: acf.toml needs exactly one owner account",
                    r.line
                )),
            };
        }
    }
    Err("no owner for acf.toml in CODEOWNERS".into())
}

/// Giải mã base64 của API nội dung tệp.
pub fn base64(s: &str) -> Option<String> {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bits = 0u32;
    let mut n = 0;
    let mut out = Vec::new();
    for c in s.bytes().filter(|c| !c.is_ascii_whitespace()) {
        if c == b'=' {
            break;
        }
        bits = (bits << 6) + A.iter().position(|x| *x == c)? as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
            bits &= (1 << n) - 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Mọi phần tử của một danh sách API có trang (100 mỗi trang).
pub(crate) fn list(api: &dyn Api, path: &str) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for page in 1.. {
        let sep = if path.contains('?') { '&' } else { '?' };
        let Value::Arr(items) = api.get(&format!("{path}{sep}per_page=100&page={page}"))? else {
            return Err(format!("{path}: not a list"));
        };
        let n = items.len();
        out.extend(items);
        if n < 100 {
            break;
        }
    }
    Ok(out)
}

/// Nội dung một tệp ở một ref; `None` khi tệp không có (HTTP 404).
pub(crate) fn content(
    api: &dyn Api,
    repo: &str,
    path: &str,
    r: &str,
) -> Result<Option<String>, String> {
    match api.get(&format!("repos/{repo}/contents/{}?ref={r}", url_path(path))) {
        Ok(v) => {
            if v.get("encoding").and_then(Value::as_str) != Some("base64") {
                return Err(format!("{path} at {r}: {}, so its content cannot be read through the contents API; this check cannot sort the change (exit 2)", unreadable(&v)));
            }
            let b = v.get("content").and_then(Value::as_str).unwrap_or("");
            base64(b).map(Some).ok_or(format!("{path}: not text"))
        }
        Err(e) if e.contains("HTTP 404") => Ok(None),
        Err(e) => Err(e),
    }
}

/// Repo chưa có `acf.toml` ở nhánh mặc định: SR-69 không biết tệp khoá nào, nên mọi PR
/// đều dừng (mã 2). Lời báo chỉ cách tạo.
pub(crate) fn no_toml(main: &str) -> String {
    format!("no acf.toml on {main}: SR-69 reads its locked_files; add acf.toml to {main} (`acf init` writes one) and run this check again")
}

/// Vì sao API nội dung không trả chữ của một đường dẫn: thư mục (mảng), symlink hay
/// submodule (`type`), hay tệp quá 1 MB (`encoding` là `none`).
fn unreadable(v: &Value) -> String {
    if matches!(v, Value::Arr(_)) {
        return "is a directory".into();
    }
    match v.get("type").and_then(Value::as_str) {
        Some(t @ ("symlink" | "submodule")) => format!("is a {t}"),
        _ => match (v.get("encoding").and_then(Value::as_str), v.get("size")) {
            (Some("none"), Some(Value::Num(n))) => {
                format!("is too large for the contents API ({n} bytes)")
            }
            _ => "content not given as base64".into(),
        },
    }
}

/// Mã hoá đường dẫn cho URL, giữ `/`.
fn url_path(path: &str) -> String {
    path.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Xếp một tệp của PR, hỏi API khi là đổi ghim Action ACF.
fn verdict(api: &dyn Api, repo: &str, f: &Value, refs: (&str, &str)) -> Result<Verdict, String> {
    let s = |k: &str| f.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let (path, status) = (s("filename"), s("status"));
    let v = if status == "modified" {
        match (
            content(api, repo, &path, refs.0)?,
            content(api, repo, &path, refs.1)?,
        ) {
            (Some(b), Some(a)) => classify(&path, &status, &b, &a),
            _ => Verdict::Owner("content not readable as text".into()),
        }
    } else {
        classify(&path, &status, "", "")
    };
    let Verdict::Pins(pins) = v else { return Ok(v) };
    for (old, new) in &pins {
        if let Err(why) = pin_ok(api, old, new)? {
            return Ok(Verdict::Owner(why));
        }
    }
    Ok(Verdict::Neutral("only the ACF Action pin upgraded".into()))
}

/// Những gì đọc ở PR và nhánh mặc định trước khi xếp tệp.
struct Pr {
    head: String,
    merge_base: String,
    cfg: Config,
    owner: Result<String, String>,
    changed_files: usize,
}

/// Đọc PR; `expect` là head SHA mà workflow thấy, khác thì lỗi (PR đã đổi giữa chừng).
fn load(api: &dyn Api, repo: &str, pr: &str, expect: Option<&str>) -> Result<Pr, String> {
    let p = api.get(&format!("repos/{repo}/pulls/{pr}"))?;
    let sha = |k: &str| {
        let v = p.get(k).and_then(|x| x.get("sha")).and_then(Value::as_str);
        v.map(String::from)
            .ok_or(format!("pull request has no {k} sha"))
    };
    let (head, base) = (sha("head")?, sha("base")?);
    if expect.is_some_and(|e| e != head) {
        return Err(format!("head is {head}, not {}", expect.unwrap_or("")));
    }
    let changed_files = match p.get("changed_files") {
        Some(Value::Num(n)) => *n as usize,
        _ => return Err("pull request has no changed_files".into()),
    };
    let cmp = api.get(&format!("repos/{repo}/compare/{base}...{head}"))?;
    let mb = cmp.get("merge_base_commit").and_then(|c| c.get("sha"));
    let merge_base = mb
        .and_then(Value::as_str)
        .ok_or("no merge base")?
        .to_string();
    let r = api.get(&format!("repos/{repo}"))?;
    let main = r
        .get("default_branch")
        .and_then(Value::as_str)
        .ok_or("no default branch")?;
    let main = main.to_string();
    let toml = content(api, repo, "acf.toml", &main)?.ok_or(no_toml(&main))?;
    let cfg = crate::config::parse(&toml).map_err(|(l, m)| format!("acf.toml:{l}: {m}"))?;
    let mut owner = Err(format!("no CODEOWNERS on {main}"));
    for c in [".github/CODEOWNERS", "CODEOWNERS", "docs/CODEOWNERS"] {
        if let Some(t) = content(api, repo, c, &main)? {
            owner = owner_of(&t);
            break;
        }
    }
    Ok(Pr {
        head,
        merge_base,
        cfg,
        owner,
        changed_files,
    })
}

/// Chạy cho PR `pr` của `repo`: (lời in, xanh).
pub fn run(
    api: &dyn Api,
    repo: &str,
    pr: &str,
    expect: Option<&str>,
) -> Result<(String, bool), String> {
    let p = load(api, repo, pr, expect)?;
    let files = list(api, &format!("repos/{repo}/pulls/{pr}/files"))?;
    // API trả tối đa 3000 tệp: đọc thiếu thì không biết tệp gốc tin cậy nào bị bỏ sót.
    if files.len() != p.changed_files {
        return Err(format!(
            "pull request changes {} files, the API listed {}",
            p.changed_files,
            files.len()
        ));
    }
    let mut text = String::new();
    let mut needs = 0;
    for f in files {
        let name = |k: &str| f.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let (path, prev) = (name("filename"), name("previous_filename"));
        // Đổi tên ra khỏi gốc tin cậy cũng là chạm gốc tin cậy.
        if !in_trust_root(&p.cfg, &path) && (prev.is_empty() || !in_trust_root(&p.cfg, &prev)) {
            continue;
        }
        match verdict(api, repo, &f, (&p.merge_base, &p.head))? {
            Verdict::Neutral(why) => text += &format!("neutral      {path}: {why}\n"),
            Verdict::Owner(why) => {
                needs += 1;
                text += &format!("needs owner  {path}: {why}\n");
            }
            Verdict::Pins(_) => unreachable!("verdict resolves pins"),
        }
    }
    let ok = needs == 0 || {
        let reviews = Value::Arr(list(api, &format!("repos/{repo}/pulls/{pr}/reviews"))?);
        p.owner
            .as_deref()
            .is_ok_and(|o| approved(&reviews, o, &p.head))
    };
    let head = &p.head;
    text += &match (needs, ok, &p.owner) {
        (0, _, _) => "approval: green — no change to the trust root needs the owner\n".into(),
        (n, true, Ok(o)) => {
            format!("approval: green — {n} file(s) need the owner; @{o} approved {head}\n")
        }
        (n, _, Ok(o)) => {
            format!("approval: red — {n} file(s) need the owner; no approval by @{o} on {head}\n")
        }
        (n, _, Err(e)) => format!("approval: red — {n} file(s) need the owner; {e}\n"),
    };
    Ok((text, ok))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// API giả: đường dẫn → JSON; đường dẫn lạ là HTTP 404.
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

    const S7: &str = "7777777777777777777777777777777777777777";
    const S8: &str = "8888888888888888888888888888888888888888";
    const SX: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    /// Repo ACF giả: v0.7.0 tag nhẹ trỏ S7; v0.8.0 tag annotated trỏ S8; SX ngoài nhánh chính.
    fn acf() -> BTreeMap<String, String> {
        let r = format!("repos/{ACF_REPO}");
        let mut m = BTreeMap::new();
        m.insert(r.clone(), r#"{"default_branch":"master"}"#.into());
        m.insert(
            format!("{r}/git/ref/tags/v0.7.0"),
            format!(r#"{{"object":{{"type":"commit","sha":"{S7}"}}}}"#),
        );
        m.insert(
            format!("{r}/git/ref/tags/v0.8.0"),
            r#"{"object":{"type":"tag","sha":"t8"}}"#.into(),
        );
        m.insert(
            format!("{r}/git/tags/t8"),
            format!(r#"{{"object":{{"sha":"{S8}"}}}}"#),
        );
        m.insert(
            format!("{r}/git/ref/tags/v0.9.0"),
            format!(r#"{{"object":{{"type":"commit","sha":"{SX}"}}}}"#),
        );
        for s in [S7, S8] {
            m.insert(
                format!("{r}/compare/master...{s}"),
                r#"{"status":"behind"}"#.into(),
            );
        }
        m.insert(
            format!("{r}/compare/master...{SX}"),
            r#"{"status":"diverged"}"#.into(),
        );
        m
    }

    fn p(sha: Option<&str>, tag: &str) -> Pin {
        Pin {
            sha: sha.map(String::from),
            tag: tag.into(),
        }
    }

    #[test]
    fn sr69_xep_tep() {
        let owner = |v: Verdict| matches!(v, Verdict::Owner(_));
        assert!(owner(classify("acf.toml", "added", "", "")));
        assert!(owner(classify("acf.toml", "removed", "", "")));
        assert!(owner(classify("x", "renamed", "a", "a")));
        assert!(owner(classify("acf.toml", "modified", "a", "a")));
        let t = "locked_files = [\"a\"]\nrequire_trace = true\n";
        let neutral = classify(
            "acf.toml",
            "modified",
            t,
            &t.replace("[\"a\"]", "[\"a\", \"b\"]"),
        );
        assert!(matches!(neutral, Verdict::Neutral(_)), "{neutral:?}");
        assert!(owner(classify(
            "acf.toml",
            "modified",
            t,
            &t.replace("[\"a\"]", "[\"b\", \"c\"]")
        )));
        assert!(owner(classify(
            "acf.toml",
            "modified",
            t,
            &t.replace("[\"a\"]", "[]")
        )));
        assert!(owner(classify(
            "acf.toml",
            "modified",
            t,
            &t.replace("true", "false")
                .replace("[\"a\"]", "[\"a\", \"b\"]")
        )));
        assert!(owner(classify(
            "acf.toml",
            "modified",
            t,
            "locked_files = [\"a\", \"b\"]\nbad"
        )));
        assert!(owner(classify(
            "acf.toml",
            "modified",
            t,
            &format!("# c\n{t}")
        )));
        let c = "[package]\nname = \"acf\"\nversion = \"0.7.0\"\n\n[dependencies]\nx = \"1\"\n";
        assert!(matches!(
            classify(
                "acf/Cargo.toml",
                "modified",
                c,
                &c.replace("0.7.0", "0.8.0")
            ),
            Verdict::Neutral(_)
        ));
        assert!(owner(classify(
            "acf/Cargo.toml",
            "modified",
            c,
            &c.replace("\"1\"", "\"2\"")
        )));
        assert!(owner(classify(
            "acf/Cargo.toml",
            "modified",
            c,
            &c.replace("[dependencies]", "[deps]")
        )));
        // Dòng `version` của `[package]` đổi thành khoá khác: không phải chỉ đổi version.
        assert!(owner(classify(
            "acf/Cargo.toml",
            "modified",
            c,
            &c.replace("version = \"0.7.0\"", "edition = \"0.8.0\"")
        )));
        assert!(owner(classify(
            "acf/Cargo.toml",
            "modified",
            c,
            &format!("{c}y = 1\n")
        )));
        assert!(owner(classify(
            "other/Cargo.toml",
            "modified",
            c,
            &c.replace("0.7.0", "0.8.0")
        )));
        // Khác nhau chỉ ở dòng xuống cuối: không dòng nào đổi, không phải trung tính.
        assert!(owner(classify(
            "acf/Cargo.toml",
            "modified",
            c,
            c.trim_end()
        )));
        let d = "[dependencies]\nversion = \"1\"\n";
        assert!(owner(classify(
            "acf/Cargo.toml",
            "modified",
            d,
            &d.replace('1', "2")
        )));
    }

    #[test]
    fn sr69_xep_workflow() {
        let owner = |v: Verdict| matches!(v, Verdict::Owner(_));
        let w = format!("steps:\n  - uses: {ACF_REPO}@{S7} # v0.7.0\n");
        assert_eq!(
            classify(
                ".github/workflows/acf.yml",
                "modified",
                &w,
                &w.replace(S7, S8).replace("v0.7.0", "v0.8.0")
            ),
            Verdict::Pins(vec![(p(Some(S7), "v0.7.0"), p(Some(S8), "v0.8.0"))])
        );
        assert!(owner(classify(
            ".github/workflows/acf.yml",
            "modified",
            &w,
            &format!("{w}  - run: x\n")
        )));
        assert!(owner(classify(
            ".github/workflows/acf.yml",
            "modified",
            &w,
            &w.replace("  - uses", "    - uses")
        )));
        assert!(owner(classify(
            ".github/CODEOWNERS",
            "modified",
            &w,
            &w.replace(S7, S8)
        )));
        assert!(owner(classify(
            ".github/workflows/acf.yml",
            "modified",
            &w,
            w.trim_end()
        )));
    }

    #[test]
    fn sr69_doc_dong_ghim() {
        assert_eq!(
            pin(&format!("- uses: {ACF_REPO}@v0.7.0")),
            Some(p(None, "v0.7.0"))
        );
        assert_eq!(
            pin(&format!("uses: {ACF_REPO}@{S7}  # v0.7.0")),
            Some(p(Some(S7), "v0.7.0"))
        );
        assert_eq!(pin(&format!("uses: {ACF_REPO}@{S7}")), None);
        assert_eq!(
            pin(&format!(
                "uses: {ACF_REPO}@{} # v0.7.0",
                S7.to_uppercase().replace('7', "A")
            )),
            None
        );
        assert_eq!(
            pin(&format!("uses: {ACF_REPO}@{} # v0.7.0", &S7[1..])),
            None
        );
        assert_eq!(pin(&format!("uses: {ACF_REPO}@v0.7.0 # x")), None);
        assert_eq!(pin(&format!("uses: {ACF_REPO}@{S7} # latest")), None);
        assert_eq!(
            pin(&format!("uses: bot/assurance-case-framework@{S7} # v0.7.0")),
            None
        );
        assert_eq!(pin(&format!("uses: {ACF_REPO}x@v0.7.0")), None);
        assert_eq!(version("v1.2.3"), Some((1, 2, 3)));
        assert_eq!(version("1.2.3"), None);
        assert_eq!(version("v1.2"), None);
        assert_eq!(version("v1.2.3.4"), None);
    }

    #[test]
    fn sr69_ghim_trung_tinh() {
        let api = Fake(acf());
        let ok = |o: Pin, n: Pin| pin_ok(&api, &o, &n).unwrap().is_ok();
        assert!(ok(p(Some(S7), "v0.7.0"), p(Some(S8), "v0.8.0")));
        // Lần đầu chuyển ghim tag sang SHA cùng tag.
        assert!(ok(p(None, "v0.8.0"), p(Some(S8), "v0.8.0")));
        assert!(!ok(p(None, "v0.7.0"), p(Some(S8), "v0.8.0")));
        assert!(!ok(p(None, "v0.7.0"), p(Some(S8), "v0.7.0")));
        // Hạ bản, ghim theo tag, tag không trỏ SHA, tag cũ sai, ngoài nhánh chính.
        assert!(!ok(p(Some(S8), "v0.8.0"), p(Some(S7), "v0.7.0")));
        assert!(!ok(p(Some(S8), "v0.8.0"), p(Some(S8), "v0.8.0")));
        assert!(!ok(p(Some(S7), "v0.7.0"), p(None, "v0.8.0")));
        assert!(!ok(p(Some(S7), "v0.7.0"), p(Some(S7), "v0.8.0")));
        assert!(!ok(p(Some(S8), "v0.7.0"), p(Some(S8), "v0.8.0")));
        assert!(!ok(p(Some(S7), "v0.7.0"), p(Some(SX), "v0.9.0")));
        // Tag không có: lỗi API, không phải trung tính.
        assert!(pin_ok(&api, &p(Some(S7), "v0.7.0"), &p(Some(S8), "v1.0.0")).is_err());
    }

    #[test]
    fn sr69_luot_duyet() {
        let r = |login: &str, state: &str, c: &str| {
            format!(r#"{{"user":{{"login":"{login}"}},"state":"{state}","commit_id":"{c}"}}"#)
        };
        let ok = |items: &[String]| {
            approved(
                &json::parse(&format!("[{}]", items.join(","))).unwrap(),
                "o",
                "h",
            )
        };
        assert!(ok(&[r("o", "APPROVED", "h")]));
        assert!(ok(&[r("o", "APPROVED", "h"), r("o", "COMMENTED", "h")]));
        assert!(!ok(&[r("o", "APPROVED", "old")]));
        assert!(!ok(&[r("bot", "APPROVED", "h")]));
        assert!(!ok(&[
            r("o", "APPROVED", "h"),
            r("o", "CHANGES_REQUESTED", "h")
        ]));
        assert!(ok(&[
            r("o", "CHANGES_REQUESTED", "h"),
            r("o", "APPROVED", "h")
        ]));
        assert!(!ok(&[]));
        assert!(!approved(&Value::Null, "o", "h"));
    }

    #[test]
    fn sr69_chu_du_an_va_base64() {
        assert_eq!(
            owner_of("* @a\n/acf.toml  @o # x\n/.github/ @z\n"),
            Ok("o".into())
        );
        assert_eq!(owner_of("/acf.toml @o\n* @bot\n"), Ok("bot".into()));
        // `*.toml` đứng sau `*` thắng: theo luật khớp cuối của GitHub.
        assert_eq!(owner_of("* @bot\n*.toml @o\n"), Ok("o".into()));
        assert_eq!(owner_of("/acf.toml @o\n/docs/ @bot\n"), Ok("o".into()));
        assert!(owner_of("/acf.toml @org/team\n").is_err());
        assert!(owner_of("/acf.toml @o @bot\n").is_err());
        assert!(owner_of("# /acf.toml @o\n").is_err());
        // Mẫu không hiểu chắc đứng sau: không đoán.
        let e = owner_of("/acf.toml @o\n**/x @bot\n").unwrap_err();
        assert!(e.contains("line 2") && e.contains("not understood"), "{e}");
        assert_eq!(base64("aGVs\nbG8K"), Some("hello\n".into()));
        assert_eq!(base64(&b64("ab")), Some("ab".into()));
        assert_eq!(base64("a!"), None);
        let cfg = Config {
            locked_files: vec!["acf/x.toml".into(), "/acf/g/".into()],
            ..Config::default()
        };
        for path in [
            "acf/guard/main.rs",
            "acf.toml",
            ".github/w.yml",
            "CODEOWNERS",
            "docs/CODEOWNERS",
            "acf/x.toml",
            "acf/g/m.rs",
        ] {
            assert!(in_trust_root(&cfg, path), "{path}");
        }
        for path in ["src/a.rs", "acf/x.tomlx", "acf/gx", "github/x"] {
            assert!(!in_trust_root(&cfg, path), "{path}");
        }
    }

    /// Repo người dùng giả `u/r`, PR 5: head `h`, điểm rẽ `m`.
    fn user_repo(files: &str, reviews: &str, codeowners: bool) -> Fake {
        let mut m = acf();
        let t = "locked_files = [\"a\"]\n";
        let mut put = |k: &str, v: String| {
            m.insert(k.to_string(), v);
        };
        let n = match json::parse(files) {
            Ok(Value::Arr(a)) => a.len(),
            _ => 0,
        };
        put(
            "repos/u/r/pulls/5",
            format!(r#"{{"head":{{"sha":"h"}},"base":{{"sha":"b"}},"changed_files":{n}}}"#),
        );
        put(
            "repos/u/r/compare/b...h",
            r#"{"merge_base_commit":{"sha":"m"}}"#.into(),
        );
        put("repos/u/r", r#"{"default_branch":"main"}"#.into());
        for r in ["main", "m"] {
            put(
                &format!("repos/u/r/contents/acf.toml?ref={r}"),
                format!(r#"{{"encoding":"base64","content":"{}"}}"#, b64(t)),
            );
        }
        put(
            "repos/u/r/contents/acf.toml?ref=h",
            format!(
                r#"{{"encoding":"base64","content":"{}"}}"#,
                b64("locked_files = []\n")
            ),
        );
        if codeowners {
            put(
                "repos/u/r/contents/.github/CODEOWNERS?ref=main",
                format!(
                    r#"{{"encoding":"base64","content":"{}"}}"#,
                    b64("/acf.toml @o\n")
                ),
            );
        }
        put("repos/u/r/pulls/5/files?per_page=100&page=1", files.into());
        put(
            "repos/u/r/pulls/5/reviews?per_page=100&page=1",
            reviews.into(),
        );
        Fake(m)
    }

    #[test]
    fn sr69_chay_tren_pr() {
        let toml = r#"[{"filename":"acf.toml","status":"modified"}]"#;
        let approve = r#"[{"user":{"login":"o"},"state":"APPROVED","commit_id":"h"}]"#;
        let (text, green) = run(&user_repo(toml, "[]", true), "u/r", "5", None).unwrap();
        assert!(!green);
        assert!(
            text.contains("needs owner  acf.toml: acf.toml changed beyond adding to locked_files"),
            "{text}"
        );
        assert!(
            text.contains("approval: red — 1 file(s) need the owner; no approval by @o on h"),
            "{text}"
        );
        let (text, green) = run(&user_repo(toml, approve, true), "u/r", "5", None).unwrap();
        assert!(green, "{text}");
        assert!(text.contains("@o approved h"));
        // Không có CODEOWNERS: không biết ai là chủ dự án, nên đỏ.
        let (text, green) = run(&user_repo(toml, approve, false), "u/r", "5", None).unwrap();
        assert!(!green && text.contains("no CODEOWNERS on main"), "{text}");
        // Tệp ngoài gốc tin cậy: xanh, không cần duyệt.
        let src = r#"[{"filename":"src/a.rs","status":"modified"}]"#;
        let (text, green) = run(&user_repo(src, "[]", true), "u/r", "5", None).unwrap();
        assert!(
            green && text.starts_with("approval: green — no change"),
            "{text}"
        );
        // Đổi tên ra khỏi `.github/`, hay tệp không đọc được: cần chủ dự án.
        let mv = r#"[{"filename":"w.yml","previous_filename":".github/w.yml","status":"renamed"},{"filename":".github/x.yml","status":"modified"}]"#;
        let (text, green) = run(&user_repo(mv, "[]", true), "u/r", "5", None).unwrap();
        assert!(
            !green && text.contains("needs owner  w.yml: file renamed"),
            "{text}"
        );
        assert!(
            text.contains("needs owner  .github/x.yml: content not readable as text"),
            "{text}"
        );
        // API lỗi: không đoán, báo lỗi.
        assert!(run(&user_repo(src, "[]", true), "u/r", "6", None).is_err());
    }

    #[test]
    fn sr69_ghim_tren_pr() {
        // Nâng ghim Action ACF đúng: trung tính; tag cũ không trỏ SHA cũ: cần chủ dự án.
        let wf = r#"[{"filename":".github/workflows/acf.yml","status":"modified"}]"#;
        let pin_pr = |old: &str| {
            let mut f = user_repo(wf, "[]", true);
            let path = "repos/u/r/contents/.github/workflows/acf.yml?ref=";
            let line = |sha: &str, tag: &str| format!("- uses: {ACF_REPO}@{sha} # {tag}\n");
            f.0.insert(
                format!("{path}m"),
                format!(
                    r#"{{"encoding":"base64","content":"{}"}}"#,
                    b64(&line(old, "v0.7.0"))
                ),
            );
            f.0.insert(
                format!("{path}h"),
                format!(
                    r#"{{"encoding":"base64","content":"{}"}}"#,
                    b64(&line(S8, "v0.8.0"))
                ),
            );
            run(&f, "u/r", "5", None).unwrap()
        };
        let (text, green) = pin_pr(S7);
        assert!(
            green
                && text.contains(
                    "neutral      .github/workflows/acf.yml: only the ACF Action pin upgraded"
                ),
            "{text}"
        );
        let (text, green) = pin_pr(SX);
        assert!(!green && text.contains("v0.7.0 is not commit"), "{text}");
    }

    #[test]
    fn sr69_doc_het_cac_trang() {
        // Trang 1 đủ 100 tệp ngoài gốc tin cậy; trang 2 có `acf.toml`.
        let page1: Vec<String> = (0..100)
            .map(|i| format!(r#"{{"filename":"src/{i}.rs","status":"modified"}}"#))
            .collect();
        let mut f = user_repo(&format!("[{}]", page1.join(",")), "[]", true);
        f.0.insert(
            "repos/u/r/pulls/5".into(),
            r#"{"head":{"sha":"h"},"base":{"sha":"b"},"changed_files":101}"#.into(),
        );
        f.0.insert(
            "repos/u/r/pulls/5/files?per_page=100&page=2".into(),
            r#"[{"filename":"acf.toml","status":"modified"}]"#.into(),
        );
        let (text, green) = run(&f, "u/r", "5", None).unwrap();
        assert!(!green && text.contains("needs owner  acf.toml"), "{text}");
    }

    #[test]
    fn sr69_khong_doan() {
        let toml = r#"[{"filename":"acf.toml","status":"modified"}]"#;
        // Số tệp API liệt kê khác `changed_files` (giới hạn 3000 tệp): lỗi, không xanh.
        let mut f = user_repo(toml, "[]", true);
        f.0.insert(
            "repos/u/r/pulls/5".into(),
            r#"{"head":{"sha":"h"},"base":{"sha":"b"},"changed_files":3001}"#.into(),
        );
        assert!(run(&f, "u/r", "5", None)
            .unwrap_err()
            .contains("changes 3001 files"));
        f.0.insert(
            "repos/u/r/pulls/5".into(),
            r#"{"head":{"sha":"h"},"base":{"sha":"b"},"changed_files":0}"#.into(),
        );
        assert!(run(&f, "u/r", "5", None).is_err());
        // Head khác head mà workflow thấy: lỗi.
        assert!(run(&user_repo(toml, "[]", true), "u/r", "5", Some("x")).is_err());
        assert!(run(&user_repo(toml, "[]", true), "u/r", "5", Some("h")).is_ok());
        // Không đọc được `acf.toml` của nhánh mặc định: lỗi, không dùng mặc định.
        let mut f = user_repo(toml, "[]", true);
        f.0.remove("repos/u/r/contents/acf.toml?ref=main");
        assert!(run(&f, "u/r", "5", None)
            .unwrap_err()
            .contains("no acf.toml on main: SR-69 reads its locked_files; add acf.toml to main (`acf init` writes one)"));
        // Sửa bộ check giữ R-2 (`acf/guard/`) cần chủ dự án.
        let g = r#"[{"filename":"acf/guard/main.rs","status":"modified"}]"#;
        let mut f = user_repo(g, "[]", true);
        for r in ["m", "h"] {
            f.0.insert(
                format!("repos/u/r/contents/acf/guard/main.rs?ref={r}"),
                format!(r#"{{"encoding":"base64","content":"{}"}}"#, b64(r)),
            );
        }
        let (text, green) = run(&f, "u/r", "5", None).unwrap();
        assert!(
            !green && text.contains("needs owner  acf/guard/main.rs"),
            "{text}"
        );
        // Nội dung không phải base64: lỗi.
        let mut f = user_repo(toml, "[]", true);
        f.0.insert(
            "repos/u/r/contents/acf.toml?ref=h".into(),
            r#"{"encoding":"none","content":""}"#.into(),
        );
        assert!(run(&f, "u/r", "5", None)
            .unwrap_err()
            .contains("not given as base64"));
        // Thư mục, symlink, submodule hay tệp lớn: lời báo nói lý do.
        for (body, why) in [
            ("[]", "acf.toml at h: is a directory, so"),
            (r#"{"type":"symlink","target":"x"}"#, "is a symlink, so"),
            (r#"{"type":"submodule"}"#, "is a submodule, so"),
            (
                r#"{"type":"file","encoding":"utf-8","size":5}"#,
                "acf.toml at h: content not given as base64, so",
            ),
            (
                r#"{"type":"file","encoding":"none","size":2000000}"#,
                "acf.toml at h: is too large for the contents API (2000000 bytes), so its content cannot be read through the contents API; this check cannot sort the change (exit 2)",
            ),
        ] {
            f.0.insert("repos/u/r/contents/acf.toml?ref=h".into(), body.into());
            let e = run(&f, "u/r", "5", None).unwrap_err();
            assert!(e.contains(why), "{e}");
        }
        // Lời báo nói bản nào không đọc được: merge base (m) hay nhánh mặc định (main).
        for r in ["m", "main"] {
            let mut f = user_repo(toml, "[]", true);
            f.0.insert(
                format!("repos/u/r/contents/acf.toml?ref={r}"),
                r#"{"type":"symlink","target":"x"}"#.into(),
            );
            let e = run(&f, "u/r", "5", None).unwrap_err();
            assert!(
                e.starts_with(&format!("acf.toml at {r}: is a symlink")),
                "{e}"
            );
        }
        assert_eq!(url_path("a b/c#d.toml"), "a%20b/c%23d.toml");
        // Lỗi API khác 404 khi đọc nội dung: lỗi, không coi là tệp không có.
        let mut f = user_repo(toml, "[]", true);
        f.0.insert(
            "repos/u/r/contents/acf.toml?ref=h".into(),
            "ERR:gh api: server error (HTTP 500)".into(),
        );
        assert!(run(&f, "u/r", "5", None).unwrap_err().contains("HTTP 500"));
        // Đổi tên giữa hai chỗ ngoài gốc tin cậy: không chạm gốc tin cậy.
        let mv = r#"[{"filename":"src/b.rs","previous_filename":"src/a.rs","status":"renamed"}]"#;
        assert!(run(&user_repo(mv, "[]", true), "u/r", "5", None).unwrap().1);
    }

    #[test]
    fn sr69_luot_duyet_tren_pr() {
        let toml = r#"[{"filename":"acf.toml","status":"modified"}]"#;
        let r = |state: &str| {
            format!(r#"{{"user":{{"login":"O"}},"state":"{state}","commit_id":"h"}}"#)
        };
        // Duyệt rồi bị gỡ (DISMISSED): không còn duyệt. Login so không phân biệt hoa thường.
        let dismissed = format!("[{},{}]", r("APPROVED"), r("DISMISSED"));
        assert!(
            !run(&user_repo(toml, &dismissed, true), "u/r", "5", None)
                .unwrap()
                .1
        );
        assert!(
            run(
                &user_repo(toml, &format!("[{}]", r("APPROVED")), true),
                "u/r",
                "5",
                None
            )
            .unwrap()
            .1
        );
        // Lượt duyệt ở trang 2 của danh sách review.
        let page1: Vec<String> = (0..100).map(|_| r("COMMENTED")).collect();
        let mut f = user_repo(toml, &format!("[{}]", page1.join(",")), true);
        f.0.insert(
            "repos/u/r/pulls/5/reviews?per_page=100&page=2".into(),
            format!("[{}]", r("APPROVED")),
        );
        assert!(run(&f, "u/r", "5", None).unwrap().1);
    }
}
