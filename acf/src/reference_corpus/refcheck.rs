//! SR-41: câu trích có địa chỉ trong reference corpus được hỏi lại nguồn (C-92).

use crate::assurance_case::proof1::{Dossier, Finding, Level};
use crate::reference_corpus::reference::Verdict;
use std::path::PathBuf;

/// Một địa chỉ: (mã, mục, đoạn).
pub type Addr = (String, usize, usize);

/// Một câu trích: (dòng, câu, các địa chỉ).
pub type Citation = (usize, String, Vec<Addr>);

/// Đọc một địa chỉ `<mã> section <mục> paragraph <đoạn>`; mã có thể nằm trong `` ` ``.
pub fn parse_addr(s: &str) -> Option<Addr> {
    let w: Vec<&str> = s.split(' ').collect();
    if w.len() != 5 || w[1] != "section" || w[3] != "paragraph" {
        return None;
    }
    let id = w[0]
        .strip_prefix('`')
        .and_then(|x| x.strip_suffix('`'))
        .unwrap_or(w[0]);
    let num = |x: &str| {
        x.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| x.parse().ok())
            .flatten()
    };
    crate::reference_corpus::reference::valid_id(id).then_some(())?;
    Some((id.to_string(), num(w[2])?, num(w[4])?))
}

/// Mọi câu trích đúng mẫu trong một tệp `.md`; bỏ qua khối code và code span.
pub fn citations(text: &str) -> Vec<Citation> {
    let mut out = Vec::new();
    let mut fence = false;
    for (i, line) in text.lines().enumerate() {
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let mut from = 0;
        while let Some(k) = ["\" (", "\u{201d} ("]
            .iter()
            .filter_map(|m| line[from..].find(m))
            .min()
            .map(|k| k + from)
        {
            let curly = line[k..].starts_with('\u{201d}');
            let open = if curly { '\u{201c}' } else { '"' };
            let start = k + if curly { 3 } else { 1 } + 2;
            from = start;
            let Some(end) = line[start..].find(')') else {
                break;
            };
            let Some(q) = line[..k].rfind(open) else {
                continue;
            };
            if line[..q].matches('`').count() % 2 == 1 {
                continue;
            }
            let addrs: Option<Vec<Addr>> = line[start..start + end]
                .split("; ")
                .map(parse_addr)
                .collect();
            if let Some(addrs) = addrs {
                out.push((i + 1, line[q + open.len_utf8()..k].to_string(), addrs));
            }
        }
    }
    out
}

