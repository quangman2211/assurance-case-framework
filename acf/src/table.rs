//! Đọc bảng Markdown trong hồ sơ.
//!
//! Hồ sơ (problem space, Specification, `choices.md`) đều ghi bằng bảng, nên mọi
//! check của Proof 1 chỉ cần một cách đọc bảng. Không dùng thư viện Markdown:
//! bảng trong hồ sơ luôn một dòng một hàng, đọc theo dòng là đủ và không phải tải gì.

use std::path::{Path, PathBuf};

/// Một hàng của bảng, kèm chỗ để báo lỗi trỏ đúng dòng.
#[derive(Debug, Clone)]
pub struct Row {
    pub line: usize,
    pub cells: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Table {
    pub file: PathBuf,
    pub header: Vec<String>,
    pub rows: Vec<Row>,
}

impl Table {
    /// Vị trí cột theo tên. Tìm theo tên chứ không theo số thứ tự, vì cột có thể được
    /// chèn thêm (như cột Tradeoffs ở C-34) mà check không phải sửa.
    pub fn col(&self, name: &str) -> Option<usize> {
        self.header.iter().position(|h| h == name)
    }

    pub fn cell<'a>(&self, row: &'a Row, name: &str) -> &'a str {
        match self.col(name) {
            Some(i) => row.cells.get(i).map(String::as_str).unwrap_or(""),
            None => "",
        }
    }

    pub fn has_header(&self, names: &[&str]) -> bool {
        names.iter().all(|n| self.col(n).is_some())
    }
}

/// Tách một dòng bảng thành các ô. Bỏ qua `\|` vì đó là ký tự `|` nằm trong ô.
fn split_cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|').trim_end_matches('|');
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut prev = '\0';
    for ch in inner.chars() {
        if ch == '|' && prev != '\\' {
            cells.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(ch);
        }
        prev = ch;
    }
    cells.push(cur.trim().to_string());
    cells
}

fn is_separator(line: &str) -> bool {
    let t = line.trim();
    t.starts_with('|') && t.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// Mọi bảng trong một văn bản. Bảng là một khối dòng liền nhau bắt đầu bằng `|`,
/// dòng thứ hai là dòng gạch ngăn.
pub fn parse(file: &Path, text: &str) -> Vec<Table> {
    let lines: Vec<&str> = text.lines().collect();
    let mut tables = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let starts = lines[i].trim_start().starts_with('|')
            && i + 1 < lines.len()
            && is_separator(lines[i + 1]);
        if !starts {
            i += 1;
            continue;
        }
        let header = split_cells(lines[i]);
        let mut rows = Vec::new();
        let mut j = i + 2;
        while j < lines.len() && lines[j].trim_start().starts_with('|') {
            rows.push(Row {
                line: j + 1,
                cells: split_cells(lines[j]),
            });
            j += 1;
        }
        tables.push(Table {
            file: file.to_path_buf(),
            header,
            rows,
        });
        i = j;
    }
    tables
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_bang_va_dong() {
        let t = "chữ\n\n| ID | Tên |\n|---|---|\n| R-1 | a \\| b |\n| R-2 | c |\n\nhết";
        let tabs = parse(Path::new("x.md"), t);
        assert_eq!(tabs.len(), 1);
        assert_eq!(tabs[0].header, vec!["ID", "Tên"]);
        assert_eq!(tabs[0].rows.len(), 2);
        assert_eq!(tabs[0].rows[0].line, 5);
        assert_eq!(tabs[0].rows[0].cells[1], "a \\| b");
    }

    #[test]
    fn tim_cot_theo_ten() {
        let tabs = parse(Path::new("x.md"), "| A | B |\n|---|---|\n| 1 | 2 |");
        let t = &tabs[0];
        assert_eq!(t.cell(&t.rows[0], "B"), "2");
        assert_eq!(t.cell(&t.rows[0], "C"), "");
    }

    #[test]
    fn hai_bang_lien_tiep_tach_rieng() {
        let tabs = parse(
            Path::new("x.md"),
            "| A |\n|---|\n| 1 |\n\n| B |\n|---|\n| 2 |",
        );
        assert_eq!(tabs.len(), 2);
    }
}
