//! Gói phương pháp (SR-36, SR-35; C-71, C-89): các bước của một cách thiết kế, mỗi bước kèm địa
//! chỉ nguồn trong reference corpus. Câu viết lại bằng tiếng Anh, không chép nguyên văn (C-67, C-71).

/// Một địa chỉ nguồn: mã tài liệu, mục, đoạn.
pub type Source = (&'static str, u32, u32);

pub struct Step {
    pub text: &'static str,
    pub sources: &'static [Source],
}

pub struct Pack {
    pub name: &'static str,
    pub steps: &'static [Step],
}

const KHONONOV: &str = "isbn-9781098100124";

/// Gói DDD, phần chia subdomain (K-18, K-19, K-20).
pub const DDD: Pack = Pack {
    name: "ddd",
    steps: &[
        Step {
            text: "Start from the organization's departments and units, then look inside each one for finer-grained activities.",
            sources: &[(KHONONOV, 19, 2)],
        },
        Step {
            text: "Stop at a set of related use cases that share actors, business entities and data: that set is one subdomain.",
            sources: &[(KHONONOV, 21, 1)],
        },
        Step {
            text: "Split core subdomains as far as they go; for supporting and generic ones, stop when all the parts are of the same type.",
            sources: &[(KHONONOV, 21, 3)],
        },
        Step {
            text: "Note business functions that have nothing to do with the software, then leave them out of the table.",
            sources: &[(KHONONOV, 22, 1)],
        },
        Step {
            text: "Aim for boundaries that are useful, not perfect.",
            sources: &[(KHONONOV, 151, 1)],
        },
        Step {
            text: "Name a subdomain after the business work itself, not after the software that serves it.",
            sources: &[(KHONONOV, 11, 3)],
        },
        Step {
            text: "Propose a type with a reason: core is where the organization works differently from its competitors, generic is what every organization does the same way, supporting gives no competitive advantage. Leave the Type cell empty: the owner settles it at gate 1.",
            sources: &[(KHONONOV, 11, 1), (KHONONOV, 12, 1), (KHONONOV, 13, 1)],
        },
    ],
};

pub const PACKS: &[Pack] = &[DDD];

/// Gói có tên `name`, nếu có.
pub fn find(name: &str) -> Option<&'static Pack> {
    PACKS.iter().find(|p| p.name == name)
}

/// Tên các gói có sẵn, cách nhau bằng dấu phẩy.
pub fn available() -> String {
    PACKS.iter().map(|p| p.name).collect::<Vec<_>>().join(", ")
}

/// Dòng in của một bước: `<gói> <số>. <bước> (<mã> section <mục> paragraph <đoạn>; …)`.
pub fn step_line(pack: &Pack, i: usize, step: &Step) -> String {
    let src: Vec<String> = step
        .sources
        .iter()
        .map(|(d, s, p)| format!("{d} section {s} paragraph {p}"))
        .collect();
    format!(
        "{} {}. {} ({})",
        pack.name,
        i + 1,
        step.text,
        src.join("; ")
    )
}

/// SR-35: đầu ra của `acf method` cho các gói đã bật.
pub fn listing(enabled: &[String]) -> String {
    let packs: Vec<&Pack> = enabled.iter().filter_map(|n| find(n)).collect();
    if packs.is_empty() {
        return format!("No method pack enabled. Available: {}\n", available());
    }
    let mut out = String::new();
    for p in packs {
        for (i, s) in p.steps.iter().enumerate() {
            out += &step_line(p, i, s);
            out.push('\n');
        }
    }
    out
}

/// Lời dặn đặt trên bảng Subdomains (SR-34), cách tiêu đề bảng một dòng trống.
pub const HINT: &str =
    "> Before filling this table, run `acf method` and read the source of each step.";

/// Cột gói DDD thêm vào bảng Subdomains, ngay sau cột Subdomain (C-89).
pub const DDD_COLUMNS: [&str; 3] = ["Actor", "Use case", "Entity"];

/// Tên cột: phần trước dấu ngoặc, viết thường.
pub fn column_key(header: &str) -> String {
    header.split('(').next().unwrap_or("").trim().to_lowercase()
}

fn cells(line: &str) -> Vec<String> {
    let t = line.trim().trim_start_matches('|').trim_end_matches('|');
    t.split('|').map(|c| c.trim().to_string()).collect()
}

fn row(cells: &[String]) -> String {
    format!("| {} |", cells.join(" | "))
}

/// SR-34, SR-35: thêm các cột còn thiếu và lời dặn vào bảng có cột Subdomain.
/// Không có bảng đó thì `None`; đã đủ thì trả lại nguyên văn.
pub fn add_columns(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    let h = lines.iter().position(|l| {
        l.trim_start().starts_with('|') && cells(l).iter().any(|c| column_key(c) == "subdomain")
    })?;
    let head = cells(lines[h]);
    let at = head.iter().position(|c| column_key(c) == "subdomain")? + 1;
    let missing: Vec<&str> = DDD_COLUMNS
        .into_iter()
        .filter(|m| !head.iter().any(|c| column_key(c) == m.to_lowercase()))
        .collect();
    let mut out: Vec<String> = lines[..h].iter().map(|l| l.to_string()).collect();
    let has_hint = h >= 2 && lines[h - 2] == HINT && lines[h - 1].trim().is_empty();
    if !has_hint {
        out.push(HINT.to_string());
        out.push(String::new());
    }
    let mut i = h;
    while i < lines.len() && lines[i].trim_start().starts_with('|') {
        let mut c = cells(lines[i]);
        let fill = if i == h {
            missing.iter().map(|m| m.to_string()).collect()
        } else if i == h + 1 {
            vec!["---".to_string(); missing.len()]
        } else {
            vec![String::new(); missing.len()]
        };
        let pos = at.min(c.len());
        c.splice(pos..pos, fill);
        out.push(if missing.is_empty() {
            lines[i].to_string()
        } else if i == h + 1 {
            format!("|{}", "---|".repeat(c.len()))
        } else {
            row(&c)
        });
        i += 1;
    }
    out.extend(lines[i..].iter().map(|l| l.to_string()));
    let mut s = out.join("\n");
    if text.ends_with('\n') {
        s.push('\n');
    }
    Some(s)
}

