//! SR-13, documentation debt "tài liệu lỗi thời" (D-23, C-84): câu ảnh chụp trạng thái.
//!
//! Một mục tả tình hình repo lúc viết ("Status:", "## Trạng thái (11/12/2026)") đúng hôm viết
//! rồi cũ đi mà không check nào đỏ: "Prose has no red state." (*Vibe Coding Architecture at
//! Scale*, `isbn-9781808654916` mục 81 đoạn 9). Cách sửa là để tài liệu trỏ tới chỗ máy giữ
//! (bảng ánh xạ, hồ sơ), vì link thì D-18 giữ được: "maximize the fraction of each document
//! that something can check" (như trên, đoạn 10).
//!
//! Chỉ bắt nhãn trạng thái ở tiêu đề markdown hoặc nhãn in đậm đầu dòng, để không báo nhầm
//! câu thường như "SR chưa có check thì…". Câu sai viết kiểu khác do cold read tài liệu bắt
//! (SR-33). Không xét `drafts/` (nháp có ngày, sẽ xoá) và khối mã.

use crate::proof1::{Finding, Level};

/// Nhãn trạng thái, viết thường.
const LABELS: &[&str] = &[
    "status",
    "current status",
    "current state",
    "trạng thái",
    "hiện trạng",
    "tình trạng",
];

/// Nhãn của một dòng: chữ tiêu đề markdown, hoặc chữ in đậm đầu dòng; bỏ dấu `:` và phần
/// `(…)` ở cuối, viết thường.
fn label(line: &str) -> Option<String> {
    let t = line.trim_start();
    let raw = if t.starts_with('#') {
        let rest = t.trim_start_matches('#');
        if !rest.starts_with(' ') {
            return None;
        }
        rest.to_string()
    } else {
        t.strip_prefix("**")?.split("**").next()?.to_string()
    };
    let mut s = raw.trim().trim_end_matches(':').trim().to_string();
    if s.ends_with(')') {
        if let Some(i) = s.rfind('(') {
            s.truncate(i);
        }
    }
    Some(s.trim().trim_end_matches(':').trim().to_lowercase())
}

/// Các dòng (đếm từ 1) mang nhãn trạng thái, ngoài khối mã.
pub fn snapshot_lines(text: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut fenced = false;
    for (i, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if label(line).is_some_and(|l| LABELS.contains(&l.as_str())) {
            out.push(i + 1);
        }
    }
    out
}

pub fn sr13_snapshots(files: &[(String, Option<String>)]) -> Vec<Finding> {
    let mut out = Vec::new();
    for (path, text) in files {
        if !path.ends_with(".md") || path.starts_with("drafts/") {
            continue;
        }
        let Some(text) = text.as_deref() else {
            continue;
        };
        for line in snapshot_lines(text) {
            out.push(Finding {
                sr: "SR-13",
                file: path.into(),
                line,
                level: Level::Red,
                msg: "status snapshot: a status label goes stale silently; point to where the \
                      machine keeps the state instead (D-23)"
                    .into(),
                fix: None,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nhan_trang_thai() {
        let t = "# Title\n**Status:** x\n## Trạng thái (11/12/2026)\n```\n## Status\n```\n\
                 ### Current state\n**Tình trạng**: y\n#Status\nStatus: z\n## Status of SR-4\n\
                 **Note:** a\n";
        assert_eq!(snapshot_lines(t), vec![2, 3, 7, 8]);
    }

    #[test]
    fn nhan_tach_dung() {
        assert_eq!(label("## Hiện trạng:").as_deref(), Some("hiện trạng"));
        assert_eq!(label("  **Status (x)**").as_deref(), Some("status"));
        assert_eq!(label("## a (b) c").as_deref(), Some("a (b) c"));
        assert_eq!(label("plain"), None);
        assert_eq!(label("#x"), None);
    }

    #[test]
    fn bo_qua_nhap_va_tep_khac() {
        let files = vec![
            ("drafts/a.md".to_string(), Some("## Status\n".to_string())),
            ("a.rs".to_string(), Some("## Status\n".to_string())),
            ("b.md".to_string(), None),
            (
                "README.md".to_string(),
                Some("x\n**Status:** y\n".to_string()),
            ),
        ];
        let f = sr13_snapshots(&files);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].file, std::path::PathBuf::from("README.md"));
        assert_eq!(f[0].line, 2);
        assert_eq!(f[0].sr, "SR-13");
        assert!(matches!(f[0].level, Level::Red));
    }
}
