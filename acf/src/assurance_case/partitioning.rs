//! SR-47: cách chia thư mục mã nguồn (C-99, C-104 tới C-106, C-117, C-118; K-27, K-31).
//!
//! Chủ dự án khai trong `acf.toml`, cho từng cấp tính từ một gốc, loại tên nào được dùng. Luật
//! báo đỏ khi tên một thư mục ở cấp đã khai không thuộc loại nào cấp ấy cho phép.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use crate::assurance_case::proof1::{Dossier, Finding, Level};
use crate::config::Config;

/// So tên không phân biệt hoa thường; gạch nối, gạch dưới và dấu cách là một.
pub fn norm(s: &str) -> String {
    s.trim()
        .trim_matches('`')
        .to_lowercase()
        .chars()
        .map(|c| if c == '_' || c == ' ' { '-' } else { c })
        .collect()
}

/// Tên `domain` hợp lệ: tên dòng bảng Bounded contexts (Design) và prefLabel của Glossary.
/// Trả (tên, có bảng Bounded contexts không).
pub fn domain_names(d: &Dossier) -> (BTreeSet<String>, bool) {
    let mut names = BTreeSet::new();
    let mut has_bc = false;
    for t in &d.tables {
        if t.col("Bounded context").is_some() {
            has_bc = true;
            names.extend(t.rows.iter().map(|r| norm(t.cell(r, "Bounded context"))));
        }
        if t.col("prefLabel").is_some() {
            names.extend(t.rows.iter().map(|r| norm(t.cell(r, "prefLabel"))));
        }
    }
    names.remove("");
    (names, has_bc)
}

/// Các thư mục (gốc, cấp, tên) có ít nhất một tệp, dưới mỗi gốc.
pub fn dirs(files: &[String], roots: &[String]) -> BTreeSet<(String, usize, String)> {
    let mut out = BTreeSet::new();
    for root in roots {
        let r = root.trim_end_matches('/');
        let prefix = format!("{r}/");
        for f in files {
            let Some(rest) = f.strip_prefix(&prefix) else {
                continue;
            };
            let parts: Vec<&str> = rest.split('/').collect();
            for (i, name) in parts.iter().take(parts.len() - 1).enumerate() {
                out.insert((r.to_string(), i + 1, (*name).to_string()));
            }
        }
    }
    out
}

fn red(msg: String, fix: String) -> Finding {
    Finding {
        sr: "SR-47",
        file: PathBuf::from("acf.toml"),
        line: 1,
        level: Level::Red,
        msg,
        fix: Some(fix),
    }
}

/// Loại của một tên: kết quả so với một loại cho phép.
fn fits(kind: &str, n: &str, cfg: &Config, domains: &BTreeSet<String>) -> bool {
    match kind {
        "domain" => domains.contains(n),
        "feature" => true,
        k => cfg
            .partitioning_lists
            .get(k)
            .is_some_and(|l| l.iter().any(|x| norm(x) == n)),
    }
}

/// Tên đã khai cho một loại khác mà cấp không cho phép (để `feature` không nuốt mọi tên).
fn claimed_elsewhere(
    n: &str,
    allowed: &[String],
    cfg: &Config,
    domains: &BTreeSet<String>,
) -> Option<String> {
    crate::config::PARTITION_KINDS
        .iter()
        .filter(|k| **k != "feature" && !allowed.iter().any(|a| a == *k))
        .find(|k| fits(k, n, cfg, domains))
        .map(|k| (*k).to_string())
}

