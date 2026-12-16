//! SR-69 (C-153, C-154), phần không theo nền tảng (C-156, D-31): xếp từng tệp trust root mà
//! một change proposal đổi thành "không đổi hành vi phép kiểm" hay "cần chủ dự án", rồi đỏ
//! khi có tệp cần chủ dự án mà chưa có owner approval trên đúng phiên bản cuối.
//!
//! Port `CodeHosting` nói bằng từ của ACF; mỗi nền tảng có một adapter ở `crate::code_hosting`
//! dịch từ của nó sang. Dạng nào máy không nhận ra chắc thì là cần chủ dự án.

use crate::config::Config;

/// Cách xếp một tệp.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Neutral(String),
    Owner(String),
}

/// Một tệp mà change proposal đổi. `status` theo nền tảng: `modified` là sửa chữ; mọi giá
/// trị khác (thêm, xoá, đổi tên, đổi quyền) đều cần chủ dự án.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangedFile {
    pub path: String,
    /// Đường dẫn cũ khi đổi tên.
    pub previous: Option<String>,
    pub status: String,
}

/// Một change proposal: phiên bản cuối, phiên bản gốc (điểm rẽ với nhánh chính) và đủ mọi
/// tệp nó đổi.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeProposal {
    pub version: String,
    pub base_version: String,
    pub files: Vec<ChangedFile>,
}

