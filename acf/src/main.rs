//! Lệnh `acf` cho người dùng framework.
//! Tệp chạy mặc định của crate (`src/main.rs`, C-122); các luật là module của nó.

#[allow(dead_code)]
mod config;

#[allow(dead_code)]
mod json;
#[allow(dead_code)]
mod nfc;

mod assurance_case;
mod choice;
mod code_hosting;
mod fitness_function;
mod installation;
mod reference_corpus;
#[allow(dead_code)]
mod table;
#[cfg(test)]
#[allow(dead_code)]
mod testutil;
#[allow(dead_code)]
mod trace;
mod vertical_slice;

use assurance_case::proof1::{Dossier, Finding, Level};
use assurance_case::{debt, decision, kinds, method, partitioning, proof1, subdomain};
use choice::{ownerguard, quadrant, statements};
use fitness_function::{coldread, mutants, naming, snapshots};
use installation::{install, scaffold, tools};
use reference_corpus::{corpus, refcheck, reference, sources};
use std::path::Path;
use std::process::ExitCode;
use trace::links;
use vertical_slice::slices;

const PROBLEM: &str = include_str!(concat!(env!("OUT_DIR"), "/problem-space.md"));
const SOLUTION: &str = include_str!(concat!(env!("OUT_DIR"), "/solution-space.md"));
const USAGE: &str =
    "usage: acf --version | acf init [--method <pack>] | acf check [--base <branch>] [--mutants <file>] [--cold-read <log.jsonl>] | acf guard install <owner account> | acf guard approval <owner>/<repo> <pull request> [<head sha>] | acf guard audit <owner>/<repo> --since <YYYY-MM-DD> | acf method [add <pack>] | acf ref search <word>... | acf ref read <id> <section> <paragraph> | acf ref verify <id> <section> <paragraph> <quote> | acf rights show <SR-n|path> | acf trace show <R-n> | acf project search <words> | acf project read <code> | acf project verify <file#code> <quote> | acf docs prompt | acf docs report <file> | acf mutants files | acf status | acf gate | acf slice show <SL-n> | acf new <kind> | acf debt record | acf debt plan | acf import report <dir> | acf survey";

/// Dòng phiên bản.
fn version_line() -> String {
    format!("acf {}", env!("CARGO_PKG_VERSION"))
}

/// Mọi tệp dưới `root`, trừ thư mục ẩn và `target`: (đường dẫn dùng `/`, nội dung nếu đọc được thành chữ).
fn walk(root: &Path, rel: &str, out: &mut Vec<(String, Option<String>)>) {
    let Ok(entries) = std::fs::read_dir(root.join(rel)) else {
        return;
    };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let path = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if e.path().is_dir() {
            if !name.starts_with('.') && name != "target" {
                walk(root, &path, out);
            }
        } else {
            let text = std::fs::read_to_string(e.path()).ok();
            out.push((path, text));
        }
    }
}

/// Tệp của dự án kèm nội dung: trong repo git là tệp theo `trace::project_paths` (tệp
/// `.gitignore` loại như `node_modules` không phải tài liệu của dự án), ngoài repo git thì
/// duyệt thư mục (`walk`).
fn project_files(root: &Path) -> Vec<(String, Option<String>)> {
    match trace::project_paths(root) {
        Some(paths) => paths
            .into_iter()
            .map(|p| {
                let text = std::fs::read_to_string(root.join(&p)).ok();
                (p, text)
            })
            .collect(),
        None => {
            let mut v = Vec::new();
            walk(root, "", &mut v);
            v
        }
    }
}

