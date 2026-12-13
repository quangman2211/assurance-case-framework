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
}
