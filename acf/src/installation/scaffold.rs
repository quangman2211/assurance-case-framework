//! `acf init`: sinh hồ sơ thư mục từ mẫu nhúng vào `assurance-case/`, theo
//! README mục Project layout, và ghi `acf.toml`.

use std::path::Path;

/// Thư mục hồ sơ `acf init` sinh.
pub const DOSSIER: &str = "assurance-case";

/// Các tên ở gốc: đã có một tên thì `acf init` không ghi gì. Ba tên sau là bố cục cũ, hồ
/// sơ nằm thẳng ở gốc.
pub const ROOT_NAMES: [&str; 5] = [
    DOSSIER,
    "acf.toml",
    "choices.md",
    "problem-space",
    "solution-space",
];

/// `acf.toml` `acf init` ghi: hồ sơ ở `assurance-case/`, SR-7 bật.
pub const TOML: &str = "dossier = \"assurance-case\"\nrequire_trace = true\n";

/// Các mục của mẫu problem space thuộc `requirements.md` (phần chủ dự án đổi).
const OWNER_SECTIONS: [u32; 6] = [1, 2, 3, 6, 8, 9];

const CHOICES: &str = "# Choices

The owner's choices (quadrant ④). Only the owner edits this file: the agent adds a row when the owner has just chosen, and the row takes effect when the owner approves the change.

- **Type:** Goal, Business Policy, Design Constraint, Suggestion.
- **Rationale:** the code this choice traces to (G, BP, K, R or another C), or `root` when it is itself what the owner wants.
- **Tradeoffs:** what each option gains and loses. **Recommendation:** the agent's advice, kept apart from the choice.
- **Statement:** the ST-n rows of `problem-space/stakeholder-statements.md` this choice rests on; at least one is the owner's (SR-49).
- **Context**, **Compliance:** required for Design Constraint rows only: what forced the decision, and how it is kept (an SR code, a path, or `manual: <reason>`).

| ID | Choice | Type | Rationale | `actionOption` | Tradeoffs | `Recommendation` | `agent` | `endTime` | Statement | Context | Compliance |
|---|---|---|---|---|---|---|---|---|---|---|---|
";

const STATEMENTS: &str = "# Stakeholder statements

What the owner and other stakeholders said, word for word. Rows are only added, never changed (SR-48). The agent writes the owner's words here as the owner said them in chat; a pull request that records them merges once a review passes and the checks pass, and the owner can revert it.

- **Attributed to:** `owner` or the name of another stakeholder.
- **Type:** `proposal` (an idea, not yet a decision) or `approval` (the owner settles a choice after the agent read it back, or answers a question that laid out the options and their consequences).
- **Parent item:** for an `approval`, the C code, gate or PR it settles.
- A private detail in Text is replaced by a code such as `[NAME-1]`.

| ID | Date | Attributed to | Type | Text | Parent item |
|---|---|---|---|---|---|
";