/// Port tới nền tảng lưu mã (BC-2). Adapter chỉ đọc, không chạy code của change proposal.
pub trait CodeHosting {
    /// Change proposal `id`. `expect` là phiên bản người gọi thấy: khác thì lỗi. Thiếu tệp
    /// nào trong danh sách thì lỗi, không trả danh sách thiếu.
    fn change_proposal(&self, id: &str, expect: Option<&str>) -> Result<ChangeProposal, String>;
    /// Tên nhánh chính.
    fn main_branch(&self) -> Result<String, String>;
    /// Chữ của tệp `path` ở `version`; `None` khi không có tệp.
    fn file(&self, path: &str, version: &str) -> Result<Option<String>, String>;
    /// Code owner của `acf.toml` trên nhánh `main`; `Err` mang lý do không xác định được.
    fn code_owner(&self, main: &str) -> Result<Result<String, String>, String>;
    /// Chủ dự án `owner` đã có owner approval trên phiên bản `version` của change proposal
    /// `id` chưa.
    fn owner_approval(&self, id: &str, owner: &str, version: &str) -> Result<bool, String>;
    /// Tệp riêng của nền tảng thuộc trust root (cấu hình bước kiểm, danh sách code owner).
    fn platform_trust_root(&self, path: &str) -> bool;
    /// Xếp một tệp riêng của nền tảng mà luật chung không xếp được; `None` thì cần chủ dự án.
    fn platform_verdict(
        &self,
        path: &str,
        before: &str,
        after: &str,
    ) -> Result<Option<Verdict>, String>;
    /// Cách viết tên chủ dự án trong lời in.
    fn handle(&self, owner: &str) -> String;
    /// Change proposal đã gộp vào nhánh `main` từ ngày `since`: (id, phiên bản cuối).
    fn merged_change_proposals(
        &self,
        main: &str,
        since: &str,
    ) -> Result<Vec<(String, String)>, String>;
    /// Mọi đường dẫn change proposal `id` đổi, gồm tên cũ khi đổi tên; thiếu thì lỗi.
    fn changed_paths(&self, id: &str) -> Result<Vec<String>, String>;
    /// Bước kiểm SR-69 đã chạy xanh trên phiên bản `version` của change proposal `id`.
    fn check_passed(&self, id: &str, version: &str, since: &str) -> Result<bool, String>;
    /// Tên bước kiểm SR-69 trong lời in.
    fn check_name(&self) -> String;
    /// Tên một change proposal trong lời in.
    fn label(&self, id: &str) -> String;
    /// Dòng báo cho direct push vào `main` từ `since`: lần viết lại lịch sử, và commit chạm
    /// trust root (`root`).
    fn direct_pushes(
        &self,
        main: &str,
        since: &str,
        root: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<String>, String>;
}

/// Trust root không theo nền tảng (SR-2): `acf.toml`, bộ check `acf/guard/`, `locked_files`.
pub fn trust_root(cfg: &Config, path: &str) -> bool {
    path == "acf.toml"
        || path.starts_with("acf/guard/")
        || cfg.locked_files.iter().any(|l| {
            let l = l.trim_start_matches('/');
            path == l || (l.ends_with('/') && path.starts_with(l))
        })
}

/// Luật xếp chung, theo `status` và hai bản. `None` khi luật chung không xếp được: nền tảng
/// xếp tiếp, không thì cần chủ dự án.
pub fn sort(path: &str, status: &str, before: &str, after: &str) -> Option<Verdict> {
    if status != "modified" {
        return Some(Verdict::Owner(format!("file {status}")));
    }
    if before == after {
        return Some(Verdict::Owner(
            "mode or other change with the same text".into(),
        ));
    }
    if path == "acf.toml" {
        return Some(toml_verdict(before, after));
    }
    if path == "acf/Cargo.toml" && only_package_version(before, after) {
        return Some(Verdict::Neutral(
            "only the version of [package] changed".into(),
        ));
    }
    None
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

/// Lời báo khi nhánh chính không có `acf.toml`: không biết tệp khoá nào, nên dừng (mã 2).
pub fn no_toml(main: &str) -> String {
    format!("no acf.toml on {main}: SR-69 reads its locked_files; add acf.toml to {main} (`acf init` writes one) and run this check again")
}

/// Xếp một tệp của change proposal: luật chung trước, rồi nền tảng.
fn verdict(h: &dyn CodeHosting, f: &ChangedFile, p: &ChangeProposal) -> Result<Verdict, String> {
    let (before, after) = if f.status == "modified" {
        match (
            h.file(&f.path, &p.base_version)?,
            h.file(&f.path, &p.version)?,
        ) {
            (Some(b), Some(a)) => (b, a),
            _ => return Ok(Verdict::Owner("content not readable as text".into())),
        }
    } else {
        (String::new(), String::new())
    };
    if let Some(v) = sort(&f.path, &f.status, &before, &after) {
        return Ok(v);
    }
    Ok(h.platform_verdict(&f.path, &before, &after)?
        .unwrap_or_else(|| Verdict::Owner("change that may make a check run differently".into())))
}

/// `acf.toml` của nhánh chính.
fn main_config(h: &dyn CodeHosting, main: &str) -> Result<Config, String> {
    let toml = h.file("acf.toml", main)?.ok_or(no_toml(main))?;
    crate::config::parse(&toml).map_err(|(l, m)| format!("acf.toml:{l}: {m}"))
}

/// Chạy cho change proposal `id`: (lời in, xanh).
pub fn run(h: &dyn CodeHosting, id: &str, expect: Option<&str>) -> Result<(String, bool), String> {
    let p = h.change_proposal(id, expect)?;
    let main = h.main_branch()?;
    let cfg = main_config(h, &main)?;
    let owner = h.code_owner(&main)?;
    let in_root = |path: &str| trust_root(&cfg, path) || h.platform_trust_root(path);
    let mut text = String::new();
    let mut needs = 0;
    for f in &p.files {
        // Đổi tên ra khỏi trust root cũng là chạm trust root.
        if !in_root(&f.path) && !f.previous.as_deref().is_some_and(in_root) {
            continue;
        }
        let path = &f.path;
        match verdict(h, f, &p)? {
            Verdict::Neutral(why) => text += &format!("neutral      {path}: {why}\n"),
            Verdict::Owner(why) => {
                needs += 1;
                text += &format!("needs owner  {path}: {why}\n");
            }
        }
    }
    let version = &p.version;
    let ok = needs == 0
        || match &owner {
            Ok(o) => h.owner_approval(id, o, version)?,
            Err(_) => false,
        };
    text += &match (needs, ok, &owner) {
        (0, _, _) => "approval: green — no change to the trust root needs the owner\n".into(),
        (n, true, Ok(o)) => format!(
            "approval: green — {n} file(s) need the owner; {} approved {version}\n",
            h.handle(o)
        ),
        (n, _, Ok(o)) => format!(
            "approval: red — {n} file(s) need the owner; no approval by {} on {version}\n",
            h.handle(o)
        ),
        (n, _, Err(e)) => format!("approval: red — {n} file(s) need the owner; {e}\n"),
    };
    Ok((text, ok))
}

/// SR-70 (C-153): quét nhánh chính từ ngày `since` (YYYY-MM-DD), sau merge, chỉ đọc. Báo
/// change proposal chạm trust root mà thiếu owner approval, change proposal không có lần chạy
/// xanh của bước kiểm SR-69, và direct push. Trả (lời in, số dòng báo).
pub fn audit(h: &dyn CodeHosting, since: &str) -> Result<(String, usize), String> {
    if !crate::config::date(since) {
        return Err(format!("--since {since}: must be a date YYYY-MM-DD"));
    }
    let main = h.main_branch()?;
    let cfg = main_config(h, &main)?;
    let root = |path: &str| trust_root(&cfg, path) || h.platform_trust_root(path);
    let mut lines = Vec::new();
    for (id, version) in h.merged_change_proposals(&main, since)? {
        let label = h.label(&id);
        // Chỉ change proposal chạm trust root mới cần xếp và đọc owner approval.
        if h.changed_paths(&id)?.iter().any(|p| root(p)) {
            let (text, ok) = run(h, &id, Some(&version))?;
            if !ok {
                let why = text
                    .lines()
                    .last()
                    .unwrap_or("")
                    .trim_start_matches("approval: ");
                lines.push(format!("{label}: {why}"));
            }
        }
        if !h.check_passed(&id, &version, since)? {
            lines.push(format!(
                "{label}: no green run of {} on {version}",
                h.check_name()
            ));
        }
    }
    lines.extend(h.direct_pushes(&main, since, &root)?);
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
    use std::collections::BTreeMap;

    /// Nền tảng giả không phải GitHub: không có tệp riêng của nền tảng, tên chủ dự án viết
    /// không có `@`. Chứng tỏ luật chung chạy được mà không cần từ của GitHub.
    #[derive(Default)]
    struct Forge {
        files: BTreeMap<(String, String), String>,
        proposal: Vec<ChangedFile>,
        approved: Vec<(String, String)>,
        merged: Vec<(String, String)>,
        passed: Vec<String>,
        pushes: Vec<String>,
    }

    impl CodeHosting for Forge {
        fn change_proposal(&self, _: &str, expect: Option<&str>) -> Result<ChangeProposal, String> {
            if expect.is_some_and(|e| e != "v2") {
                return Err("version moved".into());
            }
            Ok(ChangeProposal {
                version: "v2".into(),
                base_version: "v1".into(),
                files: self.proposal.clone(),
            })
        }
        fn main_branch(&self) -> Result<String, String> {
            Ok("trunk".into())
        }
        fn file(&self, path: &str, version: &str) -> Result<Option<String>, String> {
            Ok(self.files.get(&(path.into(), version.into())).cloned())
        }
        fn code_owner(&self, _: &str) -> Result<Result<String, String>, String> {
            Ok(Ok("ann".into()))
        }
        fn owner_approval(&self, id: &str, owner: &str, version: &str) -> Result<bool, String> {
            Ok(owner == "ann" && self.approved.contains(&(id.into(), version.into())))
        }
        fn platform_trust_root(&self, path: &str) -> bool {
            path == ".forge/ci.yml"
        }
        fn platform_verdict(&self, _: &str, _: &str, _: &str) -> Result<Option<Verdict>, String> {
            Ok(None)
        }
        fn handle(&self, owner: &str) -> String {
            owner.to_uppercase()
        }
        fn merged_change_proposals(
            &self,
            _: &str,
            _: &str,
        ) -> Result<Vec<(String, String)>, String> {
            Ok(self.merged.clone())
        }
        fn changed_paths(&self, _: &str) -> Result<Vec<String>, String> {
            Ok(self.proposal.iter().map(|f| f.path.clone()).collect())
        }
        fn check_passed(&self, id: &str, _: &str, _: &str) -> Result<bool, String> {
            Ok(self.passed.iter().any(|p| p == id))
        }
        fn check_name(&self) -> String {
            "forge-check".into()
        }
        fn label(&self, id: &str) -> String {
            format!("CP {id}")
        }
        fn direct_pushes(
            &self,
            _: &str,
            _: &str,
            root: &dyn Fn(&str) -> bool,
        ) -> Result<Vec<String>, String> {
            Ok(self.pushes.iter().filter(|p| root(p)).cloned().collect())
        }
    }

    fn changed(path: &str, status: &str) -> ChangedFile {
        ChangedFile {
            path: path.into(),
            previous: None,
            status: status.into(),
        }
    }

    fn forge() -> Forge {
        let mut f = Forge::default();
        for v in ["trunk", "v1"] {
            f.files
                .insert(("acf.toml".into(), v.into()), "locked_files = []\n".into());
        }
        f.files.insert(
            ("acf.toml".into(), "v2".into()),
            "locked_files = [\"x\"]\n".into(),
        );
        f
    }

    #[test]
    fn sr69_port_khong_theo_nen_tang() {
        // Chỉ thêm vào locked_files: trung tính, xanh không cần owner approval.
        let mut f = forge();
        f.proposal = vec![
            changed("acf.toml", "modified"),
            changed("src/a.rs", "added"),
        ];
        let (text, ok) = run(&f, "7", Some("v2")).unwrap();
        assert!(ok, "{text}");
        assert!(text.contains("neutral      acf.toml: only paths added to locked_files"));
        assert!(!text.contains("src/a.rs"), "{text}");
        // Tệp riêng của nền tảng thuộc trust root; nền tảng không xếp được thì cần chủ dự án.
        f.proposal = vec![changed(".forge/ci.yml", "modified")];
        f.files
            .insert((".forge/ci.yml".into(), "v1".into()), "a".into());
        f.files
            .insert((".forge/ci.yml".into(), "v2".into()), "b".into());
        let (text, ok) = run(&f, "7", None).unwrap();
        assert!(!ok);
        assert!(text
            .contains("needs owner  .forge/ci.yml: change that may make a check run differently"));
        assert!(text.ends_with("no approval by ANN on v2\n"), "{text}");
        // Owner approval trên đúng phiên bản cuối: xanh.
        f.approved = vec![("7".into(), "v2".into())];
        let (text, ok) = run(&f, "7", None).unwrap();
        assert!(ok && text.ends_with("ANN approved v2\n"), "{text}");
        // Đổi tên ra khỏi trust root vẫn là chạm trust root; thiếu bản thì cần chủ dự án.
        f.proposal = vec![ChangedFile {
            path: "old/ci.yml".into(),
            previous: Some("acf/guard/main.rs".into()),
            status: "modified".into(),
        }];
        f.approved.clear();
        let (text, ok) = run(&f, "7", None).unwrap();
        assert!(
            !ok && text.contains("old/ci.yml: content not readable as text"),
            "{text}"
        );
        assert!(run(&f, "7", Some("v1")).is_err());
        // Nhánh chính không có acf.toml: lỗi, không dùng mặc định.
        f.files.remove(&("acf.toml".into(), "trunk".into()));
        assert!(run(&f, "7", None)
            .unwrap_err()
            .starts_with("no acf.toml on trunk"));
    }

    #[test]
    fn sr69_luat_chung() {
        let same = Some(Verdict::Owner(
            "mode or other change with the same text".into(),
        ));
        assert_eq!(sort("x", "modified", "a", "a"), same);
        assert_eq!(sort("acf.toml", "modified", "a", "a"), same);
        assert_eq!(sort("x", "modified", "a", "b"), None);
        assert_eq!(
            sort("x", "renamed", "a", "b"),
            Some(Verdict::Owner("file renamed".into()))
        );
    }

    #[test]
    fn sr70_port_khong_theo_nen_tang() {
        let mut f = forge();
        // Một tệp trust root trong nhiều tệp là đủ để xếp.
        f.proposal = vec![
            changed("src/a.rs", "added"),
            changed(".forge/ci.yml", "added"),
        ];
        f.merged = vec![("1".into(), "v2".into()), ("2".into(), "v2".into())];
        f.passed = vec!["2".into()];
        f.pushes = vec!["acf.toml".into(), "src/x.rs".into()];
        let (text, n) = audit(&f, "2026-12-15").unwrap();
        assert_eq!(n, 4, "{text}");
        assert!(text.contains("CP 1: red — 1 file(s) need the owner; no approval by ANN on v2\n"));
        assert!(text.contains("CP 1: no green run of forge-check on v2\n"));
        assert!(!text.contains("CP 2: no green run"), "{text}");
        assert!(
            text.contains("acf.toml\n") && !text.contains("src/x.rs"),
            "{text}"
        );
        assert!(
            text.contains("CP 2: red — 1 file(s) need the owner"),
            "{text}"
        );
        assert!(text.ends_with("audit: red — 4 finding(s) on trunk since 2026-12-15\n"));
        f.approved = vec![("1".into(), "v2".into()), ("2".into(), "v2".into())];
        f.passed = vec!["1".into(), "2".into()];
        f.pushes.clear();
        let (text, n) = audit(&f, "2026-12-15").unwrap();
        assert_eq!(
            (n, text.as_str()),
            (0, "audit: green — 0 finding(s) on trunk since 2026-12-15\n")
        );
        assert!(audit(&f, "15/12/2026").is_err());
    }
}
