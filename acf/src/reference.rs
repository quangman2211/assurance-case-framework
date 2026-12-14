//! Gói nguồn (SL-2c; C-91 tới C-94): kho cục bộ (SR-39) và ba lệnh của giao kèo (SR-38).

use std::collections::BTreeMap;
use std::path::Path;

/// Một tài liệu: các mục, mỗi mục các đoạn, mỗi đoạn các dòng. Mục 0 là chữ trước tiêu đề đầu tiên.
pub type Sections = Vec<Vec<Vec<String>>>;

pub struct Store {
    pub docs: BTreeMap<String, Sections>,
    /// Tệp bị bỏ qua, kèm lý do.
    pub skipped: Vec<String>,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Verdict {
    Match,
    NoMatch,
    NoAddress,
}

impl Verdict {
    pub fn word(self) -> &'static str {
        match self {
            Verdict::Match => "match",
            Verdict::NoMatch => "no match",
            Verdict::NoAddress => "no address",
        }
    }
}

pub fn address(id: &str, s: usize, p: usize) -> String {
    format!("{id} section {s} paragraph {p}")
}

/// Mã hợp lệ: chữ cái Latin, chữ số, `.`, `_`, `-`.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// Dòng tiêu đề kiểu ATX: không thụt lề, một tới sáu `#`, rồi dấu cách hay hết dòng.
fn is_heading(line: &str) -> bool {
    let n = line.chars().take_while(|&c| c == '#').count();
    (1..=6).contains(&n) && matches!(line[n..].chars().next(), None | Some(' '))
}

/// Dòng rào khối code: ```` ``` ```` hay `~~~` (thụt tối đa ba dấu cách).
fn fence(line: &str) -> Option<char> {
    let t = line.trim_start_matches(' ');
    if line.len() - t.len() > 3 {
        return None;
    }
    ["```", "~~~"]
        .iter()
        .find(|f| t.starts_with(*f))
        .and_then(|f| f.chars().next())
}

/// Chia một tệp thành mục và đoạn (SR-39).
pub fn parse(text: &str) -> Sections {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut secs: Sections = vec![Vec::new()];
    let mut cur: Vec<String> = Vec::new();
    let mut in_fence: Option<char> = None;
    for raw in text.lines() {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if in_fence.is_none() && is_heading(line) {
            if !cur.is_empty() {
                secs.last_mut().unwrap().push(std::mem::take(&mut cur));
            }
            secs.push(Vec::new());
            continue;
        }
        if let Some(f) = fence(line) {
            in_fence = match in_fence {
                None => Some(f),
                Some(open) if open == f => None,
                other => other,
            };
        }
        if line.trim().is_empty() {
            if !cur.is_empty() {
                secs.last_mut().unwrap().push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(line.to_string());
        }
    }
    if !cur.is_empty() {
        secs.last_mut().unwrap().push(cur);
    }
    secs
}

/// Đọc kho ở `dir`. Lỗi (không có thư mục, hai tệp cùng mã) thì trả lý do.
pub fn load(dir: &Path) -> Result<Store, String> {
    let entries =
        std::fs::read_dir(dir).map_err(|_| format!("no reference folder `{}`", dir.display()))?;
    let mut docs = BTreeMap::new();
    let mut seen: BTreeMap<String, String> = BTreeMap::new();
    let mut skipped = Vec::new();
    let mut names: Vec<_> = entries
        .flatten()
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    for name in names {
        if name.starts_with('.') {
            continue;
        }
        let Some((id, ext)) = name.rsplit_once('.') else {
            continue;
        };
        if !matches!(ext.to_lowercase().as_str(), "md" | "txt") {
            continue;
        }
        if !valid_id(id) {
            skipped.push(format!(
                "{name}: name has characters other than A-Z, a-z, 0-9, `.`, `_`, `-`"
            ));
            continue;
        }
        let Ok(text) = std::fs::read_to_string(dir.join(&name)) else {
            skipped.push(format!("{name}: not UTF-8"));
            continue;
        };
        if let Some(other) = seen.insert(id.to_lowercase(), name.clone()) {
            return Err(format!("two files have the same id: {other}, {name}"));
        }
        docs.insert(id.to_string(), parse(&text));
    }
    Ok(Store { docs, skipped })
}

/// Gộp mọi dãy khoảng trắng thành một dấu cách, cắt hai đầu.
pub fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Store {
    pub fn paragraph(&self, id: &str, s: usize, p: usize) -> Option<&[String]> {
        let para = self.docs.get(id)?.get(s)?.get(p.checked_sub(1)?)?;
        Some(para)
    }

    /// SR-38 `verify`.
    pub fn verify(&self, id: &str, s: usize, p: usize, quote: &str) -> Verdict {
        let Some(para) = self.paragraph(id, s, p) else {
            return Verdict::NoAddress;
        };
        let q = collapse(&crate::nfc::nfc(quote));
        if !q.is_empty() && collapse(&crate::nfc::nfc(&para.join("\n"))).contains(&q) {
            Verdict::Match
        } else {
            Verdict::NoMatch
        }
    }

    /// SR-38 `search`: các dòng `<địa chỉ>: <trích>`, tối đa 20.
    pub fn search(&self, words: &[String]) -> Vec<String> {
        let words: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
        let mut hits: Vec<(usize, usize, &str, usize, usize, String)> = Vec::new();
        for (id, secs) in &self.docs {
            for (s, paras) in secs.iter().enumerate() {
                for (i, para) in paras.iter().enumerate() {
                    let text = para.join("\n");
                    let low = text.to_lowercase();
                    let counts: Vec<usize> = words
                        .iter()
                        .map(|w| low.matches(w.as_str()).count())
                        .collect();
                    let distinct = counts.iter().filter(|&&c| c > 0).count();
                    if distinct > 0 {
                        hits.push((distinct, counts.iter().sum(), id, s, i + 1, excerpt(&text)));
                    }
                }
            }
        }
        hits.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then(b.1.cmp(&a.1))
                .then(a.2.cmp(b.2))
                .then(a.3.cmp(&b.3))
                .then(a.4.cmp(&b.4))
        });
        hits.into_iter()
            .take(20)
            .map(|(_, _, id, s, p, ex)| format!("{}: {ex}", address(id, s, p)))
            .collect()
    }
}

