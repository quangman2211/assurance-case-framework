//! Lõi CLI của Assurance Case Framework (C-43). Adapter (GitHub Action, hook của agent)
//! chỉ gọi tệp chạy này, nên mọi luật nằm ở một chỗ và chạy được khi không có agent (AC-3).

#[allow(dead_code)] // sr11, sr15 chỉ `acf` dùng (C-138, C-139)
mod coldread;
mod corpus;
mod decision;
mod docread;
mod json;
mod links;
#[allow(dead_code)] // sr11, sr15 chỉ `acf` dùng (C-138, C-139)
mod mutants;
mod naming;
mod proof1;
mod quadrant;
mod slices;
mod snapshots;
mod sources;
mod sr4;
mod statements;
mod table;
#[cfg(test)]
mod testutil;
mod trace;
mod who;

use proof1::{Dossier, Level};
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "Usage: checks proof1 [root] | checks cold-read <log.jsonl> [root] | checks who <SR-n|path> [root] | checks impact <R-n> [root] | checks sr4 <base branch> [root] | checks mutants-args [root] | checks mutants-report <missed.txt> [root] | checks corpus doc <code> [root] | checks corpus search '<words>' [root] | checks corpus verify <file#code> '<quote>' [root] | checks doc-read [root] | checks doc-read-report <report.txt>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("proof1") => {
            let root = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("."));
            run_proof1(&root)
        }
        Some("who") if args.len() >= 2 => {
            let root = PathBuf::from(args.get(2).map(String::as_str).unwrap_or("."));
            run_who(&args[1], &root)
        }
        Some("impact") if args.len() >= 2 => {
            let root = PathBuf::from(args.get(2).map(String::as_str).unwrap_or("."));
            run_impact(&args[1], &root)
        }
        Some("sr4") if args.len() >= 2 => {
            let root = PathBuf::from(args.get(2).map(String::as_str).unwrap_or("."));
            run_sr4(&args[1], &root)
        }
        Some("mutants-args") => {
            let root = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("."));
            let map = std::fs::read_to_string(root.join("checks/sr-map.toml")).unwrap_or_default();
            println!("{}", mutants::file_args(&map).join(" "));
            ExitCode::SUCCESS
        }
        Some("mutants-report") if args.len() >= 2 => {
            let root = PathBuf::from(args.get(2).map(String::as_str).unwrap_or("."));
            run_mutants_report(std::path::Path::new(&args[1]), &root)
        }
        Some("corpus") if args.len() >= 3 => run_corpus(&args[1..]),
        Some("doc-read") => {
            let root = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("."));
            let present: Vec<&str> = docread::DOCS
                .iter()
                .copied()
                .filter(|d| root.join(d).is_file())
                .collect();
            print!("{}", docread::prompt(&present));
            ExitCode::SUCCESS
        }
        Some("doc-read-report") if args.len() >= 2 => {
            let Ok(report) = std::fs::read_to_string(&args[1]) else {
                eprintln!("Cannot read {}", args[1]);
                return ExitCode::from(2);
            };
            let n = docread::stale_count(&report);
            println!("{} ({n} stale)", if n == 0 { "green" } else { "red" });
            if n == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Some("cold-read") if args.len() >= 2 => {
            let root = PathBuf::from(args.get(2).map(String::as_str).unwrap_or("."));
            run_cold_read(std::path::Path::new(&args[1]), &root)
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
            eprintln!("Cannot read the dossier at {}: {e}", root.display());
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
            eprintln!("SR-16: cannot read the .md files: {e}");
            return ExitCode::from(2);
        }
    }
    // SR-7 và SR-18 cũng chạy trong job proof1 (D-8).
    match trace::load_files(root) {
        Ok(files) => {
            findings.extend(trace::sr7(&trace::Graph::new(&dossier), &files));
            findings.extend(naming::sr14(&files, &dossier.tables));
            findings.extend(corpus::sr23(&dossier, &files));
            findings.extend(links::sr13_links(&files));
            findings.extend(snapshots::sr13_snapshots(&files));
        }
        Err(e) => {
            eprintln!("SR-7: cannot get the file list from git: {e}");
            return ExitCode::from(2);
        }
    }
    findings.extend(trace::sr18(root, &dossier));
    findings.extend(quadrant::sr19(&dossier));
    findings.extend(quadrant::sr20(&dossier));
    findings.extend(slices::sr24(&dossier));
    findings.extend(decision::sr44(root, &dossier));
    findings.extend(decision::sr52(root, &dossier));
    findings.extend(statements::sr45(root, &dossier, None));
    findings.extend(statements::sr48(&dossier));
    findings.extend(statements::sr49(&dossier, None));
    findings.extend(trace::sr53(root, &dossier));
    findings.extend(trace::sr12(root, &dossier));
    findings.sort_by(|a, b| (a.level, &a.file, a.line).cmp(&(b.level, &b.file, b.line)));
    for f in &findings {
        let tag = match f.level {
            Level::Red => "RED   ",
            Level::Exempt => "NOTE  ",
            Level::Mark => "MARK  ",
        };
        println!("{tag}{} {}:{}  {}", f.sr, f.file.display(), f.line, f.msg);
    }
    let count = |l| findings.iter().filter(|f| f.level == l).count();
    let red = count(Level::Red);
    println!(
        "\nProof 1: {} — {red} red, {} notes (Unknowns, C-37), {} marks",
        if red == 0 { "green" } else { "red" },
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

/// SR-15: phạm vi đọc của một lần cold read. Đỏ chỉ báo, không chặn merge (C-30).
fn run_cold_read(transcript: &std::path::Path, root: &std::path::Path) -> ExitCode {
    let read = |p: &std::path::Path| {
        std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
    };
    let (log, allow) = match (
        read(transcript),
        read(&root.join("checks/cold-read-allow.txt")),
    ) {
        (Ok(l), Ok(a)) => (l, a),
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let root_abs = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let root_str = root_abs
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .to_string();
    match coldread::breaches(
        &log,
        &root_str,
        &coldread::patterns(&allow),
        &coldread::repo_files(&root_abs),
    ) {
        Err(e) => {
            println!("red ({e})");
            ExitCode::FAILURE
        }
        Ok(b) => {
            for x in &b {
                println!("OVERREACH {x}");
            }
            println!(
                "{} ({} overreaches)",
                if b.is_empty() { "green" } else { "red" },
                b.len()
            );
            if b.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
    }
}

/// SR-5: ai được quyết một vi phạm (mã SR) hay một đường dẫn, agent tự sửa hay phải hỏi.
fn run_who(what: &str, root: &std::path::Path) -> ExitCode {
    if what.starts_with("SR-") {
        let Ok(d) = Dossier::load(root) else {
            eprintln!("Cannot read the dossier at {}", root.display());
            return ExitCode::from(2);
        };
        who::for_sr(&d, what).iter().for_each(|a| println!("{a}"));
    } else {
        println!("{}", who::for_path(root, what));
    }
    ExitCode::SUCCESS
}

/// SR-8: liệt kê mọi dòng, check và tệp truy về một R.
fn run_impact(r: &str, root: &std::path::Path) -> ExitCode {
    let (Ok(d), Ok(files)) = (Dossier::load(root), trace::load_files(root)) else {
        eprintln!("Cannot read the dossier at {}", root.display());
        return ExitCode::from(2);
    };
    let lines = trace::impact(root, &d, &files, r);
    lines.iter().for_each(|l| println!("{l}"));
    println!("\n{r}: {} items trace to it", lines.len());
    ExitCode::SUCCESS
}

/// SR-4 cho một PR: các commit từ nhánh gốc tới HEAD. Đỏ thì chặn merge (SR-1).
fn run_sr4(base: &str, root: &std::path::Path) -> ExitCode {
    match sr4::sr4(root, base) {
        Err(e) => {
            eprintln!("SR-4: {e}");
            ExitCode::from(2)
        }
        Ok(f) => {
            for x in &f {
                let tag = if x.level == Level::Red {
                    "RED   "
                } else {
                    "NOTE  "
                };
                println!("{tag}{} {}", x.sr, x.msg);
            }
            let red = f.iter().filter(|x| x.level == Level::Red).count();
            println!(
                "\nSR-4: {} — {red} red, {} notes (SR-21)",
                if red == 0 { "green" } else { "red" },
                f.len() - red
            );
            if red == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
    }
}

/// SR-11: mutant sống chưa giải thích thì đỏ. Không có `missed.txt` nghĩa là cargo-mutants
/// không tìm thấy mutant sống nào.
fn run_mutants_report(missed: &std::path::Path, root: &std::path::Path) -> ExitCode {
    let missed = std::fs::read_to_string(missed).unwrap_or_default();
    let toml = std::fs::read_to_string(root.join("checks/mutants.toml")).unwrap_or_default();
    let bad = mutants::unexplained(&missed, &toml);
    for m in &bad {
        println!("RED   SR-11 surviving mutant not explained: {m}");
    }
    println!(
        "\nSR-11: {} — {} surviving mutants not explained",
        if bad.is_empty() { "green" } else { "red" },
        bad.len()
    );
    if bad.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// SR-22: project corpus (C-65). `doc` and `search` print; `verify` exits 0 on a
/// match, 1 on no match, 2 when the address does not exist.
fn run_corpus(args: &[String]) -> ExitCode {
    let (sub, arg) = (args[0].as_str(), args[1].as_str());
    let quote = args.get(2).map(String::as_str);
    let root_at = if sub == "verify" { 3 } else { 2 };
    let root = PathBuf::from(args.get(root_at).map(String::as_str).unwrap_or("."));
    let Ok(d) = Dossier::load(&root) else {
        eprintln!("Cannot read the dossier at {}", root.display());
        return ExitCode::from(2);
    };
    match (sub, quote) {
        ("doc", _) => {
            let map = std::fs::read_to_string(root.join("checks/sr-map.toml")).unwrap_or_default();
            let out = corpus::doc(&d, &trace::parse_map(&map), arg);
            out.iter().for_each(|l| println!("{l}"));
            if out.is_empty() {
                println!("{arg}: not in the project corpus");
            }
            ExitCode::SUCCESS
        }
        ("search", _) => {
            corpus::search(&d, arg).iter().for_each(|l| println!("{l}"));
            ExitCode::SUCCESS
        }
        ("verify", Some(q)) => match corpus::verify(&d, arg, q) {
            corpus::Verdict::Match => {
                println!("match");
                ExitCode::SUCCESS
            }
            corpus::Verdict::NoMatch => {
                println!("no match");
                ExitCode::FAILURE
            }
            corpus::Verdict::NoAddress => {
                println!("no such address: {arg}");
                ExitCode::from(2)
            }
        },
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