/// SR-47. `files` là các tệp của dự án (đường dẫn tương đối, `/`); `public` là tên trong tệp tên
/// công khai (SR-17), được miễn.
pub fn sr47(
    cfg: &Config,
    d: &Dossier,
    files: &[String],
    public: &BTreeSet<String>,
) -> Vec<Finding> {
    if cfg.partitioning_levels.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    if cfg.partitioning_roots.is_empty() {
        out.push(red(
            "partitioning levels are declared but `partitioning_roots` is missing".into(),
            "add `partitioning_roots = [\"<source folder>\"]` to acf.toml".into(),
        ));
        return out;
    }
    for r in &cfg.partitioning_roots {
        let p = format!("{}/", r.trim_end_matches('/'));
        if !files.iter().any(|f| f.starts_with(&p)) {
            out.push(red(
                format!("partitioning root `{r}` is not a folder with files in the repo"),
                format!("correct `{r}` in `partitioning_roots` (acf.toml)"),
            ));
        }
    }
    let (domains, has_bc) = domain_names(d);
    let public: BTreeSet<String> = public.iter().map(|x| norm(x)).collect();
    for (root, level, name) in dirs(files, &cfg.partitioning_roots) {
        let Some(allowed) = cfg.partitioning_levels.get(&level) else {
            continue;
        };
        let n = norm(&name);
        if public.contains(&n) {
            continue;
        }
        let ok = allowed.iter().any(|k| fits(k, &n, cfg, &domains));
        let clash = claimed_elsewhere(&n, allowed, cfg, &domains);
        let only_feature = allowed
            .iter()
            .all(|k| k == "feature" || !fits(k, &n, cfg, &domains));
        if ok && !(only_feature && clash.is_some()) {
            continue;
        }
        let why = match &clash {
            Some(k) => format!("it is a `{k}` name, which level {level} does not allow"),
            None => format!("it is not a name of the kind(s) {}", allowed.join(", ")),
        };
        // Hồ sơ chưa có bảng Bounded contexts: vế `domain` chỉ đánh dấu (SR-50).
        let level_kind = if !has_bc && allowed.iter().any(|k| k == "domain") && clash.is_none() {
            Level::Mark
        } else {
            Level::Red
        };
        out.push(Finding {
            level: level_kind,
            ..red(
                format!("folder `{root}/…/{name}` (level {level}): {why}"),
                "rename the folder to a name of an allowed kind, or add the name to the right list (a Bounded contexts row, a Glossary prefLabel, or `partitioning_<kind>` in acf.toml)".to_string(),
            )
        });
    }
    out
}

/// SR-47 với `--base`: đổi luật cách chia (các khoá `partitioning_*`) hay bảng Bounded contexts.
pub fn changed(before: &Config, after: &Config) -> bool {
    before.partitioning_roots != after.partitioning_roots
        || before.partitioning_levels != after.partitioning_levels
        || before.partitioning_lists != after.partitioning_lists
}

