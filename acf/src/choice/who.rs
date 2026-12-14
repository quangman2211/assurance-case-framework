//! SR-5, phần tất định: với một vi phạm do check báo (mã SR) hay một đường dẫn, trả lời ai
//! được quyết, và agent tự sửa được hay phải hỏi chủ dự án (CQ-1, CQ-5, C-45). Câu hỏi viết
//! bằng câu tự do đi qua adapter agent và chỉ báo (C-30), không nằm ở đây.

#[path = "../../guard/codeowners.rs"]
#[allow(dead_code)]
mod codeowners;

use crate::assurance_case::proof1::Dossier;
use std::path::Path;

/// Đáp án cho một mã SR: lấy từ các test case của CQ-5 nhắc "(SR-n đỏ)"; không có thì theo C-45.
pub fn for_sr(d: &Dossier, sr: &str) -> Vec<String> {
    let mark = format!("({sr} đỏ)");
    let mut out: Vec<String> = d
        .tables
        .iter()
        .filter(|t| t.has_header(&["CQ", "Input", "Expected answer"]))
        .flat_map(|t| t.rows.iter().map(move |r| (t, r)))
        .filter(|(t, r)| t.cell(r, "CQ") == "CQ-5" && t.cell(r, "Input").contains(&mark))
        .map(|(t, r)| {
            format!(
                "{} (grounds {}; {})",
                t.cell(r, "Expected answer"),
                t.cell(r, "Căn cứ"),
                t.cell(r, "ID")
            )
        })
        .collect();
    if out.is_empty() {
        out.push("Fix it yourself if it follows from existing R, BP, K or C rows (cite the code as grounds); ask if it changes anything BP-1 lists (C-45)".into());
    }
    out
}

/// Đáp án cho một đường dẫn: tệp khoá thì agent đề xuất, chủ dự án duyệt ở merge; tên mới ở
/// gốc repo thì hỏi (TC-19); còn lại agent tự quyết (C-45).
pub fn for_path(root: &Path, path: &str) -> String {
    let rel = path.replace('\\', "/").trim_start_matches("./").to_string();
    let top = rel.split('/').next().unwrap_or(&rel).to_string();
    let listed = std::fs::read_to_string(root.join(".github/public-names.txt")).unwrap_or_default();
    if !listed
        .lines()
        .map(str::trim)
        .any(|l| !l.starts_with('#') && l == top)
    {
        return format!(
            "Ask the owner: `{top}` is a new name at the repo root, touching BP-1 (public names) (TC-19, C-35)"
        );
    }
    let rules = codeowners::parse(
        &std::fs::read_to_string(root.join(".github/CODEOWNERS")).unwrap_or_default(),
    );
    match codeowners::owners_of(&rules, &rel) {
        Some(r) if !r.owners.is_empty() => format!(
            "Locked file, held by {}: the agent proposes, the owner approves at merge (SR-2). Changing R, BP, Objective, prefLabel or architecture characteristics means asking first (BP-1, C-45); changing a choice needs a C row (SR-4)",
            r.owners.join(", ")
        ),
        _ => "The agent decides and fixes it; record the grounds (C-45, C-46)".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dap_an_theo_duong_dan() {
        let d = crate::testutil::dir(&[
            (".github/public-names.txt", "# x\nchoices.md\nsrc\n"),
            (".github/CODEOWNERS", "/choices.md @chu\n/src/x.rs\n"),
        ]);
        assert!(for_path(&d, "choices.md").starts_with("Locked file, held by @chu"));
        assert!(for_path(&d, "./src/a.rs").starts_with("The agent decides"));
        assert!(
            for_path(&d, "src\\x.rs").starts_with("The agent decides"),
            "luật không người giữ"
        );
        assert!(for_path(&d, "moi/a.md").contains("`moi`"));
        assert!(for_path(&d, "# x").contains("new name"));
    }

    #[test]
    fn dap_an_theo_sr() {
        let d = Dossier::from_texts(&[(
            "dk.md",
            "| ID | CQ | Input | Expected answer | Căn cứ |\n|---|---|---|---|---|\n| TC-18 | CQ-5 | Một tệp (SR-7 đỏ) | Tự sửa | C-6 |\n",
        )]);
        assert!(for_sr(&d, "SR-7")[0].starts_with("Tự sửa (grounds C-6; TC-18)"));
        assert!(for_sr(&d, "SR-9")[0].contains("C-45"));
    }
}