/// Các luật đọc được từ hồ sơ, cộng các luật mà `acf.toml` bật.
/// Trả (phát hiện, số R đã xét).
fn check(
    root: &Path,
    cfg: &config::Config,
    base: Option<&str>,
) -> Result<(Vec<Finding>, usize), String> {
    let d = Dossier::load(&root.join(&cfg.dossier))
        .map_err(|e| format!("cannot read the dossier here: {e}"))?;
    let mut files = project_files(root);
    files.sort();
    // Thư mục kho không phải tài liệu của dự án.
    let refdir = ref_dir(cfg);
    files.retain(|(p, _)| !p.starts_with(&format!("{refdir}/")));
    let store = if cfg.reference_command.is_none() && root.join(&refdir).is_dir() {
        Some(reference::load(&root.join(&refdir)).map_err(|e| format!("reference source: {e}"))?)
    } else {
        None
    };
    let local: std::collections::BTreeSet<String> =
        store.iter().flat_map(|s| s.docs.keys().cloned()).collect();
    let tables: Vec<_> = files
        .iter()
        .filter_map(|(p, t)| t.as_ref().map(|t| table::parse(Path::new(p), t)))
        .flatten()
        .collect();
    let mut all = proof1::run(&d);
    all.extend(sources::sr16_with(
        &tables,
        &sources::unknown_items(&tables),
        &local,
    ));
    all.extend(links::sr13_links(&files));
    // SR-13 (câu ảnh chụp trạng thái) và SR-14 (tên công khai) chạy trong `acf check`.
    all.extend(snapshots::sr13_snapshots(&files));
    all.extend(naming::sr14(&files, &d.tables));
    all.extend(corpus::sr23(&d, &files));
    all.extend(quadrant::sr19(&d));
    all.extend(quadrant::sr20(&d));
    all.extend(slices::sr24(&d));
    all.extend(decision::sr44(root, &d));
    all.extend(decision::sr52(root, &d));
    all.extend(statements::sr45(root, &d, None));
    all.extend(statements::sr48(&d));
    all.extend(statements::sr49(&d, None));
    let public: std::collections::BTreeSet<String> = cfg
        .public_names
        .as_deref()
        .and_then(|p| std::fs::read_to_string(root.join(p)).ok())
        .map(|t| t.lines().map(|l| l.trim().to_string()).collect())
        .unwrap_or_default();
    // SR-47 và SR-7 xét tệp git theo dõi (tệp rác chưa theo dõi, hay `.git` dạng tệp của
    // worktree, không phải tài liệu của dự án); ngoài repo git thì dùng các tệp đã duyệt.
    let mut tracked = trace::load_files(root).unwrap_or_else(|_| files.clone());
    tracked.retain(|(p, _)| !p.starts_with(&format!("{refdir}/")));
    let names: Vec<String> = tracked.iter().map(|(p, _)| p.clone()).collect();
    all.extend(partitioning::sr47(cfg, &d, &names, &public));
    all.extend(kinds::sr66(root, &cfg.dossier, &d, &tracked));
    all.extend(kinds::sr68(
        &d,
        &kinds::owner_kinds(&cfg.legacy_records, &refdir),
    ));
    // SR-7 bật bằng `require_trace = true` và cần có chỗ để truy về: hồ sơ chưa có R
    // hay Goal thì chưa xét, trừ khi dự án đã có danh sách nợ (SR-59): dự án có code mà
    // chưa có R thì mọi tệp vào vùng chưa áp ngay từ đầu (C-147).
    let has_goal = d
        .defined()
        .iter()
        .any(|c| c.starts_with("R-") || c.starts_with("G-"));
    let adopting = root.join(debt::FILE).is_file();
    if cfg.require_trace && (has_goal || adopting) {
        let own = own_files(cfg);
        let kinded = assurance_case::legacy::kinded(Some(&d), &cfg.legacy_records);
        let rest: Vec<_> = tracked
            .iter()
            .filter(|(p, _)| !own.contains(p) && !kinded.covers(p))
            .cloned()
            .collect();
        let map = trace::map_at(root, cfg.sr_map.as_deref());
        all.extend(trace::sr7(&trace::Graph::new(&d), &d, &map, &rest));
    }
    if cfg.methods.iter().any(|m| m == "ddd") {
        all.extend(subdomain::sr37(
            &d,
            &trace::Graph::new(&d),
            &subdomain::root_words(root),
        ));
    }
    // D-28 là quy tắc riêng của repo này: chỉ chạy khi repo có chính code `acf`.
    if root.join(trace::ACF_RS).is_file() {
        all.extend(trace::d28(root, &d));
    }
    if let Some(m) = &cfg.sr_map {
        all.extend(trace::sr18_at(root, &d, Path::new(m)));
        all.extend(trace::sr12_at(root, &d, Path::new(m)));
    }
    if let Some(p) = &cfg.public_names {
        let list = std::fs::read_to_string(root.join(p)).unwrap_or_default();
        all.extend(config::sr17(p, &list, &config::root_names(root)));
    }
    all.extend(sr41(root, cfg, base, &d, &files, store.as_ref())?);
    if root.join(&refdir).is_dir() {
        let owners = install::OWNERS_PLACES
            .into_iter()
            .find_map(|p| std::fs::read_to_string(root.join(p)).ok().map(|t| (p, t)));
        all.extend(refcheck::sr42(
            &refdir,
            owners.as_ref().map(|(p, t)| (*p, t.as_str())),
            cfg.references_unlocked_until.as_deref(),
            &refcheck::today_utc(),
        ));
    }
    all.sort_by(|a, b| (a.level, &a.file, a.line).cmp(&(b.level, &b.file, b.line)));
    let reqs = d.defined().iter().filter(|c| c.starts_with("R-")).count();
    Ok((all, reqs))
}

/// Tệp không cần truy về R (SR-7): cấu hình của framework, và các tệp hồ sơ `acf init`
/// sinh, vì chúng là chính chuỗi truy.
fn own_files(cfg: &config::Config) -> Vec<String> {
    let d = cfg.dossier.replace('\\', "/");
    let d = d.trim_end_matches('/');
    let d = d.strip_prefix("./").unwrap_or(d);
    ["acf.toml", debt::FILE]
        .into_iter()
        .chain(cfg.sr_map.as_deref())
        .chain(cfg.public_names.as_deref())
        .map(str::to_string)
        .chain(scaffold::DOSSIER_FILES.iter().map(|f| {
            if d.is_empty() || d == "." {
                f.to_string()
            } else {
                format!("{d}/{f}")
            }
        }))
        .collect()
}

/// Thư mục kho dạng đường dẫn `/`, không `./` đầu, không `/` cuối.
fn ref_dir(cfg: &config::Config) -> String {
    let r = cfg.references.replace('\\', "/");
    let r = r.trim_end_matches('/');
    r.strip_prefix("./").unwrap_or(r).to_string()
}

/// Chạy chương trình ngoài, chờ tối đa `limit`: (mã thoát, stdout).
fn run_external(
    cmd: &[String],
    args: &[&str],
    limit: std::time::Duration,
) -> Result<(Option<i32>, String), String> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let mut child = Command::new(&cmd[0])
        .args(&cmd[1..])
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot run `{}`: {e}", cmd[0]))?;
    // Đọc stdout ở luồng riêng; hết hạn mà chưa đọc xong thì dừng chương trình.
    let mut so = child.stdout.take().expect("stdout is piped");
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut out = String::new();
        let _ = so.read_to_string(&mut out);
        let _ = tx.send(out);
    });
    match rx.recv_timeout(limit) {
        Ok(out) => Ok((child.wait().map_err(|e| e.to_string())?.code(), out)),
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            Err(format!(
                "`{}` took longer than {}s",
                cmd[0],
                limit.as_secs()
            ))
        }
    }
}