/// Tên các dòng bảng Bounded contexts trong một văn bản (SR-47 với `--base`).
pub fn bc_rows(path: &str, text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for t in crate::table::parse(std::path::Path::new(path), text) {
        if t.col("Bounded context").is_some() {
            for r in &t.rows {
                out.insert(
                    t.cell(r, "ID").trim().to_string(),
                    norm(t.cell(r, "Bounded context")),
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(toml: &str) -> Config {
        crate::config::parse(toml).unwrap()
    }

    const BC: &str = "| ID | Bounded context |\n|---|---|\n| BC-1 | Billing |\n";
    const GL: &str = "| prefLabel | altLabel |\n|---|---|\n| sales order | đơn |\n";

    fn run(toml: &str, files: &[&str], design: &str) -> Vec<String> {
        let d = Dossier::from_texts(&[
            ("problem-space.md", GL),
            ("solution-space/design.md", design),
        ]);
        let files: Vec<String> = files.iter().map(|s| (*s).to_string()).collect();
        let public = BTreeSet::from(["Target_Dir".to_string()]);
        sr47(&cfg(toml), &d, &files, &public)
            .iter()
            .map(|f| format!("{:?} {}", f.level, f.msg))
            .collect()
    }

    const T1: &str = "partitioning_roots = [\"src\"]\npartitioning_level_1 = [\"domain\"]\npartitioning_level_2 = [\"technical\", \"feature\"]\npartitioning_technical = [\"api\", \"db\"]\npartitioning_element = [\"orders\", \"api\"]\n";

    #[test]
    fn ten_hop_le() {
        let files = [
            "src/main.rs",
            "src/billing/api/a.rs",
            "src/Sales_Order/checkout/x.rs",
            "src/sales-order/db/deep/y.rs",
            "src/target-dir/z.rs",
            "other/foo/b.rs",
        ];
        assert!(run(T1, &files, BC).is_empty(), "{:?}", run(T1, &files, BC));
    }

    #[test]
    fn ten_sai_loai() {
        assert_eq!(
            run(T1, &["src/utils/a.rs"], BC),
            vec!["Red folder `src/…/utils` (level 1): it is not a name of the kind(s) domain"]
        );
        // `feature` nhận mọi tên, trừ tên đã khai cho loại khác mà cấp không cho phép.
        assert_eq!(
            run(T1, &["src/billing/orders/a.rs"], BC),
            vec!["Red folder `src/…/orders` (level 2): it is a `element` name, which level 2 does not allow"]
        );
        assert_eq!(
            run(T1, &["src/billing/sales_order/a.rs"], BC),
            vec!["Red folder `src/…/sales_order` (level 2): it is a `domain` name, which level 2 does not allow"]
        );
        // Tên `domain` ở cấp chỉ cho `technical`.
        let t = "partitioning_roots = [\"src\"]\npartitioning_level_1 = [\"technical\"]\npartitioning_technical = [\"api\"]\n";
        assert_eq!(run(t, &["src/api/a.rs", "src/billing/b.rs"], BC).len(), 1);
    }

    #[test]
    fn chua_co_bang_bounded_contexts_thi_danh_dau() {
        assert_eq!(
            run(T1, &["src/billing/a.rs"], ""),
            vec!["Mark folder `src/…/billing` (level 1): it is not a name of the kind(s) domain"]
        );
        // Không có bảng mà cấp không cho `domain`, hay tên trùng loại khác: vẫn đỏ.
        let t = "partitioning_roots = [\"src\"]\npartitioning_level_1 = [\"technical\"]\n";
        assert_eq!(
            run(t, &["src/billing/a.rs"], "")[0].split(' ').next(),
            Some("Red")
        );
        let t = "partitioning_roots = [\"src\"]\npartitioning_level_1 = [\"domain\", \"feature\"]\npartitioning_element = [\"orders\"]\n";
        assert_eq!(
            run(t, &["src/orders/a.rs"], ""),
            vec!["Red folder `src/…/orders` (level 1): it is a `element` name, which level 1 does not allow"]
        );
        // Tên là prefLabel thì vẫn hợp.
        assert!(run(T1, &["src/sales order/a.rs"], "").is_empty());
    }

    #[test]
    fn goc() {
        assert!(run("partitioning_roots = [\"src\"]\n", &["src/x/a.rs"], BC).is_empty());
        assert_eq!(
            run("partitioning_level_1 = [\"domain\"]\n", &["src/x/a.rs"], BC),
            vec!["Red partitioning levels are declared but `partitioning_roots` is missing"]
        );
        let t = "partitioning_roots = [\"src\", \"lib/\"]\npartitioning_level_1 = [\"feature\"]\n";
        assert_eq!(
            run(t, &["src/x/a.rs", "libx/y.rs"], BC),
            vec!["Red partitioning root `lib/` is not a folder with files in the repo"]
        );
        // Cấp không khai thì không kiểm.
        let t = "partitioning_roots = [\"src\"]\npartitioning_level_2 = [\"technical\"]\n";
        assert!(run(t, &["src/anything/a.rs"], BC).is_empty());
    }

    #[test]
    fn dem_cap_va_so_ten() {
        let files = vec![
            "src/a/b/c.rs".to_string(),
            "src/d.rs".to_string(),
            "x/src/e/f.rs".to_string(),
        ];
        let got: Vec<(String, usize, String)> =
            dirs(&files, &["src/".to_string()]).into_iter().collect();
        assert_eq!(
            got,
            vec![("src".into(), 1, "a".into()), ("src".into(), 2, "b".into())]
        );
        assert_eq!(norm(" `Sales_Order` "), "sales-order");
        assert_eq!(norm("Sales Order"), "sales-order");
        let (names, has) = domain_names(&Dossier::from_texts(&[("a.md", GL)]));
        assert!(!has && names.contains("sales-order") && names.len() == 1);
    }

    #[test]
    fn doi_luat_hay_bang() {
        assert!(!changed(&cfg(T1), &cfg(T1)));
        assert!(changed(&cfg(T1), &cfg(&T1.replace("\"db\"", "\"dal\""))));
        assert!(changed(&cfg(T1), &cfg(&T1.replace("level_2", "level_3"))));
        assert!(changed(
            &cfg(T1),
            &cfg(&T1.replace("[\"src\"]", "[\"lib\"]"))
        ));
        let p = "solution-space/design.md";
        assert_eq!(
            bc_rows(p, BC),
            BTreeMap::from([("BC-1".to_string(), "billing".to_string())])
        );
        assert!(bc_rows(p, GL).is_empty());
    }

    #[test]
    fn doc_khoa_trong_acf_toml() {
        let c = cfg(T1);
        assert_eq!(c.partitioning_roots, vec!["src"]);
        assert_eq!(
            c.partitioning_levels.get(&2).unwrap(),
            &vec!["technical".to_string(), "feature".to_string()]
        );
        assert_eq!(
            c.partitioning_lists.get("element").unwrap(),
            &vec!["orders".to_string(), "api".to_string()]
        );
        for bad in [
            "partitioning_level_0 = [\"domain\"]",
            "partitioning_level_01 = [\"domain\"]",
            "partitioning_level_ = [\"domain\"]",
            "partitioning_level_1 = [\"module\"]",
            "partitioning_level_1 = []",
            "partitioning_roots = [\"../x\"]",
            "partitioning_roots = \"src\"",
            "partitioning_feature = [\"a\"]",
            "partitioning_level_+1 = [\"domain\"]",
        ] {
            assert!(crate::config::parse(bad).is_err(), "{bad}");
        }
    }
}