/// Dòng bảng là dòng phân cách `|---|`.
fn is_separator(line: &str) -> bool {
    let t = line.trim();
    t.starts_with('|') && t.contains('-') && t.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// Dòng giữ chỗ: có ô trống hay ô chứa `…`.
fn is_placeholder(line: &str) -> bool {
    let t = line.trim().trim_start_matches('|').trim_end_matches('|');
    t.split('|').any(|c| c.trim().is_empty() || c.contains('…'))
}

/// Bỏ dòng giữ chỗ trong thân bảng; giữ dòng tiêu đề và dòng phân cách.
pub fn strip_placeholders(text: &str) -> String {
    let mut out = String::new();
    let mut body = false;
    for line in text.lines() {
        let row = line.trim_start().starts_with('|');
        if !row {
            body = false;
        } else if is_separator(line) {
            body = true;
        } else if body && is_placeholder(line) {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Số của mục `## N. …`.
fn section_number(line: &str) -> Option<u32> {
    line.strip_prefix("## ")?
        .split('.')
        .next()?
        .trim()
        .parse()
        .ok()
}

/// Chia mẫu problem space: (requirements.md, domain-knowledge.md).
pub fn split_problem(text: &str) -> (String, String) {
    let mut req = String::new();
    let mut dk = String::from("# Domain knowledge\n\nThe part the agent adds: K, phenomena, scenarios, subdomains, Unknowns.\n\n");
    let mut to_req = true;
    for line in text.lines() {
        if line.starts_with("## ") {
            to_req = section_number(line).is_some_and(|n| OWNER_SECTIONS.contains(&n));
        }
        let out = if to_req { &mut req } else { &mut dk };
        out.push_str(line);
        out.push('\n');
    }
    (req, dk)
}

/// Chia mẫu solution space ở "# Design": (specification.md, design.md).
pub fn split_solution(text: &str) -> (String, String) {
    match text.find("\n# Design") {
        Some(i) => (text[..=i].to_string(), text[i + 1..].to_string()),
        None => (text.to_string(), String::new()),
    }
}

/// Đường dẫn trong hồ sơ của các tệp `acf init` ghi.
pub const DOSSIER_FILES: [&str; 6] = [
    "choices.md",
    "problem-space/stakeholder-statements.md",
    "problem-space/requirements.md",
    "problem-space/domain-knowledge.md",
    "solution-space/specification.md",
    "solution-space/design.md",
];

/// Các tệp `acf init` ghi: (đường dẫn, nội dung).
pub fn files(problem: &str, solution: &str) -> Vec<(&'static str, String)> {
    let (req, dk) = split_problem(problem);
    let (spec, design) = split_solution(solution);
    vec![
        ("choices.md", CHOICES.to_string()),
        (
            "problem-space/stakeholder-statements.md",
            STATEMENTS.to_string(),
        ),
        ("problem-space/requirements.md", strip_placeholders(&req)),
        ("problem-space/domain-knowledge.md", strip_placeholders(&dk)),
        ("solution-space/specification.md", strip_placeholders(&spec)),
        ("solution-space/design.md", strip_placeholders(&design)),
    ]
}

/// Ghi hồ sơ vào `root/assurance-case/` và `toml` vào `root/acf.toml`. Đã có tên nào trong
/// `ROOT_NAMES` thì không ghi gì, trả các tên đó.
pub fn init(
    root: &Path,
    problem: &str,
    solution: &str,
    toml: &str,
) -> Result<Vec<String>, Vec<&'static str>> {
    let existing: Vec<_> = ROOT_NAMES
        .into_iter()
        .filter(|n| root.join(n).exists())
        .collect();
    if !existing.is_empty() {
        return Err(existing);
    }
    let mut written = Vec::new();
    for (path, text) in files(problem, solution) {
        let f = root.join(DOSSIER).join(path);
        if let Some(dir) = f.parent() {
            std::fs::create_dir_all(dir).map_err(|_| vec![path])?;
        }
        std::fs::write(&f, text).map_err(|_| vec![path])?;
        written.push(format!("{DOSSIER}/{path}"));
    }
    std::fs::write(root.join("acf.toml"), toml).map_err(|_| vec!["acf.toml"])?;
    written.push("acf.toml".to_string());
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bo_dong_giu_cho_giu_tieu_de() {
        let t =
            "x\n| ID | R |\n|---|---|\n| R-1 | |\n| R-2 | a… |\n| R-3 | thật |\nsau\n| A | B |\n";
        assert_eq!(
            strip_placeholders(t),
            "x\n| ID | R |\n|---|---|\n| R-3 | thật |\nsau\n| A | B |\n"
        );
    }

    #[test]
    fn dong_ngoai_bang_khong_bi_bo() {
        // Sau một dòng chữ, bảng mới chưa có dòng phân cách: dòng đầu là tiêu đề, kể cả có ô trống.
        let t = "| ID | |\n|---|---|\nchữ …\n| a | |\n";
        assert_eq!(strip_placeholders(t), t);
        assert!(is_separator("| --- | :-: |"));
        assert!(!is_separator("| ID | R |"));
        assert!(!is_separator("| |"));
    }

    #[test]
    fn chia_problem_theo_project_layout() {
        let t = "# P\nđầu\n## 1. Ends\ne\n## 4. Domain knowledge\nk\n## 6. Requirements\nr\n## 11. Unknowns\nu\n";
        let (req, dk) = split_problem(t);
        assert_eq!(req, "# P\nđầu\n## 1. Ends\ne\n## 6. Requirements\nr\n");
        assert!(dk.starts_with("# Domain knowledge\n"));
        assert!(dk.ends_with("## 4. Domain knowledge\nk\n## 11. Unknowns\nu\n"));
        assert_eq!(section_number("## 10. Subdomains"), Some(10));
        assert_eq!(section_number("### 6. x"), None);
    }

    #[test]
    fn chia_solution_o_design() {
        assert_eq!(
            split_solution("a\n# Spec\nb\n# Design: x\nc\n"),
            ("a\n# Spec\nb\n".into(), "# Design: x\nc\n".into())
        );
        assert_eq!(split_solution("a\n"), ("a\n".into(), String::new()));
    }

    #[test]
    fn init_ghi_du_tep_va_khong_ghi_de() {
        let d = crate::testutil::dir(&[]);
        let w = init(
            &d,
            "# P\n## 6. Requirements\n| ID | R |\n|---|---|\n| R-1 | |\n",
            "# S\n# Design\nd\n",
            TOML,
        )
        .unwrap();
        assert_eq!(w.len(), 7);
        assert_eq!(w[0], "assurance-case/choices.md");
        let names: Vec<&str> = files("", "").iter().map(|(p, _)| *p).collect();
        assert_eq!(names, DOSSIER_FILES);
        assert_eq!(w[6], "acf.toml");
        assert_eq!(
            std::fs::read_to_string(d.join("acf.toml")).unwrap(),
            "dossier = \"assurance-case\"\nrequire_trace = true\n"
        );
        let d0 = d.clone();
        let d = d.join(DOSSIER);
        let st =
            std::fs::read_to_string(d.join("problem-space/stakeholder-statements.md")).unwrap();
        assert!(st.contains("| ID | Date | Attributed to | Type | Text | Parent item |"));
        let req = std::fs::read_to_string(d.join("problem-space/requirements.md")).unwrap();
        assert!(!req.contains("R-1"));
        assert_eq!(
            std::fs::read_to_string(d.join("solution-space/design.md")).unwrap(),
            "# Design\nd\n"
        );
        assert!(std::fs::read_to_string(d.join("choices.md"))
            .unwrap()
            .contains(
                "`Recommendation` | `agent` | `endTime` | Statement | Context | Compliance |"
            ));
        // Lần hai: không ghi gì, báo các tên đã có.
        std::fs::write(d.join("choices.md"), "của anh").unwrap();
        assert_eq!(init(&d0, "x", "y", TOML), Err(vec![DOSSIER, "acf.toml"]));
        assert_eq!(
            std::fs::read_to_string(d.join("choices.md")).unwrap(),
            "của anh"
        );
        // Hồ sơ cũ ở gốc, hay chỉ có acf.toml: cũng không ghi gì.
        let old = crate::testutil::dir(&[("choices.md", "x"), ("acf.toml", "")]);
        assert_eq!(
            init(&old, "x", "y", TOML),
            Err(vec!["acf.toml", "choices.md"])
        );
        assert!(!old.join(DOSSIER).exists());
    }

    #[test]
    fn thu_muc_rong_cung_tinh_la_da_co() {
        let d = crate::testutil::dir(&[]);
        std::fs::create_dir_all(d.join("solution-space")).unwrap();
        assert_eq!(init(&d, "x", "y", TOML), Err(vec!["solution-space"]));
        assert!(!d.join("choices.md").exists());
    }
}