/// Đọc câu trả lời của `verify` từ chương trình ngoài.
fn external_verdict(cmd: &str, code: Option<i32>, out: &str) -> Result<reference::Verdict, String> {
    use reference::Verdict::*;
    match (code, out.trim()) {
        (Some(0), "match") => Ok(Match),
        (Some(1), "no match") => Ok(NoMatch),
        (Some(1), "no address") => Ok(NoAddress),
        (c, o) => Err(format!("`{cmd}` answered `{o}` with exit code {c:?}")),
    }
}

/// Chọn nguồn rồi kiểm câu trích.
fn sr41(
    root: &Path,
    cfg: &config::Config,
    base: Option<&str>,
    d: &Dossier,
    files: &[(String, Option<String>)],
    store: Option<&reference::Store>,
) -> Result<Vec<Finding>, String> {
    let wrap = |e: String| format!("reference source: {e}");
    if let Some(cmd) = &cfg.reference_command {
        // Với --base, chỉ chạy lệnh đã có ở nhánh đích: PR không chạy được lệnh lạ ở CI.
        let trusted = match base {
            None => true,
            Some(b) => std::process::Command::new("git")
                .args(["show", &format!("{b}:acf.toml")])
                .current_dir(root)
                .output()
                .ok()
                .filter(|o| o.status.success())
                .and_then(|o| config::parse(&String::from_utf8_lossy(&o.stdout)).ok())
                .is_some_and(|c| c.reference_command.as_ref() == Some(cmd)),
        };
        if !trusted {
            let mut none = |_: &str, _: usize, _: usize, _: &str| Ok(reference::Verdict::NoMatch);
            return refcheck::sr41(d, files, refcheck::Mode::None, &mut none).map_err(wrap);
        }
        let mut ask = |id: &str, s: usize, p: usize, q: &str| {
            let (code, out) = run_external(
                cmd,
                &["verify", id, &s.to_string(), &p.to_string(), q],
                std::time::Duration::from_secs(10),
            )?;
            external_verdict(&cmd[0], code, &out)
        };
        return refcheck::sr41(d, files, refcheck::Mode::Report, &mut ask).map_err(wrap);
    }
    match store.filter(|s| !s.docs.is_empty()) {
        Some(st) => {
            let mut ask = |id: &str, s: usize, p: usize, q: &str| Ok(st.verify(id, s, p, q));
            refcheck::sr41(d, files, refcheck::Mode::Blocking, &mut ask).map_err(wrap)
        }
        None => {
            let mut none = |_: &str, _: usize, _: usize, _: &str| Ok(reference::Verdict::NoMatch);
            refcheck::sr41(d, files, refcheck::Mode::None, &mut none).map_err(wrap)
        }
    }
}

