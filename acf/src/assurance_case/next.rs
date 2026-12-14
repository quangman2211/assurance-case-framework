//! `acf new <loại>`: mã kế tiếp còn trống của một loại dòng hồ sơ và một dòng mẫu đúng số cột.
//! Lệnh không ghi tệp: agent dán dòng vào chỗ của nó.

use crate::assurance_case::proof1::Dossier;
use crate::vertical_slice::status::place;

/// Số của mã `<kind>-<n>` ở ô đầu một dòng; `SL-2e` cho 2.
fn number(cell: &str, kind: &str) -> Option<u32> {
    let rest = cell.strip_prefix(kind)?.strip_prefix('-')?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// (chữ in ra, mã thoát). Dòng mẫu lấy cột của bảng chứa mã lớn nhất của loại ấy.
pub fn next(dir: &str, d: &Dossier, kind: &str) -> (Vec<String>, u8) {
    let best = d
        .tables
        .iter()
        .flat_map(|t| t.rows.iter().map(move |r| (t, r)))
        .filter_map(|(t, r)| Some((number(r.cells.first()?, kind)?, t, r)))
        .max_by_key(|(n, _, _)| *n);
    let Some((n, t, r)) = best else {
        return (vec![format!("{kind}: no table has codes like {kind}-n")], 1);
    };
    let code = format!("{kind}-{}", n + 1);
    let blanks = " |".repeat(t.header.len().saturating_sub(1));
    (
        vec![
            format!("{code} (after {} {})", place(dir, t, r), r.cells[0]),
            format!("| {} |", t.header.join(" | ")),
            format!("| {code} |{blanks}"),
        ],
        0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const CH: &str = "| ID | Choice | Type |\n|---|---|---|\n| C-2 | a | b |\n| C-10 | c | d |\n\n| ID | Source |\n|---|---|\n| C-3 | x |\n";
    const SP: &str =
        "| ID | Slice | Status |\n|---|---|---|\n| SL-2e | a | open |\n| SL-1 | b | closed |\n";

    fn run(kind: &str) -> (Vec<String>, u8) {
        let d = Dossier::from_texts(&[("choices.md", CH), ("spec.md", SP)]);
        next("ac", &d, kind)
    }

    #[test]
    fn sr58_ma_ke_tiep() {
        assert_eq!(
            run("C"),
            (
                vec![
                    "C-11 (after ac/choices.md:4 C-10)".to_string(),
                    "| ID | Choice | Type |".to_string(),
                    "| C-11 | | |".to_string(),
                ],
                0
            )
        );
        let (out, code) = run("SL");
        assert_eq!(code, 0);
        assert_eq!(out[0], "SL-3 (after ac/spec.md:3 SL-2e)");
        assert_eq!(out[2], "| SL-3 | | |");
    }

    #[test]
    fn sr58_loai_la() {
        assert_eq!(
            run("CH"),
            (vec!["CH: no table has codes like CH-n".to_string()], 1)
        );
        assert_eq!(run("S").1, 1);
        assert_eq!(number("C-x", "C"), None);
        assert_eq!(number("C7", "C"), None);
    }
}