/// 50 từ đầu, nối bằng một dấu cách; bị cắt thì thêm ` …`.
pub fn excerpt(text: &str) -> String {
    let w: Vec<&str> = text.split_whitespace().collect();
    let head = w[..w.len().min(50)].join(" ");
    if w.len() > 50 {
        head + " …"
    } else {
        head
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = "\u{feff}Intro line\r\nstill intro\r\n\r\n# One\r\n\r\nFirst  para\nof one.\n   \nSecond para.\n#hashtag stays text\n\n```\n# not a heading\n\ncode\n```\n## Two\nOnly para in two.\n####### seven is text\n";

    #[test]
    fn chia_muc_doan() {
        let s = parse(DOC);
        assert_eq!(s.len(), 3);
        assert_eq!(
            s[0],
            vec![vec!["Intro line".to_string(), "still intro".into()]]
        );
        assert_eq!(s[1][0], vec!["First  para".to_string(), "of one.".into()]);
        assert_eq!(
            s[1][1],
            vec!["Second para.".to_string(), "#hashtag stays text".into()]
        );
        assert_eq!(s[1][2], vec!["```".to_string(), "# not a heading".into()]);
        assert_eq!(s[1][3], vec!["code".to_string(), "```".into()]);
        assert_eq!(
            s[2],
            vec![vec![
                "Only para in two.".to_string(),
                "####### seven is text".into()
            ]]
        );
        assert_eq!(parse("#\nx\n~~~\n```\n# h\n~~~\n# real\ny")[1..].len(), 2);
        assert!(
            is_heading("# a") && is_heading("######") && !is_heading(" # a") && !is_heading("#a")
        );
        assert_eq!(fence("   ```"), Some('`'));
        assert_eq!(fence("    ```"), None);
        assert_eq!(fence("~~~x"), Some('~'));
        assert!(parse("").len() == 1 && parse("")[0].is_empty());
    }

    fn store() -> Store {
        let mut docs = BTreeMap::new();
        docs.insert("ddd".to_string(), parse(DOC));
        docs.insert(
            "b".to_string(),
            parse("Para one about Core.\n\ncore core here"),
        );
        Store {
            docs,
            skipped: Vec::new(),
        }
    }

    #[test]
    fn kiem_cau_nfc() {
        // C-95: sách dạng tổ hợp (NFD), câu dạng dựng sẵn (NFC), và ngược lại.
        let mut docs = BTreeMap::new();
        docs.insert(
            "v".to_string(),
            parse("Tie\u{302}\u{301}ng Vie\u{323}\u{302}t co\u{301} da\u{302}\u{301}u."),
        );
        docs.insert("w".to_string(), parse("Tiếng Việt có dấu."));
        let st = Store {
            docs,
            skipped: Vec::new(),
        };
        assert_eq!(st.verify("v", 0, 1, "Tiếng Việt có dấu"), Verdict::Match);
        assert_eq!(
            st.verify("w", 0, 1, "Vie\u{302}\u{323}t co\u{301}"),
            Verdict::Match
        );
        assert_eq!(st.verify("w", 0, 1, "Tiếng Viet"), Verdict::NoMatch);
    }

    #[test]
    fn kiem_cau() {
        let st = store();
        assert_eq!(st.verify("ddd", 1, 1, " para\n  of "), Verdict::Match);
        assert_eq!(st.verify("ddd", 1, 1, "First para of one."), Verdict::Match);
        assert_eq!(st.verify("ddd", 1, 1, "first para"), Verdict::NoMatch);
        assert_eq!(st.verify("ddd", 1, 1, "   "), Verdict::NoMatch);
        assert_eq!(st.verify("ddd", 1, 0, "x"), Verdict::NoAddress);
        assert_eq!(st.verify("ddd", 1, 5, "x"), Verdict::NoAddress);
        assert_eq!(st.verify("ddd", 9, 1, "x"), Verdict::NoAddress);
        assert_eq!(st.verify("DDD", 1, 1, "First"), Verdict::NoAddress);
        assert_eq!(st.verify("ddd", 0, 1, "Intro line still"), Verdict::Match);
        assert_eq!(Verdict::NoAddress.word(), "no address");
        assert_eq!(Verdict::Match.word(), "match");
        assert_eq!(Verdict::NoMatch.word(), "no match");
    }

    #[test]
    fn tim() {
        let st = store();
        let r = st.search(&["CORE".into(), "para".into()]);
        assert_eq!(r[0], "b section 0 paragraph 1: Para one about Core.");
        assert_eq!(r[1], "b section 0 paragraph 2: core core here");
        assert_eq!(r[2], "ddd section 1 paragraph 1: First para of one.");
        assert_eq!(
            r[3],
            "ddd section 1 paragraph 2: Second para. #hashtag stays text"
        );
        assert!(st.search(&["zzz".into()]).is_empty());
        let many: Vec<String> = (0..30).map(|i| format!("w{i}")).collect();
        let mut docs = BTreeMap::new();
        docs.insert(
            "m".to_string(),
            parse(
                &many
                    .iter()
                    .map(|w| format!("{w} x\n\n"))
                    .collect::<String>(),
            ),
        );
        assert_eq!(
            Store {
                docs,
                skipped: vec![]
            }
            .search(&["x".into()])
            .len(),
            20
        );
    }

    #[test]
    fn trich_50_tu() {
        let t: Vec<String> = (1..=51).map(|i| i.to_string()).collect();
        let e = excerpt(&t.join("\n"));
        assert!(e.ends_with("49 50 …"), "{e}");
        assert_eq!(excerpt(&t[..50].join("  ")), t[..50].join(" "));
    }

    #[test]
    fn doc_kho() {
        let d = std::env::temp_dir().join(format!("acf-ref-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("sub")).unwrap();
        std::fs::write(d.join("a.md"), "# h\nx").unwrap();
        std::fs::write(d.join("b.TXT"), "y").unwrap();
        std::fs::write(d.join("c.pdf"), "z").unwrap();
        std::fs::write(d.join(".hidden.md"), "z").unwrap();
        std::fs::write(d.join("bad name.md"), "z").unwrap();
        std::fs::write(d.join("noext"), "z").unwrap();
        std::fs::write(d.join("bin.md"), [0xff, 0xfe, 0x00]).unwrap();
        std::fs::write(d.join("sub/s.md"), "z").unwrap();
        let st = load(&d).unwrap();
        assert_eq!(st.docs.keys().collect::<Vec<_>>(), vec!["a", "b"]);
        assert_eq!(st.skipped.len(), 2, "{:?}", st.skipped);
        assert!(st.skipped[0].starts_with("bad name.md"));
        assert_eq!(st.skipped[1], "bin.md: not UTF-8");
        std::fs::write(d.join("A.txt"), "dup").unwrap();
        let e = load(&d).err().unwrap();
        assert!(e.contains("same id"), "{e}");
        assert!(load(&d.join("none"))
            .err()
            .unwrap()
            .starts_with("no reference folder"));
        assert!(valid_id("a.b_c-1") && !valid_id("") && !valid_id("a b") && !valid_id("é"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
