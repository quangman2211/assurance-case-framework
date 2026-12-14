//! SR-36: mỗi địa chỉ nguồn của gói phương pháp nằm trong cột Evidence của một K ô ① của repo
//! này, K đó ghi đã `kiem_doan` khớp (C-71, KL-29).

#[path = "../src/assurance_case/method.rs"]
#[allow(dead_code)]
mod method;

fn read(rel: &str) -> Option<String> {
    // Crate bị chép riêng (cargo mutants) thì không có hồ sơ: bỏ qua.
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(rel),
    )
    .ok()
}

#[test]
fn dia_chi_nam_trong_k_da_kiem() {
    let Some(dk) = read("problem-space/domain-knowledge.md") else {
        return;
    };
    let k_rows: Vec<&str> = dk
        .lines()
        .filter(|l| l.starts_with("| K-") && l.contains("| ① |") && l.contains("kiem_doan"))
        .collect();
    for pack in method::PACKS {
        assert!(!pack.steps.is_empty(), "{}: no steps", pack.name);
        for (i, step) in pack.steps.iter().enumerate() {
            assert!(
                !step.sources.is_empty(),
                "{} step {}: no source",
                pack.name,
                i + 1
            );
            for (doc, s, p) in step.sources {
                let at = format!("mục {s} đoạn {p}");
                assert!(
                    k_rows.iter().any(|r| r.contains(&format!("`{doc}`"))
                        && (r.contains(&format!("{at},"))
                            || r.contains(&format!("{at} "))
                            || r.contains(&format!("{at}|")))),
                    "{} step {}: {doc} {at} is in no checked K row",
                    pack.name,
                    i + 1
                );
            }
        }
    }
}
