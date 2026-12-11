//! SR-5, phần tất định: với một vi phạm do check báo (mã SR) hay một đường dẫn, trả lời ai
//! được quyết, và agent tự sửa được hay phải hỏi chủ dự án (CQ-1, CQ-5, C-45). Câu hỏi viết
//! bằng câu tự do đi qua adapter agent và chỉ báo (C-30), không nằm ở đây.

#[path = "bin/guard/codeowners.rs"]
#[allow(dead_code)]
mod codeowners;

use crate::proof1::Dossier;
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
                "{} (căn cứ {}; {})",
                t.cell(r, "Expected answer"),
                t.cell(r, "Căn cứ"),
                t.cell(r, "ID")
            )
        })
        .collect();
    if out.is_empty() {
        out.push("Tự sửa nếu suy ra được từ R, BP, K hay C đã có (ghi mã làm căn cứ); hỏi nếu phải đổi một điều BP-1 liệt kê (C-45)".into());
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
            "Hỏi chủ dự án: `{top}` là tên mới ở gốc repo, chạm BP-1 (tên công khai) (TC-19, C-35)"
        );
    }
    let rules = codeowners::parse(
        &std::fs::read_to_string(root.join(".github/CODEOWNERS")).unwrap_or_default(),
    );
    match codeowners::owners_of(&rules, &rel) {
        Some(r) if !r.owners.is_empty() => format!(
            "Tệp khoá, do {} giữ: agent đề xuất, chủ dự án duyệt ở merge (SR-2). Đổi R, BP, Objective, prefLabel hay đặc tính kiến trúc thì hỏi trước (BP-1, C-45); đổi một lựa chọn thì cần dòng C (SR-4)",
            r.owners.join(", ")
        ),
        _ => "Agent tự quyết và tự sửa; ghi căn cứ (C-45, C-46)".into(),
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
        assert!(for_path(&d, "choices.md").starts_with("Tệp khoá, do @chu"));
        assert!(for_path(&d, "./src/a.rs").starts_with("Agent tự quyết"));
        assert!(
            for_path(&d, "src\\x.rs").starts_with("Agent tự quyết"),
            "luật không người giữ"
        );
        assert!(for_path(&d, "moi/a.md").contains("`moi`"));
        assert!(for_path(&d, "# x").contains("tên mới"));
    }

    #[test]
    fn dap_an_theo_sr() {
        let d = Dossier::from_texts(&[(
            "dk.md",
            "| ID | CQ | Input | Expected answer | Căn cứ |\n|---|---|---|---|---|\n| TC-18 | CQ-5 | Một tệp (SR-7 đỏ) | Tự sửa | C-6 |\n",
        )]);
        assert!(for_sr(&d, "SR-7")[0].starts_with("Tự sửa (căn cứ C-6; TC-18)"));
        assert!(for_sr(&d, "SR-9")[0].contains("C-45"));
    }
}
