//! Lõi CLI của Assurance Case Framework (C-43). Adapter (GitHub Action, hook của agent)
//! chỉ gọi tệp chạy này, nên mọi luật nằm ở một chỗ và chạy được khi không có agent (AC-3).

mod proof1;
mod sources;
mod table;
mod trace;

use proof1::{Dossier, Level};
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "Cách dùng: checks proof1 [thư mục gốc repo]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("proof1") => {
            let root = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("."));
            run_proof1(&root)
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn run_proof1(root: &std::path::Path) -> ExitCode {
    let dossier = match Dossier::load(root) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Không đọc được hồ sơ ở {}: {e}", root.display());
            return ExitCode::from(2);
        }
    };
    // SR-16 chạy cùng job proof1 để không phải thêm check bắt buộc mới (D-7).
    let mut findings = proof1::run(&dossier);
    match sources::load(root) {
        Ok(tables) => {
            let unknown = sources::unknown_items(&tables);
            findings.extend(sources::sr16(&tables, &unknown));
        }
        Err(e) => {
            eprintln!("SR-16: không đọc được các tệp .md: {e}");
            return ExitCode::from(2);
        }
    }
    // SR-7 và SR-18 cũng chạy trong job proof1 (D-8).
    match trace::load_files(root) {
        Ok(files) => findings.extend(trace::sr7(&trace::Graph::new(&dossier), &files)),
        Err(e) => {
            eprintln!("SR-7: không lấy được danh sách tệp từ git: {e}");
            return ExitCode::from(2);
        }
    }
    findings.extend(trace::sr18(root, &dossier));
    findings.sort_by(|a, b| (a.level, &a.file, a.line).cmp(&(b.level, &b.file, b.line)));
    for f in &findings {
        let tag = match f.level {
            Level::Red => "ĐỎ    ",
            Level::Exempt => "BÁO   ",
            Level::Mark => "DẤU   ",
        };
        println!("{tag}{} {}:{}  {}", f.sr, f.file.display(), f.line, f.msg);
    }
    let count = |l| findings.iter().filter(|f| f.level == l).count();
    let red = count(Level::Red);
    println!(
        "\nProof 1: {} — {red} đỏ, {} chỉ báo (Unknowns, C-37), {} đánh dấu",
        if red == 0 { "xanh" } else { "đỏ" },
        count(Level::Exempt),
        count(Level::Mark)
    );
    // Chỉ đỏ thật mới chặn merge (SR-1, C-37).
    if red == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
