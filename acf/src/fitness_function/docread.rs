//! Cold read tài liệu. Dựng lời giao cố định cho một phiên agent mới
//!: đọc các tệp hướng dẫn, đối chiếu từng khẳng định về repo với tệp thật, báo câu
//! đã cũ. Phần đọc hiểu là của agent nên không tất định; đỏ chỉ báo, không chặn merge,
//! như C-15 cho phần đo không tất định. Phần tất định ở đây: lời giao và danh sách tệp được
//! đối chiếu, để mọi lần chạy giao cùng một việc.

/// Tệp được đọc: tệp mà agent và người đọc trước tiên, nên câu cũ ở đó tốn nhất.
/// `AGENTS.md` là tệp dặn chung cho mọi agent; `CLAUDE.md` thường chỉ nạp nó (C-148).
pub const DOCS: &[&str] = &["README.md", "AGENTS.md", "CLAUDE.md"];

/// Lời giao cho phiên agent mới. `present` là các tệp trong `DOCS` có thật trong repo.
pub fn prompt(present: &[&str]) -> String {
    let mut s = String::from(
        "Documentation cold read (SR-33). You are a fresh session with no prior context.\n\
         Read each file below. For every sentence that states a fact about this repository \
         (a file, folder, command, check, code such as SR-n or C-n, a count, or what exists \
         or does not exist yet), check it against the files in the repository.\n\
         Report only sentences that are false now. One line each:\n\
         STALE <file>:<line> | <the sentence> | <the file or command that shows it is false>\n\
         End with one line: `<n> stale`. Do not edit any file.\n\nFiles:\n",
    );
    for d in present {
        s.push_str("- ");
        s.push_str(d);
        s.push('\n');
    }
    s
}

/// Số câu cũ trong báo cáo của phiên đó: số dòng bắt đầu bằng `STALE `.
pub fn stale_count(report: &str) -> usize {
    report
        .lines()
        .filter(|l| l.trim_start().starts_with("STALE "))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loi_giao_liet_ke_tep() {
        let p = prompt(&["README.md"]);
        assert!(p.starts_with("Documentation cold read (SR-33)."));
        assert!(p.ends_with("Files:\n- README.md\n"));
        assert!(p.contains("STALE <file>:<line>"));
        assert!(prompt(&[]).ends_with("Files:\n"));
    }

    #[test]
    fn dem_cau_cu() {
        let r = "STALE README.md:24 | a | b\n  STALE CLAUDE.md:3 | c | d\nnot STALE x\n2 stale\n";
        assert_eq!(stale_count(r), 2);
        assert_eq!(stale_count("0 stale\n"), 0);
    }
}