/// Từ ở cột Codes của Unknowns, để miễn (C-37).
fn exempt_words(d: &Dossier) -> Vec<String> {
    d.tables
        .iter()
        .filter(|t| t.col("Codes").is_some() && t.col("Unknown (TBD/TBR)").is_some())
        .flat_map(|t| t.rows.iter().map(move |r| t.cell(r, "Codes").to_string()))
        .flat_map(|c| {
            c.split(|ch: char| !(ch.is_alphanumeric() || matches!(ch, '-' | '.' | '_')))
                .filter(|w| !w.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Mã của dòng bảng chứa câu trích, nếu dòng là một dòng bảng.
fn row_id(line: &str) -> Option<String> {
    let t = line.trim();
    t.strip_prefix('|')
        .and_then(|r| r.split('|').next())
        .map(|c| c.trim().trim_matches('`').to_string())
        .filter(|c| !c.is_empty())
}

/// Hàm hỏi nguồn một địa chỉ.
pub type Ask<'a> = dyn FnMut(&str, usize, usize, &str) -> Result<Verdict, String> + 'a;

/// Nguồn mà SR-41 hỏi.
pub enum Mode {
    /// Kho trong repo: sai thì đỏ.
    Blocking,
    /// Chương trình ngoài: sai chỉ báo.
    Report,
    /// Chưa có nguồn: mỗi câu trích chỉ báo.
    None,
}

/// `verify` trả lời một địa chỉ; lỗi (cấu hình, chương trình hỏng) thì `Err`.
pub fn sr41(
    d: &Dossier,
    files: &[(String, Option<String>)],
    mode: Mode,
    verify: &mut Ask,
) -> Result<Vec<Finding>, String> {
    let exempt = exempt_words(d);
    let mut out = Vec::new();
    for (path, text) in files {
        let Some(text) = text.as_deref().filter(|_| path.ends_with(".md")) else {
            continue;
        };
        let lines: Vec<&str> = text.lines().collect();
        for (line, quote, addrs) in citations(text) {
            let f = |level, msg: String| Finding {
                sr: "SR-41",
                file: PathBuf::from(path),
                line,
                level,
                msg,
                fix: None,
            };
            let shown: Vec<String> = addrs
                .iter()
                .map(|(i, s, p)| crate::reference_corpus::reference::address(i, *s, *p))
                .collect();
            if matches!(mode, Mode::None) {
                out.push(f(
                    Level::Exempt,
                    format!(
                        "\"{quote}\" ({}) not checked: no reference source",
                        shown.join("; ")
                    ),
                ));
                continue;
            }
            let mut verdicts = Vec::new();
            for (id, s, p) in &addrs {
                verdicts.push(verify(id, *s, *p, &quote)?);
            }
            if verdicts.contains(&Verdict::Match) {
                continue;
            }
            let why = if verdicts.iter().all(|v| *v == Verdict::NoAddress) {
                format!(
                    "{} does not exist in the reference source",
                    shown.join("; ")
                )
            } else {
                format!("\"{quote}\" is not in {}", shown.join("; "))
            };
            let freed = addrs.iter().any(|(id, _, _)| exempt.contains(id))
                || row_id(lines[line - 1]).is_some_and(|r| exempt.contains(&r));
            let level = match mode {
                Mode::Blocking if !freed => Level::Red,
                _ => Level::Exempt,
            };
            out.push(f(level, why));
        }
    }
    Ok(out)
}

/// Ngày (năm, tháng, ngày) của số ngày tính từ 1970-01-01 (lịch Gregory kéo dài).
pub fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// Ngày UTC hôm nay, dạng `YYYY-MM-DD`.
pub fn today_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (y, m, d) = civil((secs / 86_400) as i64);
    format!("{y:04}-{m:02}-{d:02}")
}

/// CODEOWNERS có dòng khoá thư mục kho không: mẫu đầu `/<kho>/` hay `/<kho>/**`.
pub fn locks(codeowners: &str, refdir: &str) -> bool {
    let a = format!("/{refdir}/");
    let b = format!("/{refdir}/**");
    codeowners
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .filter_map(|l| l.split_whitespace().next())
        .any(|p| p == a || p == b)
}

/// SR-42: có kho và có CODEOWNERS mà kho không bị khoá thì đỏ, trừ khi còn hạn mở khoá.
pub fn sr42(
    refdir: &str,
    owners: Option<(&str, &str)>,
    until: Option<&str>,
    today: &str,
) -> Option<Finding> {
    let (path, text) = owners?;
    if locks(text, refdir) {
        return None;
    }
    // Tài khoản chủ dự án: lấy từ dòng đầu có chủ trong CODEOWNERS.
    let owner = text
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .find_map(|l| l.split_whitespace().nth(1))
        .unwrap_or("@<owner>");
    let line = format!("\"/{refdir}/ {owner}\"");
    let f = |level, msg, fix| Finding {
        sr: "SR-42",
        file: PathBuf::from(path),
        line: 1,
        level,
        msg,
        fix: Some(fix),
    };
    Some(match until {
        Some(u) if today <= u => f(
            Level::Exempt,
            format!("references unlocked until {u}"),
            format!("none needed until {u}; by then the owner adds the line {line} back to {path}"),
        ),
        Some(u) => f(
            Level::Red,
            format!("`/{refdir}/` is unlocked and the unlock date {u} has passed: lock it again in {path}"),
            format!("the owner adds the line {line} back to {path}, or the owner sets a later references_unlocked_until in acf.toml (both are owner files)"),
        ),
        None => f(
            Level::Red,
            format!("`/{refdir}/` is not locked in {path} and acf.toml has no `references_unlocked_until`"),
            format!("the owner adds the line {line} to {path}, or the owner sets references_unlocked_until = \"YYYY-MM-DD\" in acf.toml (both are owner files)"),
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table;
    use std::path::Path;

    #[test]
    fn doc_dia_chi() {
        assert_eq!(
            parse_addr("ddd section 3 paragraph 2"),
            Some(("ddd".into(), 3, 2))
        );
        assert_eq!(
            parse_addr("`isbn-1` section 0 paragraph 10"),
            Some(("isbn-1".into(), 0, 10))
        );
        for bad in [
            "ddd section 3",
            "ddd sec 3 paragraph 2",
            "ddd section x paragraph 2",
            "ddd section 3 paragraph +2",
            "a b section 3 paragraph 2",
            "ddd section 3 para 2",
            "ddd  section 3 paragraph 2",
            "`ddd section 3 paragraph 2",
            "é section 1 paragraph 1",
        ] {
            assert_eq!(parse_addr(bad), None, "{bad}");
        }
    }

    #[test]
    fn tim_cau_trich() {
        let t = "a \"one\" (ddd section 1 paragraph 2) and \u{201c}two\u{201d} (`b` section 0 paragraph 1; ddd section 2 paragraph 1).\n`\"code\" (ddd section 1 paragraph 1)`\n\"sr23\" (choices.md#C-1)\n```\n\"fenced\" (ddd section 1 paragraph 1)\n```\n\"after\" (ddd section 1 paragraph 1)\n\"open\" (ddd section 1 paragraph 1";
        let c = citations(t);
        assert_eq!(
            c,
            vec![
                (1, "one".to_string(), vec![("ddd".to_string(), 1, 2)]),
                (
                    1,
                    "two".to_string(),
                    vec![("b".to_string(), 0, 1), ("ddd".to_string(), 2, 1)]
                ),
                (7, "after".to_string(), vec![("ddd".to_string(), 1, 1)]),
            ]
        );
        assert!(citations("x\" (ddd section 1 paragraph 1)").is_empty());
    }

    fn dossier(codes: &str) -> Dossier {
        let t = format!(
            "| Codes | Unknown (TBD/TBR) | Answered by |\n|---|---|---|\n| {codes} | x | y |\n"
        );
        Dossier {
            tables: table::parse(Path::new("dk.md"), &t),
        }
    }

    fn files() -> Vec<(String, Option<String>)> {
        vec![
            ("a.md".into(), Some("ok \"good\" (ddd section 1 paragraph 1)\n| K-9 | \"bad\" (ddd section 1 paragraph 1) |\n\"gone\" (ddd section 9 paragraph 1; x section 1 paragraph 1)\n\"either\" (x section 1 paragraph 1; ddd section 1 paragraph 1)".into())),
            ("b.txt".into(), Some("\"bad\" (ddd section 1 paragraph 1)".into())),
            ("c.md".into(), None),
        ]
    }

    fn fake(id: &str, s: usize, p: usize, q: &str) -> Result<Verdict, String> {
        Ok(match (id, s, p) {
            ("ddd", 1, 1) if q == "good" || q == "either" => Verdict::Match,
            ("ddd", 1, 1) => Verdict::NoMatch,
            _ => Verdict::NoAddress,
        })
    }

    fn levels(r: Vec<Finding>) -> Vec<(Level, usize, String)> {
        r.into_iter().map(|f| (f.level, f.line, f.msg)).collect()
    }

    #[test]
    fn chan_voi_kho_trong_repo() {
        let r = levels(sr41(&dossier(""), &files(), Mode::Blocking, &mut fake).unwrap());
        assert_eq!(
            r,
            vec![
                (Level::Red, 2, "\"bad\" is not in ddd section 1 paragraph 1".into()),
                (Level::Red, 3, "ddd section 9 paragraph 1; x section 1 paragraph 1 does not exist in the reference source".into()),
            ]
        );
        let r = levels(sr41(&dossier("K-9, `x`"), &files(), Mode::Blocking, &mut fake).unwrap());
        assert!(r.iter().all(|(l, _, _)| *l == Level::Exempt), "{r:?}");
        let r = levels(sr41(&dossier("ddd"), &files(), Mode::Blocking, &mut fake).unwrap());
        assert_eq!(r[0].0, Level::Exempt);
        let r = levels(sr41(&dossier("K-1"), &files(), Mode::Blocking, &mut fake).unwrap());
        assert_eq!(r[0].0, Level::Red);
    }

    #[test]
    fn chi_bao_voi_nguon_ngoai_va_khi_chua_co_nguon() {
        let r = levels(sr41(&dossier(""), &files(), Mode::Report, &mut fake).unwrap());
        assert_eq!(r.len(), 2);
        assert!(r.iter().all(|(l, _, _)| *l == Level::Exempt));
        let mut never = |_: &str, _: usize, _: usize, _: &str| -> Result<Verdict, String> {
            panic!("no source")
        };
        let r = levels(sr41(&dossier(""), &files(), Mode::None, &mut never).unwrap());
        assert_eq!(r.len(), 4);
        assert_eq!(
            r[0],
            (
                Level::Exempt,
                1,
                "\"good\" (ddd section 1 paragraph 1) not checked: no reference source".into()
            )
        );
        let mut broken = |_: &str, _: usize, _: usize, _: &str| -> Result<Verdict, String> {
            Err("boom".into())
        };
        assert_eq!(
            sr41(&dossier(""), &files(), Mode::Report, &mut broken).err(),
            Some("boom".into())
        );
        assert_eq!(row_id("  | `K-1` | x |"), Some("K-1".into()));
        assert_eq!(row_id("| | x |"), None);
        assert_eq!(row_id("text"), None);
    }

    #[test]
    fn ngay_utc() {
        for (n, want) in [
            (0, (1970, 1, 1)),
            (-1, (1969, 12, 31)),
            (59, (1970, 3, 1)),
            (11016, (2000, 2, 29)),
            (11017, (2000, 3, 1)),
            (-25508, (1900, 3, 1)),
            (47540, (2100, 2, 28)),
            (47541, (2100, 3, 1)),
            (20800, (2026, 12, 13)),
            (20088, (2024, 12, 31)),
            (19388, (2023, 1, 31)),
            (-719162, (1, 1, 1)),
            (-719468, (0, 3, 1)),
            (-719469, (0, 2, 29)),
            (2932896, (9999, 12, 31)),
        ] {
            assert_eq!(civil(n), want, "{n}");
        }
        let t = today_utc();
        assert!(crate::config::date(&t) && t.as_str() > "2026-01-01", "{t}");
    }

    #[test]
    fn khoa_kho() {
        let co = "# x\n/acf.toml @an\n/references/ @an\n";
        assert!(locks(co, "references"));
        assert!(locks("/references/** @an", "references"));
        assert!(!locks(
            "# /references/ @an\n/references @an\n/refs/ @an",
            "references"
        ));
        assert!(!locks("", "references"));
        assert!(sr42("references", Some(("CODEOWNERS", co)), None, "2026-12-13").is_none());
        assert!(
            sr42("references", None, None, "2026-12-13").is_none(),
            "no CODEOWNERS: nothing to check"
        );
        let open = Some((".github/CODEOWNERS", "/acf.toml @an\n"));
        let f = sr42("references", open, None, "2026-12-13").unwrap();
        assert_eq!(
            (f.level, f.file.clone()),
            (Level::Red, PathBuf::from(".github/CODEOWNERS"))
        );
        assert!(
            f.msg.contains("no `references_unlocked_until`"),
            "{}",
            f.msg
        );
        let f = sr42("references", open, Some("2026-12-13"), "2026-12-13").unwrap();
        assert_eq!(
            (f.level, f.msg.as_str()),
            (Level::Exempt, "references unlocked until 2026-12-13")
        );
        let f = sr42("references", open, Some("2026-12-12"), "2026-12-13").unwrap();
        assert_eq!(f.level, Level::Red);
        assert!(f.msg.contains("has passed"), "{}", f.msg);
    }

    #[test]
    fn sr43_fix_sr42() {
        let open = Some(("CODEOWNERS", "# owners file\n/acf.toml @an\n"));
        let fix = |o, u| sr42("references", o, u, "2026-12-13").unwrap().fix.unwrap();
        assert_eq!(
            fix(open, None),
            "the owner adds the line \"/references/ @an\" to CODEOWNERS, or the owner sets references_unlocked_until = \"YYYY-MM-DD\" in acf.toml (both are owner files)"
        );
        assert_eq!(
            fix(open, Some("2026-12-12")),
            "the owner adds the line \"/references/ @an\" back to CODEOWNERS, or the owner sets a later references_unlocked_until in acf.toml (both are owner files)"
        );
        assert_eq!(
            fix(open, Some("2026-12-13")),
            "none needed until 2026-12-13; by then the owner adds the line \"/references/ @an\" back to CODEOWNERS"
        );
        assert_eq!(
            fix(Some(("CODEOWNERS", "")), None),
            "the owner adds the line \"/references/ @<owner>\" to CODEOWNERS, or the owner sets references_unlocked_until = \"YYYY-MM-DD\" in acf.toml (both are owner files)"
        );
    }
}
