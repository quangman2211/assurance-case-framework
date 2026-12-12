//! Nhúng mẫu vào bản build của `acf` (SR-26, R-7; D-21): `acf init` không đọc mạng.
//! Khi crate bị chép riêng khỏi repo (cargo mutants), mẫu không có nên nhúng chuỗi rỗng.

use std::path::Path;

fn main() {
    let out = std::env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    for name in ["problem-space.md", "solution-space.md"] {
        let src = Path::new("../templates").join(name);
        println!("cargo:rerun-if-changed={}", src.display());
        let text = std::fs::read_to_string(&src).unwrap_or_default();
        std::fs::write(Path::new(&out).join(name), text).expect("write OUT_DIR");
    }
}