/// Nội dung `acf.toml` sau khi bật thêm gói `name`; `None` nếu đã bật.
pub fn toml_with(existing: Option<&str>, name: &str) -> Option<String> {
    let text = existing.unwrap_or("");
    let mut found = false;
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if let Some(v) = t
            .strip_prefix("methods")
            .map(str::trim_start)
            .and_then(|r| r.strip_prefix('='))
        {
            found = true;
            let names: Vec<String> = v
                .trim()
                .trim_start_matches('[')
                .trim_end_matches(']')
                .split(',')
                .map(|x| x.trim().trim_matches('"').to_string())
                .filter(|x| !x.is_empty())
                .collect();
            if names.iter().any(|n| n == name) {
                return None;
            }
            let all: Vec<String> = names
                .iter()
                .chain([&name.to_string()])
                .map(|n| format!("\"{n}\""))
                .collect();
            out.push(format!("methods = [{}]", all.join(", ")));
        } else {
            out.push(line.to_string());
        }
    }
    if !found {
        out.push(format!("methods = [\"{name}\"]"));
    }
    Some(out.join("\n") + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tim_goi() {
        assert_eq!(find("ddd").map(|p| p.name), Some("ddd"));
        assert!(find("DDD").is_none());
        assert!(find("x").is_none());
        assert_eq!(available(), "ddd");
    }

    #[test]
    fn dong_in() {
        assert_eq!(
            step_line(&DDD, 0, &DDD.steps[0]),
            "ddd 1. Start from the organization's departments and units, then look inside each one for finer-grained activities. (isbn-9781098100124 section 19 paragraph 2)"
        );
        assert!(step_line(&DDD, 6, &DDD.steps[6]).ends_with(
            "(isbn-9781098100124 section 11 paragraph 1; isbn-9781098100124 section 12 paragraph 1; isbn-9781098100124 section 13 paragraph 1)"
        ));
        let l = listing(&["ddd".into()]);
        assert_eq!(l.lines().count(), DDD.steps.len());
        assert!(l.lines().nth(1).unwrap().starts_with("ddd 2. "));
        assert!(l.ends_with('\n'));
        assert_eq!(listing(&[]), "No method pack enabled. Available: ddd\n");
        assert_eq!(listing(&["x".into()]), listing(&[]));
    }

    const SD: &str = "# x\n\n## 5. Subdomains\n\nText.\n\n| ID | Subdomain | Type (core, supporting, generic) | Rationale | Source |\n|---|---|---|---|---|\n| SD-1 | Ban vé | core | r | C-1 |\n\n## 6. Next\n";

    #[test]
    fn them_cot_va_loi_dan() {
        let out = add_columns(SD).unwrap();
        assert!(out.contains("Text.\n\n> Before filling this table, run `acf method` and read the source of each step.\n\n| ID | Subdomain | Actor | Use case | Entity | Type (core, supporting, generic) | Rationale | Source |\n|---|---|---|---|---|---|---|---|\n| SD-1 | Ban vé |  |  |  | core | r | C-1 |\n\n## 6. Next\n"), "{out}");
        assert_eq!(
            add_columns(&out).unwrap(),
            out,
            "second run changes nothing"
        );
        assert!(add_columns("| ID | Name |\n|---|---|\n").is_none());
        assert!(add_columns("no table\n").is_none());
        let partial = "| ID | subdomain | actor (who) |\n|---|---|---|\n| SD-1 | a | b |";
        let p = add_columns(partial).unwrap();
        assert!(p.ends_with("| ID | subdomain | Use case | Entity | actor (who) |\n|---|---|---|---|---|\n| SD-1 | a |  |  | b |"), "{p}");
        assert_eq!(column_key(" Type (core, x) "), "type");
    }

    #[test]
    fn sua_acf_toml() {
        assert_eq!(toml_with(None, "ddd").unwrap(), "methods = [\"ddd\"]\n");
        assert_eq!(
            toml_with(Some("dossier = \"d\"\n"), "ddd").unwrap(),
            "dossier = \"d\"\nmethods = [\"ddd\"]\n"
        );
        assert_eq!(
            toml_with(Some("methods = []\nx = 1"), "ddd").unwrap(),
            "methods = [\"ddd\"]\nx = 1\n"
        );
        assert_eq!(
            toml_with(Some("methods = [\"pf\"]"), "ddd").unwrap(),
            "methods = [\"pf\", \"ddd\"]\n"
        );
        assert!(toml_with(Some("methods = [\"ddd\"]\n"), "ddd").is_none());
    }
}