/// In kết quả; mã 0 khi không có đỏ thật.
fn report(findings: &[Finding], reqs: usize) -> (String, bool) {
    let mut s = String::new();
    for f in findings {
        let tag = match f.level {
            Level::Red => "RED   ",
            Level::Exempt => "NOTE  ",
            Level::Mark => "MARK  ",
        };
        s += &format!("{tag}{} {}:{}  {}\n", f.sr, f.file.display(), f.line, f.msg);
        if let Some(fix) = &f.fix {
            s += &format!("      fix: {fix}\n");
        }
    }
    let red = findings.iter().filter(|f| f.level == Level::Red).count();
    s += &format!(
        "\nProof 1: {} — {red} red; requirements checked: {reqs}\n",
        if red == 0 { "green" } else { "red" }
    );
    if reqs == 0 {
        s += "no requirements yet\n";
    }
    (s, red == 0)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let here = Path::new(".");
    match args.first().map(String::as_str) {
        Some("--version") => {
            println!("{}", version_line());
            ExitCode::SUCCESS
        }
        Some("init") if args.len() == 1 => run_init(here, None),
        Some("init") if args.len() == 3 && args[1] == "--method" => run_init(here, Some(&args[2])),
        Some("method") if args.len() == 3 && args[1] == "add" => run_method_add(here, &args[2]),
        Some("ref") => run_ref(here, &args[1..]),
        Some("guard") if args.get(1).map(String::as_str) == Some("install") && args.len() == 3 => {
            match config::load(here) {
                Err((line, msg)) => {
                    eprintln!("acf.toml:{line}: {msg}");
                    ExitCode::from(2)
                }
                Ok(cfg) => run_install(here, &args[2], &cfg),
            }
        }
        Some("guard")
            if args.get(1).map(String::as_str) == Some("approval")
                && (args.len() == 4 || args.len() == 5) =>
        {
            let expect = args.get(4).map(String::as_str);
            match code_hosting::github::approval::run(
                &code_hosting::github::approval::Gh,
                &args[2],
                &args[3],
                expect,
            ) {
                Ok((text, green)) => {
                    print!("{text}");
                    if green {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::from(1)
                    }
                }
                Err(e) => {
                    eprintln!("approval: {e}");
                    ExitCode::from(2)
                }
            }
        }
        Some("guard")
            if args.get(1).map(String::as_str) == Some("audit")
                && args.len() == 5
                && args[3] == "--since" =>
        {
            match code_hosting::github::audit::audit(
                &code_hosting::github::approval::Gh,
                &args[2],
                &args[4],
            ) {
                Ok((text, 0)) => {
                    print!("{text}");
                    ExitCode::SUCCESS
                }
                Ok((text, _)) => {
                    print!("{text}");
                    ExitCode::from(1)
                }
                Err(e) => {
                    eprintln!("audit: {e}");
                    ExitCode::from(2)
                }
            }
        }
        Some("check") => match (check_flags(&args[1..]), config::load(here)) {
            (None, _) => {
                eprintln!("{USAGE}");
                ExitCode::from(2)
            }
            (_, Err((line, msg))) => {
                eprintln!("acf.toml:{line}: {msg}");
                ExitCode::from(2)
            }
            (Some(f), Ok(cfg)) => run_check(here, &cfg, &f),
        },
        Some("method") if args.len() == 1 => match config::load(here) {
            Err((line, msg)) => {
                eprintln!("acf.toml:{line}: {msg}");
                ExitCode::from(2)
            }
            Ok(cfg) => {
                print!("{}", method::listing(&cfg.methods));
                ExitCode::SUCCESS
            }
        },
        Some(
            "rights" | "trace" | "project" | "docs" | "mutants" | "status" | "gate" | "slice"
            | "new" | "debt" | "import" | "survey",
        ) => run_tool(here, &args),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// Lệnh công cụ (`tools::run`).
fn run_tool(here: &Path, args: &[String]) -> ExitCode {
    let cfg = match config::load(here) {
        Ok(c) => c,
        Err((line, msg)) => {
            eprintln!("acf.toml:{line}: {msg}");
            return ExitCode::from(2);
        }
    };
    match tools::run(here, &cfg, args) {
        Some((out, code)) => {
            let out = out.as_str();
            if code == 2 {
                eprint!("{out}");
            } else {
                print!("{out}");
            }
            ExitCode::from(code)
        }
        None => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// Cờ của `acf check`: `--base <nhánh>`, `--mutants <tệp>`,
/// `--cold-read <nhật ký>`; mỗi cờ tối đa một lần.
#[derive(Debug, Default, PartialEq)]
struct CheckFlags {
    base: Option<String>,
    mutants: Option<String>,
    cold_read: Option<String>,
}

fn check_flags(args: &[String]) -> Option<CheckFlags> {
    let mut f = CheckFlags::default();
    for pair in args.chunks(2) {
        let [flag, value] = pair else {
            return None;
        };
        let slot = match flag.as_str() {
            "--base" => &mut f.base,
            "--mutants" => &mut f.mutants,
            "--cold-read" => &mut f.cold_read,
            _ => return None,
        };
        if slot.replace(value.clone()).is_some() {
            return None;
        }
    }
    Some(f)
}

/// SR-11 và SR-15 từ tệp do cờ chỉ ra. Thiếu danh sách mutant thì coi như không
/// có mutant sống (cargo-mutants không ghi tệp khi không có); thiếu nhật ký thì lỗi.
fn flagged(here: &Path, cfg: &config::Config, f: &CheckFlags) -> Result<Vec<Finding>, String> {
    let read = |p: &str| std::fs::read_to_string(here.join(p));
    let key = |k: &Option<String>| k.as_deref().map(|p| read(p).unwrap_or_default());
    let mut out = Vec::new();
    if let Some(m) = &f.mutants {
        let explained = key(&cfg.mutants_explained).unwrap_or_default();
        out.extend(mutants::sr11(m, &read(m).unwrap_or_default(), &explained));
    }
    if let Some(l) = &f.cold_read {
        let log = read(l).map_err(|e| format!("--cold-read {l}: {e}"))?;
        let allow = key(&cfg.cold_read_allow).unwrap_or_default();
        out.extend(coldread::sr15(l, &log, here, &allow));
    }
    Ok(out)
}

/// Sinh hồ sơ; với `--method`, kiểm tên gói trước, rồi thêm `acf.toml` và cột của gói.
fn run_init(here: &Path, pack: Option<&str>) -> ExitCode {
    if let Some(p) = pack {
        if method::find(p).is_none() {
            eprintln!(
                "acf init: unknown method pack `{p}` (available: {})",
                method::available()
            );
            return ExitCode::from(2);
        }
    }
    let toml = match pack {
        Some(p) => method::toml_with(Some(scaffold::TOML), p).unwrap_or_default(),
        None => scaffold::TOML.to_string(),
    };
    let written = match scaffold::init(here, PROBLEM, SOLUTION, &toml) {
        Ok(w) => w,
        Err(names) => {
            eprintln!(
                "acf init: already exists, nothing written: {}",
                names.join(", ")
            );
            return ExitCode::from(1);
        }
    };
    written.iter().for_each(|p| println!("created {p}"));
    if pack.is_some() {
        let dk = here
            .join(scaffold::DOSSIER)
            .join("problem-space/domain-knowledge.md");
        let text = std::fs::read_to_string(&dk).unwrap_or_default();
        if let Some(t) = method::add_columns(&text) {
            let _ = std::fs::write(&dk, t);
        }
    }
    ExitCode::SUCCESS
}

/// Số mục, đoạn: chỉ chữ số thập phân.
fn number(s: &str) -> Option<usize> {
    // Chuỗi rỗng thì `parse` đã từ chối; ở đây chỉ chặn dấu `+` mà `parse` nhận.
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// Một yêu cầu `acf ref` hợp lệ.
enum RefCall<'a> {
    Search(&'a [String]),
    Read(&'a str, usize, usize),
    Verify(&'a str, usize, usize, &'a str),
}

fn ref_call(args: &[String]) -> Option<RefCall<'_>> {
    let addr = |i: usize| {
        Some((
            args[i].as_str(),
            number(&args[i + 1])?,
            number(&args[i + 2])?,
        ))
    };
    match args.first().map(String::as_str)? {
        "search" if args.len() >= 2 => Some(RefCall::Search(&args[1..])),
        "read" if args.len() == 4 => addr(1).map(|(d, s, p)| RefCall::Read(d, s, p)),
        "verify" if args.len() == 5 => addr(1).map(|(d, s, p)| RefCall::Verify(d, s, p, &args[4])),
        _ => None,
    }
}

/// `acf ref …`.
fn run_ref(here: &Path, args: &[String]) -> ExitCode {
    let Some(call) = ref_call(args) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let cfg = match config::load(here) {
        Ok(c) => c,
        Err((line, msg)) => {
            eprintln!("acf.toml:{line}: {msg}");
            return ExitCode::from(2);
        }
    };
    if let Some(cmd) = &cfg.reference_command {
        // Chạy thẳng, không qua shell; stdout, stderr và mã thoát chuyển nguyên.
        return match std::process::Command::new(&cmd[0])
            .args(&cmd[1..])
            .args(args)
            .status()
        {
            Ok(st) => st
                .code()
                .map_or(ExitCode::from(2), |c| ExitCode::from(c as u8)),
            Err(e) => {
                eprintln!("acf ref: cannot run `{}`: {e}", cmd[0]);
                ExitCode::from(2)
            }
        };
    }
    let store = match reference::load(&here.join(&cfg.references)) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("acf ref: {e}");
            return ExitCode::from(2);
        }
    };
    store
        .skipped
        .iter()
        .for_each(|s| eprintln!("acf ref: skipped {s}"));
    match call {
        RefCall::Search(words) => {
            let hits = store.search(words);
            hits.iter().for_each(|h| println!("{h}"));
            if hits.is_empty() {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            }
        }
        RefCall::Read(d, s, p) => match store.paragraph(d, s, p) {
            Some(lines) => {
                lines.iter().for_each(|l| println!("{l}"));
                ExitCode::SUCCESS
            }
            None => {
                eprintln!("no address");
                ExitCode::from(1)
            }
        },
        RefCall::Verify(d, s, p, q) => {
            let v = store.verify(d, s, p, q);
            println!("{}", v.word());
            if v == reference::Verdict::Match {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
    }
}

/// Bật thêm một gói cho hồ sơ đã có.
fn run_method_add(here: &Path, pack: &str) -> ExitCode {
    if method::find(pack).is_none() {
        eprintln!(
            "acf method add: unknown method pack `{pack}` (available: {})",
            method::available()
        );
        return ExitCode::from(2);
    }
    let cfg = match config::load(here) {
        Ok(c) => c,
        Err((line, msg)) => {
            eprintln!("acf.toml:{line}: {msg}");
            return ExitCode::from(2);
        }
    };
    let dossier = here.join(&cfg.dossier);
    let Some(dk) = ["problem-space/domain-knowledge.md", "problem-space.md"]
        .iter()
        .map(|p| dossier.join(p))
        .find(|p| p.exists())
    else {
        eprintln!("acf method add: no dossier here (run acf init first)");
        return ExitCode::from(2);
    };
    let Some(text) = std::fs::read_to_string(&dk)
        .ok()
        .and_then(|t| method::add_columns(&t))
    else {
        eprintln!("acf method add: no Subdomains table in {}", dk.display());
        return ExitCode::from(2);
    };
    let toml_path = here.join("acf.toml");
    let existing = std::fs::read_to_string(&toml_path).ok();
    let Some(toml) = method::toml_with(existing.as_deref(), pack) else {
        eprintln!("acf method add: `{pack}` is already enabled; nothing written");
        return ExitCode::from(1);
    };
    if std::fs::write(&dk, text).is_err() || std::fs::write(&toml_path, toml).is_err() {
        eprintln!("acf method add: cannot write the files");
        return ExitCode::from(2);
    }
    println!("enabled {pack}: updated acf.toml and {}", dk.display());
    ExitCode::SUCCESS
}

/// Mã 0 khi ghi được mọi tệp còn thiếu, 1 khi mọi tệp đã có, 2 khi không phải repo git hay có
/// tệp không ghi được (khi ấy không in lệnh bảo vệ nhánh).
fn run_install(here: &Path, account: &str, cfg: &config::Config) -> ExitCode {
    match install::install(here, account, cfg, env!("CARGO_PKG_VERSION")) {
        install::Outcome::Written { written, kept } => {
            written.iter().for_each(|p| println!("created {p}"));
            for p in &kept {
                println!("kept {p}: it already exists, not changed");
                // CODEOWNERS có sẵn có thể chưa khoá đủ: in các dòng cần có để chủ dự án tự thêm.
                if install::OWNERS_PLACES.contains(p) {
                    print!(
                        "  make sure it has these lines:\n{}",
                        install::codeowners(account, cfg)
                    );
                }
            }
            let main = install::default_branch(here);
            print!(
                "\n{}",
                install::instructions(account, main.as_deref(), &written)
            );
            ExitCode::SUCCESS
        }
        install::Outcome::Failed {
            written,
            kept,
            failed,
        } => {
            written.iter().for_each(|p| println!("created {p}"));
            kept.iter()
                .for_each(|p| println!("kept {p}: it already exists, not changed"));
            failed
                .iter()
                .for_each(|p| eprintln!("acf guard install: cannot write {p}"));
            ExitCode::from(2)
        }
        install::Outcome::Exists(names) => {
            eprintln!(
                "acf guard install: already exists, nothing written: {}",
                names.join(", ")
            );
            ExitCode::from(1)
        }
        install::Outcome::NotGit => {
            eprintln!("acf guard install: not a git repository (no .git here)");
            ExitCode::from(2)
        }
    }
}

/// SR-27, SR-29; với `--base`, thêm SR-4 và SR-28 so với nhánh đó.
fn run_check(here: &Path, cfg: &config::Config, flags: &CheckFlags) -> ExitCode {
    let base = flags.base.as_deref();
    match check(here, cfg, base) {
        Ok((mut findings, reqs)) => {
            if let Some(b) = base {
                match ownerguard::run(here, cfg, b) {
                    Ok(f) => findings.extend(f),
                    Err(e) => {
                        eprintln!("acf check --base {b}: {e}");
                        return ExitCode::from(2);
                    }
                }
            }
            match flagged(here, cfg, flags) {
                Ok(f) => findings.extend(f),
                Err(e) => {
                    eprintln!("acf check {e}");
                    return ExitCode::from(2);
                }
            }
            let (mut findings, left) = debt::settle(here, findings);
            if let Some(b) = base {
                let dossier = Dossier::load(&here.join(&cfg.dossier)).ok();
                let kinded = assurance_case::legacy::kinded(dossier.as_ref(), &cfg.legacy_records);
                let more = debt::sr59_base(here, b, &kinded).and_then(|mut f| {
                    f.extend(assurance_case::legacy::sr62_base(
                        here,
                        &here.join(&cfg.dossier),
                        &cfg.legacy_records,
                        b,
                    )?);
                    f.extend(assurance_case::frozen::sr65_base(here, &cfg.dossier, b)?);
                    f.extend(kinds::sr66_base(here, &cfg.dossier, b)?);
                    Ok(f)
                });
                match more {
                    Ok(f) => findings.extend(f),
                    Err(e) => {
                        eprintln!("acf check --base {b}: {e}");
                        return ExitCode::from(2);
                    }
                }
            }
            let (text, green) = report(&findings, reqs);
            let kinds = Dossier::load(&here.join(&cfg.dossier))
                .map(|d| {
                    let names: Vec<String> = trace::load_files(here)
                        .unwrap_or_default()
                        .into_iter()
                        .map(|(p, _)| p)
                        .collect();
                    let owner = kinds::owner_kinds(&cfg.legacy_records, &ref_dir(cfg));
                    kinds::counts(here, &d, &names, &owner)
                })
                .unwrap_or_default();
            print!("{text}{}{kinds}", debt::summary(left));
            if green {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(e) => {
            eprintln!("acf check: {e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chay_chuong_trinh_ngoai() {
        let git = vec!["git".to_string()];
        let (code, out) =
            run_external(&git, &["--version"], std::time::Duration::from_secs(30)).unwrap();
        assert_eq!(code, Some(0));
        assert!(out.starts_with("git version"), "{out}");
        let (code, _) = run_external(
            &git,
            &["no-such-subcommand-acf"],
            std::time::Duration::from_secs(30),
        )
        .unwrap();
        assert_eq!(code, Some(1));
        let e = run_external(&git, &["--version"], std::time::Duration::ZERO).unwrap_err();
        assert!(e.contains("took longer"), "{e}");
        let e = run_external(
            &["no-such-program-acf".to_string()],
            &[],
            std::time::Duration::from_secs(1),
        )
        .unwrap_err();
        assert!(e.starts_with("cannot run"), "{e}");
        assert_eq!(
            external_verdict("x", Some(0), "match\n"),
            Ok(reference::Verdict::Match)
        );
        assert_eq!(
            external_verdict("x", Some(1), "no match"),
            Ok(reference::Verdict::NoMatch)
        );
        assert_eq!(
            external_verdict("x", Some(1), "no address"),
            Ok(reference::Verdict::NoAddress)
        );
        assert!(external_verdict("x", Some(1), "match").is_err());
        assert!(external_verdict("x", None, "no match").is_err());
    }

    #[test]
    fn tep_rieng_khong_can_truy() {
        let c = config::parse("dossier = \"./hs/\"\nsr_map = \"m.toml\"\npublic_names = \"p.txt\"")
            .unwrap();
        let own = own_files(&c);
        for f in [
            "acf.toml",
            "acf-debt.txt",
            "m.toml",
            "p.txt",
            "hs/choices.md",
            "hs/solution-space/design.md",
        ] {
            assert!(own.iter().any(|x| x == f), "{f}: {own:?}");
        }
        assert_eq!(own.len(), 10);
        let own = own_files(&config::parse("dossier = \".\"").unwrap());
        assert!(own.iter().any(|x| x == "choices.md"), "{own:?}");
        assert!(
            !own.iter()
                .any(|x| x.starts_with('/') || x.starts_with("./")),
            "{own:?}"
        );
        let own = own_files(&config::parse("dossier = \"hs\\x\"").unwrap());
        assert!(own.iter().any(|x| x == "hs/x/choices.md"), "{own:?}");
    }

    #[test]
    fn dong_phien_ban() {
        assert_eq!(version_line(), format!("acf {}", env!("CARGO_PKG_VERSION")));
        assert!(version_line().starts_with("acf 0."));
    }

    #[test]
    fn ho_so_vua_init_xanh_va_noi_ro_chua_co_r() {
        if PROBLEM.is_empty() {
            return; // crate bị chép riêng (cargo mutants): không có mẫu
        }
        let d = testutil::dir(&[]);
        scaffold::init(&d, PROBLEM, SOLUTION, scaffold::TOML).unwrap();
        for cfg in [
            config::load(&d).unwrap(),
            config::parse("dossier = \"assurance-case\"\nowner_files = [\"choices.md\"]").unwrap(),
        ] {
            let (f, reqs) = check(&d, &cfg, None).unwrap();
            let red: Vec<_> = f
                .iter()
                .filter(|x| x.level == Level::Red)
                .map(|x| &x.msg)
                .collect();
            assert!(red.is_empty(), "{red:?}");
            assert_eq!(reqs, 0);
        }
    }

    #[test]
    fn dem_r_va_bao_do() {
        let d = testutil::dir(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "| ID | Requirement | Confirmed by, date |\n|---|---|---|\n| R-1 | a | owner, 12/12/2026 |\n| R-2 | b | owner, 12/12/2026 |\n"),
            ("solution-space.md", "| Requirement | System requirements | Domain knowledge | Status |\n|---|---|---|---|\n| R-1 | | | met |\n"),
            ("target/y.md", "[x](nowhere.md)\n"),
        ]);
        let (f, reqs) = check(&d, &config::Config::default(), None).unwrap();
        assert_eq!(reqs, 2);
        let (text, green) = report(&f, reqs);
        assert!(!green, "{text}");
        assert!(
            f.iter()
                .any(|x| x.level == Level::Red && x.msg.contains("R-2")),
            "{text}"
        );
        assert!(!text.contains("no requirements yet"));
        assert!(!text.contains("nowhere"), "{text}");
    }

    #[test]
    fn bao_cao_xanh_khi_khong_co_r() {
        let note = Finding {
            sr: "SR-9",
            file: "a.md".into(),
            line: 3,
            level: Level::Exempt,
            msg: "m".into(),
            fix: None,
        };
        let (text, green) = report(&[note], 0);
        assert!(green);
        assert_eq!(text, "NOTE  SR-9 a.md:3  m\n\nProof 1: green — 0 red; requirements checked: 0\nno requirements yet\n");
    }

    #[test]
    fn sr13_sr14_trong_check() {
        let d = testutil::dir(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "# P\n\n## Status\n"),
            ("solution-space.md", "# S\n"),
            ("k/src/lib.rs", "pub fn frobnicate() {}\n"),
        ]);
        let (f, _) = check(&d, &config::Config::default(), None).unwrap();
        let red: Vec<_> = f
            .iter()
            .filter(|x| x.level == Level::Red)
            .map(|x| (x.sr, x.line))
            .collect();
        assert!(red.contains(&("SR-13", 3)), "{red:?}");
        assert!(red.contains(&("SR-14", 1)), "{red:?}");
    }

    #[test]
    fn d28_chi_chay_khi_co_code_acf() {
        let files = [
            ("choices.md", "x\n"),
            ("problem-space.md", "# P\n"),
            ("solution-space.md", "# S\n"),
            ("acf/sr-map.toml", "[SR-1]\nchecks = [\"other/x.rs\"]\n"),
        ];
        let d28 = |d: &Path| {
            let (f, _) = check(d, &config::Config::default(), None).unwrap();
            f.iter().filter(|x| x.sr == "D-28").count()
        };
        assert_eq!(d28(&testutil::dir(&files)), 0);
        let d = testutil::dir(&files);
        testutil::write(&d, &[(trace::ACF_RS, "fn main() {}\n")]);
        assert_eq!(d28(&d), 1);
    }

    #[test]
    fn co_cua_check() {
        let s = |a: &[&str]| check_flags(&a.iter().map(|x| x.to_string()).collect::<Vec<_>>());
        assert_eq!(s(&[]), Some(CheckFlags::default()));
        let f = s(&["--mutants", "m", "--base", "b", "--cold-read", "l"]).unwrap();
        assert_eq!(
            (
                f.base.as_deref(),
                f.mutants.as_deref(),
                f.cold_read.as_deref()
            ),
            (Some("b"), Some("m"), Some("l"))
        );
        assert_eq!(s(&["--base"]), None);
        assert_eq!(s(&["--x", "1"]), None);
        assert_eq!(s(&["--base", "a", "--base", "b"]), None);
    }

    #[test]
    fn link_hong_trong_ho_so_bi_bat() {
        let d = testutil::dir(&[
            (
                "choices.md",
                "[a](.hidden/z.md) [b](problem-space.md#none)\n",
            ),
            ("problem-space.md", "# P\n"),
            ("solution-space.md", "# S\n"),
            (".hidden/z.md", "z\n"),
        ]);
        let (f, _) = check(&d, &config::Config::default(), None).unwrap();
        let red: Vec<_> = f
            .iter()
            .filter(|x| x.level == Level::Red)
            .map(|x| x.msg.clone())
            .collect();
        assert_eq!(red.len(), 2, "{red:?}");
    }

    #[test]
    fn acf_toml_bat_them_luat() {
        let spec = "| ID | System requirement | Trace |\n|---|---|---|\n| SR-1 | a | R-1 |\n| SR-2 | b | R-1 |\n";
        let req = "| ID | Requirement | Confirmed by, date |\n|---|---|---|\n| R-1 | a | owner, 12/12/2026 |\n";
        let d = testutil::dir(&[
            (
                "acf.toml",
                "dossier = \"docs\"\nsr_map = \"map.toml\"\npublic_names = \"names.txt\"\nrequire_trace = true\n",
            ),
            ("docs/choices.md", "x\n"),
            ("docs/problem-space.md", req),
            ("docs/solution-space.md", spec),
            ("map.toml", "[SR-1]\nchecks = [\"src/a.rs\"]\n"),
            ("names.txt", "acf.toml\ndocs\nmap.toml\nnames.txt\nsrc\n"),
            ("src/a.rs", "// SR-1\n"),
            ("src/b.rs", "// không truy gì\n"),
            ("extra.md", "x\n"),
        ]);
        let cfg = config::load(&d).unwrap();
        let (f, reqs) = check(&d, &cfg, None).unwrap();
        assert_eq!(reqs, 1);
        let red: Vec<_> = f
            .iter()
            .filter(|x| x.level == Level::Red)
            .map(|x| format!("{} {} {}", x.sr, x.file.display(), x.msg))
            .collect();
        let has = |sr: &str, s: &str| red.iter().any(|r| r.starts_with(sr) && r.contains(s));
        assert!(has("SR-7", "b.rs"), "{red:?}");
        for own in ["acf.toml", "map.toml", "names.txt "] {
            assert!(!has("SR-7", own), "{own}: {red:?}");
        }
        assert!(!has("SR-7", "a.rs"), "{red:?}");
        assert!(has("SR-18", "SR-2"), "{red:?}");
        assert!(!has("SR-18", "SR-1 "), "{red:?}");
        assert!(has("SR-17", "`extra.md`"), "{red:?}");
        // `require_trace` tắt: không chạy SR-7, các luật khác vẫn chạy.
        let off = config::Config {
            require_trace: false,
            ..cfg.clone()
        };
        let (f, _) = check(&d, &off, None).unwrap();
        assert!(f.iter().all(|x| x.sr != "SR-7"));
        assert!(f.iter().any(|x| x.sr == "SR-17"));
        // Không có acf.toml: không chạy SR-7, SR-17, SR-18.
        let (f, _) = check(
            &d,
            &config::Config {
                dossier: "docs".into(),
                ..config::Config::default()
            },
            None,
        )
        .unwrap();
        assert!(f
            .iter()
            .all(|x| !["SR-7", "SR-17", "SR-18"].contains(&x.sr)));
    }

    #[test]
    fn bo_tep_gitignore_bo() {
        // Tệp `.gitignore` loại không được xét; tệp mới chưa theo dõi mà không bị loại thì có.
        let d = testutil::repo(&[
            ("acf.toml", "dossier = \".\"\n"),
            (".gitignore", "node_modules/\nignored.md\n"),
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            ("solution-space.md", "x\n"),
        ]);
        testutil::write(
            &d,
            &[
                ("node_modules/p/README.md", "[a](missing.md)\n"),
                ("ignored.md", "[a](missing.md)\n"),
                ("new.md", "[a](missing.md)\n"),
            ],
        );
        let (f, _) = check(&d, &config::load(&d).unwrap(), None).unwrap();
        let files: Vec<_> = f
            .iter()
            .map(|x| x.file.to_string_lossy().to_string())
            .collect();
        assert!(files.iter().any(|x| x == "new.md"), "{files:?}");
        assert!(
            !files
                .iter()
                .any(|x| x.starts_with("node_modules") || x == "ignored.md"),
            "{files:?}"
        );
        assert_eq!(
            config::root_names(&d),
            [
                ".gitignore",
                "acf.toml",
                "choices.md",
                "new.md",
                "problem-space.md",
                "solution-space.md"
            ]
            .iter()
            .map(|s| s.to_string())
            .collect()
        );
        // SR-37: tên ở gốc bị `.gitignore` loại không thành từ của dự án.
        let words = crate::assurance_case::subdomain::root_words(&d);
        assert!(words.iter().any(|w| w.join(" ") == "new"), "{words:?}");
        assert!(
            !words
                .iter()
                .any(|w| w.iter().any(|x| x == "node" || x == "modules")),
            "{words:?}"
        );
        // Tệp git còn theo dõi mà đã xoá khỏi đĩa không được tính.
        std::fs::remove_file(d.join("choices.md")).unwrap();
        let paths = crate::trace::project_paths(&d).unwrap();
        assert!(!paths.contains(&"choices.md".to_string()), "{paths:?}");
        testutil::write(&d, &[("choices.md", "x\n")]);
        let cold = crate::fitness_function::coldread::repo_files(&d);
        assert!(
            !cold.iter().any(|x| x.starts_with("node_modules")),
            "{cold:?}"
        );
        assert!(cold.contains(&"new.md".to_string()), "{cold:?}");
    }

    #[test]
    fn sr7_chay_khi_co_danh_sach_no() {
        // Chưa có R hay Goal: SR-7 không chạy, trừ khi đã có danh sách nợ (C-147).
        let files = [
            ("acf.toml", "require_trace = true\n"),
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            ("solution-space.md", "x\n"),
        ];
        let d = testutil::dir(&files);
        let (f, _) = check(&d, &config::load(&d).unwrap(), None).unwrap();
        assert!(!f.iter().any(|x| x.sr == "SR-7"), "{f:?}");
        testutil::write(&d, &[(debt::FILE, "# no\n")]);
        let (f, _) = check(&d, &config::load(&d).unwrap(), None).unwrap();
        assert!(
            f.iter()
                .any(|x| x.sr == "SR-7" && x.file == Path::new("solution-space.md")),
            "{f:?}"
        );
    }

    #[test]
    fn sr7_chay_khi_moi_co_goal() {
        let d = testutil::dir(&[
            ("acf.toml", "require_trace = true\n"),
            ("choices.md", "x\n"),
            (
                "problem-space.md",
                "| ID | Goal |\n|---|---|\n| G-1 | a |\n",
            ),
            ("solution-space.md", "x\n"),
        ]);
        let (f, _) = check(&d, &config::load(&d).unwrap(), None).unwrap();
        assert!(
            f.iter()
                .any(|x| x.sr == "SR-7" && x.file == Path::new("solution-space.md")),
            "{f:?}"
        );
        // Trong repo git: chỉ xét tệp git theo dõi.
        let d = testutil::repo(&[
            ("acf.toml", "require_trace = true\n"),
            ("choices.md", "x\n"),
            (
                "problem-space.md",
                "| ID | Goal |\n|---|---|\n| G-1 | a |\n",
            ),
            ("solution-space.md", "x\n"),
        ]);
        testutil::write(&d, &[("junk.txt", "j\n")]);
        let (f, _) = check(&d, &config::load(&d).unwrap(), None).unwrap();
        let sr7: Vec<_> = f
            .iter()
            .filter(|x| x.sr == "SR-7")
            .map(|x| &x.file)
            .collect();
        assert!(
            sr7.contains(&&std::path::PathBuf::from("solution-space.md")),
            "{sr7:?}"
        );
        assert!(
            !sr7.contains(&&std::path::PathBuf::from("junk.txt")),
            "{sr7:?}"
        );
    }
}
