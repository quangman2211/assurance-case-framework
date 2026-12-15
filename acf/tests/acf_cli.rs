//! Chạy thẳng tệp `acf`: đầu ra và mã thoát.

use std::path::PathBuf;
use std::process::Command;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("acf-cli-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn acf(args: &[&str], dir: &PathBuf) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_acf"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8_lossy(&o.stdout).into(),
        String::from_utf8_lossy(&o.stderr).into(),
    )
}

#[test]
fn version() {
    let (code, out, _) = acf(&["--version"], &tmp("v"));
    assert_eq!(code, 0);
    assert_eq!(out, format!("acf {}\n", env!("CARGO_PKG_VERSION")));
}

#[test]
fn init_roi_check_roi_init_lai() {
    let d = tmp("i");
    let (code, out, _) = acf(&["init"], &d);
    assert_eq!(code, 0);
    assert_eq!(out.lines().count(), 7, "{out}");
    let (code, out, _) = acf(&["check"], &d);
    // Mẫu rỗng (crate chép riêng) thì hồ sơ vẫn đọc được; có mẫu thì phải xanh.
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("requirements checked: 0\nno requirements yet\n"),
        "{out}"
    );
    let (code, _, err) = acf(&["init"], &d);
    assert_eq!(code, 1);
    assert!(err.contains("assurance-case, acf.toml"), "{err}");
}

#[test]
fn check_khong_co_ho_so_va_lenh_la() {
    let d = tmp("n");
    assert_eq!(acf(&["check"], &d).0, 2);
    assert_eq!(acf(&["nope"], &d).0, 2);
}

#[test]
fn acf_toml_sai_thi_ma_2() {
    let d = tmp("t");
    std::fs::write(d.join("acf.toml"), "dossier = \"a\"\nfoo = \"b\"\n").unwrap();
    let (code, _, err) = acf(&["check"], &d);
    assert_eq!(code, 2);
    assert!(err.starts_with("acf.toml:2: unknown key `foo`"), "{err}");
}

#[test]
fn guard_install() {
    let d = tmp("g");
    assert_eq!(acf(&["guard", "install", "an"], &d).0, 2);
    std::fs::create_dir_all(d.join(".git")).unwrap();
    std::fs::write(d.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    let (code, out, _) = acf(&["guard", "install", "an"], &d);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.starts_with("created .github/CODEOWNERS\ncreated .github/workflows/acf.yml\n"),
        "{out}"
    );
    // `.git` dựng tay, không có nhánh nào: không đoán nhánh chính, để chỗ trống.
    assert!(out.contains("branches/<main branch>/protection"), "{out}");
    let (code, _, err) = acf(&["guard", "install", "an"], &d);
    assert_eq!(code, 1);
    assert!(err.contains("already exists, nothing written"), "{err}");
    assert!(
        err.contains(".github/CODEOWNERS, .github/workflows/acf.yml"),
        "{err}"
    );
    assert_eq!(acf(&["guard", "install"], &d).0, 2);
    std::fs::write(d.join("acf.toml"), "bad\n").unwrap();
    assert_eq!(acf(&["guard", "install", "an"], &d).0, 2);
    // Repo đã có workflow: vẫn ghi CODEOWNERS, báo tệp giữ nguyên; lệnh bảo vệ nhánh dùng nhánh
    // chính, không dùng nhánh đang đứng.
    let e = tmp("g2");
    git_ok(&e, &["init", "-q", "-b", "main"]);
    git_ok(
        &e,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "a",
        ],
    );
    git_ok(&e, &["checkout", "-q", "-b", "acf-guard"]);
    std::fs::create_dir_all(e.join(".github/workflows")).unwrap();
    std::fs::write(e.join(".github/workflows/acf.yml"), "name: cu\n").unwrap();
    let (code, out, err) = acf(&["guard", "install", "an"], &e);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.starts_with("created .github/CODEOWNERS\nkept .github/workflows/acf.yml: it already exists, not changed\n"),
        "{out}"
    );
    assert!(out.contains("branches/main/protection"), "{out}");
    assert!(!out.contains("branches/acf-guard/"), "{out}");
    assert!(out.contains("Commit `.github/CODEOWNERS`, then"), "{out}");
    // CODEOWNERS có sẵn: giữ, in các dòng cần có; `.github` là tệp thì không ghi được: mã 2.
    let h = tmp("g3");
    git_ok(&h, &["init", "-q", "-b", "main"]);
    std::fs::write(h.join("CODEOWNERS"), "* @y\n").unwrap();
    let (code, out, _) = acf(&["guard", "install", "an"], &h);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains(
            "kept CODEOWNERS: it already exists, not changed\n  make sure it has these lines:\n"
        ),
        "{out}"
    );
    assert!(out.contains("/acf.toml @an"), "{out}");
    let k = tmp("g4");
    git_ok(&k, &["init", "-q", "-b", "main"]);
    std::fs::write(k.join(".github"), "tep\n").unwrap();
    let (code, _, err) = acf(&["guard", "install", "an"], &k);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("cannot write .github/CODEOWNERS"), "{err}");
    // Một tệp ghi được, tệp kia hỏng: mã 2, báo tệp hỏng, không in lệnh bảo vệ nhánh.
    let m = tmp("g5");
    git_ok(&m, &["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(m.join(".github")).unwrap();
    std::fs::write(m.join(".github/workflows"), "tep\n").unwrap();
    let (code, out, err) = acf(&["guard", "install", "an"], &m);
    assert_eq!(code, 2, "{out}{err}");
    assert!(out.contains("created .github/CODEOWNERS"), "{out}");
    assert!(
        err.contains("cannot write .github/workflows/acf.yml"),
        "{err}"
    );
    assert!(!out.contains("protection"), "{out}");
}

#[test]
fn check_base_khong_phai_git() {
    let d = tmp("b");
    assert_eq!(acf(&["init"], &d).0, 0);
    let (code, _, err) = acf(&["check", "--base", "main"], &d);
    assert_eq!(code, 2);
    assert!(err.starts_with("acf check --base main: "), "{err}");
    assert_eq!(acf(&["check", "--base"], &d).0, 2);
    assert_eq!(acf(&["check", "x"], &d).0, 2);
}

#[test]
fn method_in_buoc() {
    let d = tmp("m");
    let (code, out, _) = acf(&["method"], &d);
    assert_eq!(
        (code, out.as_str()),
        (0, "No method pack enabled. Available: ddd\n")
    );
    std::fs::write(d.join("acf.toml"), "methods = [\"ddd\"]\n").unwrap();
    let (code, out, _) = acf(&["method"], &d);
    assert_eq!(code, 0);
    assert!(out.starts_with("ddd 1. "), "{out}");
    assert_eq!(acf(&["method", "x"], &d).0, 2);
    std::fs::write(d.join("acf.toml"), "methods = [\"zzz\"]\n").unwrap();
    let (code, _, err) = acf(&["method"], &d);
    assert_eq!(code, 2);
    assert!(err.contains("unknown method pack `zzz`"), "{err}");
}

#[test]
fn init_method_va_method_add() {
    let d = tmp("im");
    assert_eq!(acf(&["init", "--method", "zzz"], &d).0, 2);
    assert!(!d.join("assurance-case").exists());
    assert_eq!(
        acf(&["init", "--foo", "ddd"], &d).0,
        2,
        "only --method takes a pack"
    );
    assert!(!d.join("assurance-case").exists());
    let (code, out, _) = acf(&["init", "--method", "ddd"], &d);
    assert_eq!(code, 0, "{out}");
    assert!(out.ends_with("created acf.toml\n"), "{out}");
    assert_eq!(
        std::fs::read_to_string(d.join("acf.toml")).unwrap(),
        "dossier = \"assurance-case\"\nrequire_trace = true\nmethods = [\"ddd\"]\n"
    );
    let dk = std::fs::read_to_string(d.join("assurance-case/problem-space/domain-knowledge.md"))
        .unwrap();
    if dk.contains("Subdomains") {
        assert!(
            dk.contains("| Subdomain | Actor | Use case | Entity |"),
            "{dk}"
        );
        assert!(dk.contains("> Before filling this table"), "{dk}");
        assert_eq!(
            acf(&["check"], &d).0,
            0,
            "fresh dossier with the pack is green"
        );
        let (code, _, err) = acf(&["method", "add", "ddd"], &d);
        assert_eq!(code, 1, "already enabled: {err}");
    }
    let (code, _, err) = acf(&["init", "--method", "ddd"], &d);
    assert_eq!(code, 1);
    assert!(err.contains("acf.toml"), "{err}");
    assert_eq!(acf(&["method", "add", "zzz"], &d).0, 2);
    let e = tmp("ie");
    assert_eq!(acf(&["method", "add", "ddd"], &e).0, 2, "no dossier");
}

#[test]
fn method_add_tren_ho_so_cu() {
    let d = tmp("ma");
    std::fs::create_dir_all(d.join("problem-space")).unwrap();
    std::fs::write(d.join("problem-space/domain-knowledge.md"), "| ID | Subdomain | Type (core, supporting, generic) |\n|---|---|---|\n| SD-1 | a | core |\n").unwrap();
    std::fs::write(d.join("acf.toml"), "dossier = \".\"\n").unwrap();
    let (code, out, err) = acf(&["method", "add", "ddd"], &d);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(
        std::fs::read_to_string(d.join("acf.toml")).unwrap(),
        "dossier = \".\"\nmethods = [\"ddd\"]\n"
    );
    let dk = std::fs::read_to_string(d.join("problem-space/domain-knowledge.md")).unwrap();
    assert!(dk.contains("| SD-1 | a |  |  |  | core |"), "{dk}");
    std::fs::write(d.join("problem-space/domain-knowledge.md"), "no table\n").unwrap();
    std::fs::write(d.join("acf.toml"), "").unwrap();
    assert_eq!(
        acf(&["method", "add", "ddd"], &d).0,
        2,
        "no Subdomains table"
    );
}

#[test]
fn sr37_khi_bat_ddd() {
    let d = tmp("s37");
    std::fs::create_dir_all(d.join("problem-space")).unwrap();
    std::fs::create_dir_all(d.join("solution-space")).unwrap();
    std::fs::write(
        d.join("choices.md"),
        "| ID | Choice | Decided by, date |\n|---|---|---|\n",
    )
    .unwrap();
    std::fs::write(
        d.join("problem-space/requirements.md"),
        "| ID | Requirement |\n|---|---|\n| R-1 | r |\n",
    )
    .unwrap();
    std::fs::write(
        d.join("problem-space/domain-knowledge.md"),
        "| ID | Subdomain | Actor | Use case | Entity | Type | Source |\n|---|---|---|---|---|---|---|\n| SD-1 | Sales |  | Buy | Ticket | core | R-1 |\n",
    )
    .unwrap();
    let (code, out, _) = acf(&["check"], &d);
    assert!(!out.contains("SR-37"), "pack off: {out}");
    assert_eq!(code, 0, "{out}");
    std::fs::write(d.join("acf.toml"), "methods = [\"ddd\"]\n").unwrap();
    let (code, out, _) = acf(&["check"], &d);
    let out = out.replace('\\', "/");
    assert!(
        out.contains("RED   SR-37 problem-space/domain-knowledge.md:3  SD-1: `actor` is empty"),
        "{out}"
    );
    assert_eq!(code, 1, "{out}");
}

#[test]
fn ref_kho_cuc_bo() {
    let d = tmp("ref");
    assert_eq!(acf(&["ref", "search", "x"], &d).0, 2, "no folder");
    std::fs::create_dir_all(d.join("references")).unwrap();
    std::fs::write(
        d.join("references/ddd.md"),
        "# One\n\nCore  subdomains are\noften complex.\n\nSecond.\n",
    )
    .unwrap();
    std::fs::write(d.join("references/bad name.md"), "x").unwrap();
    let (code, out, err) = acf(&["ref", "search", "CORE"], &d);
    assert_eq!(
        (code, out.as_str()),
        (
            0,
            "ddd section 1 paragraph 1: Core subdomains are often complex.\n"
        ),
        "{err}"
    );
    assert!(err.contains("skipped bad name.md"), "{err}");
    assert_eq!(acf(&["ref", "search", "zzz"], &d).0, 1);
    let (code, out, _) = acf(&["ref", "read", "ddd", "1", "1"], &d);
    assert_eq!(
        (code, out.as_str()),
        (0, "Core  subdomains are\noften complex.\n")
    );
    let (code, _, err) = acf(&["ref", "read", "ddd", "1", "3"], &d);
    assert_eq!((code, err.ends_with("\nno address\n")), (1, true), "{err}");
    let v = |q: &str, p: &str| acf(&["ref", "verify", "ddd", "1", p, q], &d);
    let (code, out, _) = v("subdomains are often", "1");
    assert_eq!((code, out.as_str()), (0, "match\n"));
    assert_eq!(v("Subdomains", "1").1, "no match\n");
    assert_eq!(v("Subdomains", "1").0, 1);
    assert_eq!(v("x", "0").1, "no address\n");
    for bad in [
        &["ref"][..],
        &["ref", "search"],
        &["ref", "read", "ddd", "1"],
        &["ref", "read", "ddd", "-1", "1"],
        &["ref", "read", "ddd", "+1", "1"],
        &["ref", "read", "ddd", "", "1"],
        &["ref", "read", "ddd", "1", "x"],
        &["ref", "verify", "ddd", "1", "1"],
        &["ref", "verify", "ddd", "1", "1", "a", "b"],
        &["ref", "x"],
    ] {
        assert_eq!(acf(bad, &d).0, 2, "{bad:?}");
    }
    std::fs::write(d.join("acf.toml"), "references = \"../x\"\n").unwrap();
    assert_eq!(acf(&["ref", "search", "core"], &d).0, 2);
}

#[test]
fn ref_chuong_trinh_ngoai() {
    let d = tmp("refx");
    let me = env!("CARGO_BIN_EXE_acf").replace('\\', "/");
    std::fs::write(
        d.join("acf.toml"),
        format!("reference_command = [\"{me}\", \"--version\"]\n"),
    )
    .unwrap();
    let (code, out, _) = acf(&["ref", "search", "x"], &d);
    assert_eq!(code, 0);
    assert!(out.starts_with("acf "), "{out}");
    assert_eq!(
        acf(&["ref", "read", "x"], &d).0,
        2,
        "usage checked before running"
    );
    std::fs::write(d.join("acf.toml"), "reference_command = [\"git\"]\n").unwrap();
    let (code, _, err) = acf(&["ref", "search", "x"], &d);
    assert_eq!(code, 1, "exit code passes through: {err}");
    std::fs::write(
        d.join("acf.toml"),
        "reference_command = [\"no-such-program-acf\"]\n",
    )
    .unwrap();
    let (code, _, err) = acf(&["ref", "search", "x"], &d);
    assert_eq!(code, 2);
    assert!(err.contains("cannot run"), "{err}");
}

#[test]
fn sr41_kiem_cau_trich() {
    let d = tmp("s41");
    std::fs::create_dir_all(d.join("problem-space")).unwrap();
    std::fs::create_dir_all(d.join("solution-space")).unwrap();
    std::fs::write(
        d.join("choices.md"),
        "| ID | Choice | Decided by, date |\n|---|---|---|\n",
    )
    .unwrap();
    std::fs::write(
        d.join("notes.md"),
        "Evans: \"bounded context\" (ddd section 1 paragraph 1)\n",
    )
    .unwrap();
    // Chưa có kho: chỉ báo.
    let (code, out, err) = acf(&["check"], &d);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains("NOTE  SR-41") && out.contains("no reference source"),
        "{out}"
    );
    // Kho có sách, câu sai: đỏ chặn. Sách trong kho không bị SR-13, SR-23 xét.
    std::fs::create_dir_all(d.join("references")).unwrap();
    std::fs::write(
        d.join("references/ddd.md"),
        "# One\nA bounded  context is a boundary.\n[broken](nowhere.md) \"x\" (choices.md#C-9)\n",
    )
    .unwrap();
    let (code, out, _) = acf(&["check"], &d);
    assert_eq!(code, 0, "match: {out}");
    assert!(!out.contains("references"), "{out}");
    std::fs::write(
        d.join("notes.md"),
        "Evans: \"bounded box\" (ddd section 1 paragraph 1)\n",
    )
    .unwrap();
    let (code, out, _) = acf(&["check"], &d);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("RED   SR-41")
            && out.contains("\"bounded box\" is not in ddd section 1 paragraph 1"),
        "{out}"
    );
    // Hai tệp cùng mã: lỗi cấu hình.
    std::fs::write(d.join("references/DDD.txt"), "x").unwrap();
    let (code, _, err) = acf(&["check"], &d);
    if code != 1 {
        assert_eq!(code, 2);
        assert!(err.contains("same id"), "{err}");
    }
    let _ = std::fs::remove_file(d.join("references/DDD.txt"));
    // Nguồn ngoài trả lời lạ: lỗi cấu hình, mã 2.
    let me = env!("CARGO_BIN_EXE_acf").replace('\\', "/");
    std::fs::write(
        d.join("acf.toml"),
        format!("reference_command = [\"{me}\", \"--version\"]\n"),
    )
    .unwrap();
    let (code, _, err) = acf(&["check"], &d);
    assert_eq!(code, 2, "{err}");
    assert!(
        err.contains("reference source:") && err.contains("answered"),
        "{err}"
    );
}

#[test]
fn sr41_base_chi_chay_lenh_cua_nhanh_dich() {
    let d = tmp("s41b");
    let g = |a: &[&str]| {
        assert!(
            Command::new("git")
                .args(a)
                .current_dir(&d)
                .output()
                .unwrap()
                .status
                .success(),
            "{a:?}"
        );
    };
    g(&["init", "-q", "-b", "base"]);
    g(&["config", "user.name", "t"]);
    g(&["config", "user.email", "t@t"]);
    std::fs::create_dir_all(d.join("problem-space")).unwrap();
    std::fs::create_dir_all(d.join("solution-space")).unwrap();
    std::fs::write(
        d.join("choices.md"),
        "| ID | Choice | Decided by, date |\n|---|---|---|\n",
    )
    .unwrap();
    std::fs::write(d.join("notes.md"), "\"q\" (ddd section 1 paragraph 1)\n").unwrap();
    let me = env!("CARGO_BIN_EXE_acf").replace('\\', "/");
    let toml = |extra: &str| format!("reference_command = [\"{me}\", \"--version\"{extra}]\n");
    std::fs::write(d.join("acf.toml"), toml("")).unwrap();
    g(&["add", "-A"]);
    g(&["commit", "-q", "-m", "base"]);
    g(&["checkout", "-q", "-b", "pr"]);
    // Cùng lệnh với nhánh đích: được chạy (trả lời lạ nên mã 2).
    let (code, _, err) = acf(&["check", "--base", "base"], &d);
    assert_eq!(code, 2, "{err}");
    // PR đổi lệnh: không chạy, câu trích chỉ báo.
    std::fs::write(d.join("acf.toml"), toml(", \"x\"")).unwrap();
    g(&["commit", "-qam", "đổi lệnh"]);
    let (code, out, err) = acf(&["check", "--base", "base"], &d);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("no reference source"), "{out}");
}

#[test]
fn sr42_kho_mo_khoa_co_han() {
    let d = tmp("s42");
    std::fs::create_dir_all(d.join("problem-space")).unwrap();
    std::fs::create_dir_all(d.join("solution-space")).unwrap();
    std::fs::create_dir_all(d.join("references")).unwrap();
    std::fs::write(
        d.join("choices.md"),
        "| ID | Choice | Decided by, date |\n|---|---|---|\n",
    )
    .unwrap();
    std::fs::write(d.join("CODEOWNERS"), "/acf.toml @an\n").unwrap();
    let (code, out, _) = acf(&["check"], &d);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("RED   SR-42 CODEOWNERS:1  `/references/` is not locked in CODEOWNERS and acf.toml has no `references_unlocked_until`\n      fix: the owner adds the line \"/references/ @an\" to CODEOWNERS, or the owner sets references_unlocked_until = \"YYYY-MM-DD\" in acf.toml (both are owner files)\n"),
        "{out}"
    );
    std::fs::write(
        d.join("acf.toml"),
        "references_unlocked_until = \"2999-01-01\"\n",
    )
    .unwrap();
    let (code, out, _) = acf(&["check"], &d);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("references unlocked until 2999-01-01"),
        "{out}"
    );
    std::fs::write(
        d.join("acf.toml"),
        "references_unlocked_until = \"2000-01-01\"\n",
    )
    .unwrap();
    assert_eq!(acf(&["check"], &d).0, 1);
    std::fs::write(d.join("CODEOWNERS"), "/acf.toml @an\n/references/ @an\n").unwrap();
    let (code, out, _) = acf(&["check"], &d);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("SR-42"), "{out}");
}

/// Lệnh công cụ; mã 2 in ra stderr, mã khác in ra stdout.
#[test]
fn lenh_cong_cu() {
    let d = tmp("tools");
    std::fs::write(d.join("r.txt"), "STALE a\n1 stale\n").unwrap();
    let (code, out, err) = acf(&["docs", "report", "r.txt"], &d);
    assert_eq!(
        (code, out.as_str(), err.as_str()),
        (1, "red (1 stale)\n", "")
    );
    let (code, out, err) = acf(&["docs", "report", "none.txt"], &d);
    assert_eq!(
        (code, out.as_str(), err.as_str()),
        (2, "", "cannot read none.txt\n")
    );
    let (code, out, _) = acf(&["docs", "prompt"], &d);
    assert_eq!(code, 0);
    assert!(out.starts_with("Documentation cold read"), "{out}");
    let (code, _, err) = acf(&["docs", "nope"], &d);
    assert_eq!(code, 2);
    assert!(err.starts_with("usage: acf"), "{err}");
}

/// Cờ `--mutants`, `--cold-read` và hai khoá đi kèm.
#[test]
fn co_mutants_va_cold_read() {
    let d = tmp("flags");
    assert_eq!(acf(&["init"], &d).0, 0);
    let w = |p: &str, t: &str| std::fs::write(d.join(p), t).unwrap();
    w("m.txt", "src/x.rs:1:1: replace a\n");
    let (code, out, _) = acf(&["check", "--mutants", "m.txt"], &d);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("RED   SR-11 m.txt:1  surviving mutant not explained"),
        "{out}"
    );
    assert_eq!(acf(&["check", "--mutants", "none.txt"], &d).0, 0);
    w(
        "ex.toml",
        "[[equivalent]]\nmutant = \"src/x.rs:1:1: replace a\"\nreason = \"r\"\n",
    );
    let toml = std::fs::read_to_string(d.join("acf.toml")).unwrap();
    w(
        "acf.toml",
        &format!("{toml}mutants_explained = \"ex.toml\"\n"),
    );
    assert_eq!(acf(&["check", "--mutants", "m.txt"], &d).0, 0);
    let read = r#"{"message": {"content": [{"type": "tool_use", "name": "Read", "input": {"file_path": "m.txt"}}]}}"#;
    w("log.jsonl", read);
    let (code, out, _) = acf(&["check", "--cold-read", "log.jsonl"], &d);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("MARK  SR-15 log.jsonl:0  read outside the allowed list: Read: m.txt"),
        "{out}"
    );
    w("allow.txt", "m.txt\n");
    w(
        "acf.toml",
        &format!("{toml}cold_read_allow = \"allow.txt\"\n"),
    );
    let (_, out, _) = acf(&["check", "--cold-read", "log.jsonl"], &d);
    assert!(!out.contains("SR-15"), "{out}");
    let (code, _, err) = acf(&["check", "--cold-read", "none.jsonl"], &d);
    assert_eq!(code, 2);
    assert!(
        err.starts_with("acf check --cold-read none.jsonl:"),
        "{err}"
    );
    assert_eq!(acf(&["check", "--base"], &d).0, 2);
}

fn git_ok(d: &PathBuf, a: &[&str]) {
    let o = Command::new("git").args(a).current_dir(d).output().unwrap();
    assert!(o.status.success(), "{a:?}");
}

#[test]
fn tep_co_loai_chi_chiu_luat_cua_loai() {
    // C-149, C-150: sổ chỉ ghi thêm và hồ sơ cũ không bị SR-7 bắt truy về R, không bị SR-59
    // coi là chưa áp; chúng chỉ chịu SR-63 và SR-62.
    let d = tmp("kinds");
    let g = |a: &[&str]| git_ok(&d, a);
    g(&["init", "-q", "-b", "base"]);
    g(&["config", "user.name", "t"]);
    g(&["config", "user.email", "t@t"]);
    assert_eq!(acf(&["init"], &d).0, 0);
    let w = |p: &str, t: &str| {
        let p = d.join(p);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, t).unwrap();
    };
    let design = "assurance-case/solution-space/design.md";
    let text = std::fs::read_to_string(d.join(design)).unwrap();
    w(
        design,
        &text.replace(
            "|---|---|---|\n\nKinds",
            "|---|---|---|\n| `./docs/so/` | append-only | test |\n| `docs/nhật-ký.md` | append-only | test |\n\nKinds",
        ),
    );
    assert!(std::fs::read_to_string(d.join(design))
        .unwrap()
        .contains("`./docs/so/`"));
    // Hồ sơ mới có một mã để lời trỏ trỏ tới.
    let spec = "assurance-case/solution-space/specification.md";
    let s = std::fs::read_to_string(d.join(spec)).unwrap();
    w(
        spec,
        &format!("{s}\n| ID | Note |\n|---|---|\n| D-1 | x |\n"),
    );
    let toml = std::fs::read_to_string(d.join("acf.toml")).unwrap();
    w(
        "acf.toml",
        &format!("{toml}legacy_records = [\"./docs/old/\"]\n"),
    );
    w("docs/so/log.md", "a\nb\n");
    w("docs/nhật-ký.md", "a\nb\n");
    w("docs/old/r.md", "| R-1 | x |\n| R-2 | y |\n");
    w("notes.md", "n\n");
    g(&["add", "-A"]);
    let (code, out, err) = acf(&["debt", "record"], &d);
    assert_eq!(code, 0, "{out}{err}");
    let debt = std::fs::read_to_string(d.join("acf-debt.txt")).unwrap();
    assert!(debt.contains("SR-7\tnotes.md"), "{debt}");
    assert!(
        !debt.contains("docs/"),
        "debt record bỏ tệp đã có loại: {debt}"
    );
    // Dòng nợ cũ của tệp đã có loại (ghi trước khi khai loại) thì đỏ, kèm cách sửa: xoá đi.
    w("acf-debt.txt", &format!("{debt}SR-7\tdocs/so/log.md\tu\n"));
    let (code, out, _) = acf(&["check"], &d);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("`SR-7 docs/so/log.md u` no longer happens"),
        "{out}"
    );
    w("acf-debt.txt", &debt);
    g(&["add", "-A"]);
    g(&["commit", "-q", "-m", "base"]);
    g(&["checkout", "-q", "-b", "pr"]);
    let check = |want: i32, has: &str, case: &str| {
        let (code, out, err) = acf(&["check", "--base", "base"], &d);
        assert_eq!(code, want, "{case}: {out}{err}");
        assert!(out.contains(has), "{case}: {out}");
        assert!(!out.contains("SR-59"), "{case}: {out}");
        g(&["checkout", "-q", "."]);
        let _ = std::fs::remove_file(d.join("docs/so/new.rs"));
    };
    check(0, "green", "nhánh chưa đổi gì");
    w("docs/so/log.md", "a\nb\nc\n");
    check(0, "green", "thêm dòng cuối sổ");
    w("docs/nhật-ký.md", "a\nb\nc\n");
    check(0, "green", "thêm dòng cuối sổ tên có dấu");
    w("docs/old/r.md", "| R-1 | x |\n");
    check(0, "green", "xoá dòng hồ sơ cũ");
    w("docs/old/r.md", "| R-1 | moved to D-1 |\n| R-2 | y |\n");
    check(0, "green", "đổi dòng hồ sơ cũ thành lời trỏ");
    w("docs/old/r.md", "| R-1 | moved to KL-1 |\n| R-2 | y |\n");
    check(1, "does not define", "lời trỏ treo");
    w("docs/so/log.md", "a\nX\n");
    check(1, "SR-63", "sửa giữa sổ");
    w("docs/nhật-ký.md", "X\nb\n");
    check(1, "SR-63 docs/nhật-ký.md:1", "sửa sổ tên có dấu");
    w("docs/old/r.md", "| R-1 | x |\n| R-2 | y |\n| R-3 | z |\n");
    check(1, "SR-62", "thêm cuối hồ sơ cũ");
    // Tệp văn bản mới dưới thư mục khai là sổ: phải khai riêng (SR-63), không lọt SR-7.
    w("docs/so/plan.md", "p\n");
    g(&["add", "docs/so/plan.md"]);
    check(
        1,
        "new file in a folder declared append-only",
        "tệp mới dưới thư mục sổ",
    );
    g(&["rm", "-q", "--cached", "docs/so/plan.md"]);
    std::fs::remove_file(d.join("docs/so/plan.md")).unwrap();
    // Khai thư mục sổ không miễn được tệp code mới trong đó: vẫn phải truy về R.
    w("docs/so/new.rs", "fn a() {}\n");
    g(&["add", "docs/so/new.rs"]);
    check(1, "SR-7 docs/so/new.rs", "tệp code dưới thư mục sổ");
    g(&["rm", "-q", "--cached", "docs/so/new.rs"]);
}

#[test]
fn sr65_luu_tru_dong_bang() {
    // C-150: tệp khai `frozen` không đổi được, nhờ `acf check --base`, không nhờ CODEOWNERS.
    let d = tmp("frozen");
    let g = |a: &[&str]| git_ok(&d, a);
    g(&["init", "-q", "-b", "base"]);
    g(&["config", "user.name", "t"]);
    g(&["config", "user.email", "t@t"]);
    assert_eq!(acf(&["init"], &d).0, 0);
    let design = d.join("assurance-case/solution-space/design.md");
    let text = std::fs::read_to_string(&design).unwrap();
    std::fs::write(
        &design,
        text.replace(
            "|---|---|---|\n\nKinds",
            "|---|---|---|\n| `docs/so/log.md` | frozen | x |\n\nKinds",
        ),
    )
    .unwrap();
    std::fs::create_dir_all(d.join("docs/so")).unwrap();
    std::fs::write(d.join("docs/so/log.md"), "a\n").unwrap();
    g(&["add", "-A"]);
    g(&["commit", "-q", "-m", "base"]);
    g(&["checkout", "-q", "-b", "pr"]);
    let (code, out, err) = acf(&["check", "--base", "base"], &d);
    assert_eq!(code, 0, "{out}{err}");
    std::fs::write(d.join("docs/so/log.md"), "a\nb\n").unwrap();
    let (code, out, _) = acf(&["check", "--base", "base"], &d);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("SR-65 docs/so/log.md:1  file changed in a frozen archive"),
        "{out}"
    );
}

#[test]
fn sr66_loai_va_so_tep() {
    // C-150: `generated` cần dấu sinh ra ở mọi tệp; loại lạ đỏ; `acf check` in số tệp theo loại.
    let d = tmp("s66");
    let g = |a: &[&str]| git_ok(&d, a);
    g(&["init", "-q", "-b", "base"]);
    assert_eq!(acf(&["init"], &d).0, 0);
    let design = d.join("assurance-case/solution-space/design.md");
    let text = std::fs::read_to_string(&design).unwrap();
    let with = |rows: &str| {
        std::fs::write(
            &design,
            text.replace(
                "|---|---|---|\n\nKinds",
                &format!("|---|---|---|\n{rows}\nKinds"),
            ),
        )
        .unwrap();
    };
    with("| `gen` | generated | x |\n");
    std::fs::create_dir_all(d.join("gen")).unwrap();
    std::fs::write(d.join("gen/a.rs"), "// @generated\n").unwrap();
    g(&["add", "-A"]);
    let (code, out, err) = acf(&["check"], &d);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains(
            "file kinds: append-only 0, frozen 0, generated 1, git-ignored 0, abandoned 0 files; in acf.toml: legacy-records 0, references 0 files\n"
        ),
        "{out}"
    );
    std::fs::write(d.join("gen/b.rs"), "fn b() {}\n").unwrap();
    with("| `gen` | generated | x |\n| `sach` | reference | x |\n");
    g(&["add", "-A"]);
    let (code, out, _) = acf(&["check"], &d);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("RED   SR-66 gen/b.rs:1"), "{out}");
    assert!(out.contains("unknown file kind `reference`"), "{out}");
}

#[test]
fn sr67_da_bo_de_xuat_xoa() {
    // C-150: thư mục đã bỏ không ai nhắc thì `acf check` đề xuất xoá (MARK), không chặn.
    let d = tmp("s67");
    let g = |a: &[&str]| git_ok(&d, a);
    g(&["init", "-q", "-b", "base"]);
    assert_eq!(acf(&["init"], &d).0, 0);
    let design = d.join("assurance-case/solution-space/design.md");
    let text = std::fs::read_to_string(&design).unwrap();
    std::fs::write(
        &design,
        text.replace(
            "|---|---|---|\n\nKinds",
            "|---|---|---|\n| `ban cu` | abandoned | x |\n\nKinds",
        ),
    )
    .unwrap();
    std::fs::create_dir_all(d.join("ban cu")).unwrap();
    std::fs::write(d.join("ban cu/x.md"), "x\n").unwrap();
    g(&["add", "-A"]);
    let (code, out, err) = acf(&["check"], &d);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("MARK  SR-67"), "{out}");
    assert!(out.contains("`ban cu` is abandoned: delete it"), "{out}");
    assert!(out.contains("git rm -r -- 'ban cu'"), "{out}");
    assert!(out.contains("abandoned 1 files"), "{out}");
}

#[test]
fn sr68_loai_o_acf_toml() {
    // C-150: hồ sơ cũ khai ở `acf.toml`; khai thêm loại ở bảng cho cùng thư mục thì đỏ.
    let d = tmp("s68");
    let g = |a: &[&str]| git_ok(&d, a);
    g(&["init", "-q", "-b", "base"]);
    assert_eq!(acf(&["init"], &d).0, 0);
    let toml = std::fs::read_to_string(d.join("acf.toml")).unwrap();
    std::fs::write(
        d.join("acf.toml"),
        format!("{toml}legacy_records = [\"ho-so-cu\"]\n"),
    )
    .unwrap();
    std::fs::create_dir_all(d.join("ho-so-cu")).unwrap();
    std::fs::write(d.join("ho-so-cu/a.md"), "x\n").unwrap();
    let design = d.join("assurance-case/solution-space/design.md");
    let text = std::fs::read_to_string(&design).unwrap();
    g(&["add", "-A"]);
    let (code, out, err) = acf(&["check"], &d);
    assert_eq!(code, 0, "{out}{err}");
    assert!(
        out.contains("; in acf.toml: legacy-records 1, references 0 files\n"),
        "{out}"
    );
    std::fs::write(
        &design,
        text.replace(
            "|---|---|---|\n\nKinds",
            "|---|---|---|\n| `ho-so-cu` | frozen | x |\n\nKinds",
        ),
    )
    .unwrap();
    let (code, out, _) = acf(&["check"], &d);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("RED   SR-68") && out.contains("which acf.toml makes kind `legacy-records`"),
        "{out}"
    );
}

/// SR-69: `acf guard approval <repo> <PR> [<head>]` gọi `gh api`; `gh` giả trên PATH
/// trả lỗi, nên lệnh báo lỗi của `gh` (mã 2). Sai số tham số thì in cách dùng.
#[cfg(unix)]
#[test]
fn sr69_guard_approval_goi_gh() {
    use std::os::unix::fs::PermissionsExt;
    let d = tmp("sr69");
    let bin = d.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let gh = bin.join("gh");
    std::fs::write(&gh, "#!/bin/sh\necho \"boom (HTTP 500)\" >&2\nexit 1\n").unwrap();
    std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_acf"))
            .args(args)
            .current_dir(&d)
            .env("PATH", &path)
            .output()
            .unwrap();
        (
            o.status.code().unwrap(),
            String::from_utf8_lossy(&o.stderr).to_string(),
        )
    };
    for args in [
        &["guard", "approval", "u/r", "5"][..],
        &["guard", "approval", "u/r", "5", "h"][..],
    ] {
        let (code, err) = run(args);
        assert_eq!(code, 2);
        assert!(
            err.starts_with("approval: gh api repos/u/r/pulls/5: boom (HTTP 500)"),
            "{err}"
        );
    }
    for args in [
        &["guard", "approval", "u/r"][..],
        &["guard", "approval", "u/r", "5", "h", "x"][..],
        &["guard", "approvals", "u/r", "5"][..],
        &["guard", "other", "u/r", "5"][..],
    ] {
        let (code, err) = run(args);
        assert_eq!(code, 2);
        assert!(err.starts_with("usage: acf"), "{args:?}: {err}");
    }
}

/// SR-70: `acf guard audit <repo> --since <YYYY-MM-DD>` gọi `gh api`; `gh` giả trên PATH
/// trả lỗi, nên lệnh báo lỗi (mã 2). Ngày sai báo trước khi gọi API; sai tham số in cách dùng.
#[cfg(unix)]
#[test]
fn sr70_guard_audit_goi_gh() {
    use std::os::unix::fs::PermissionsExt;
    let d = tmp("sr70");
    let bin = d.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let gh = bin.join("gh");
    std::fs::write(&gh, "#!/bin/sh\necho \"boom (HTTP 500)\" >&2\nexit 1\n").unwrap();
    std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_acf"))
            .args(args)
            .current_dir(&d)
            .env("PATH", &path)
            .output()
            .unwrap();
        (
            o.status.code().unwrap(),
            String::from_utf8_lossy(&o.stderr).to_string(),
        )
    };
    let (code, err) = run(&["guard", "audit", "u/r", "--since", "2026-12-15"]);
    assert_eq!(code, 2);
    assert!(
        err.starts_with("audit: gh api repos/u/r: boom (HTTP 500)"),
        "{err}"
    );
    let (code, err) = run(&["guard", "audit", "u/r", "--since", "15/12/2026"]);
    assert_eq!(code, 2);
    assert!(
        err.starts_with("audit: --since 15/12/2026: must be a date"),
        "{err}"
    );
    for args in [
        &["guard", "audit", "u/r", "--from", "2026-12-15"][..],
        &["guard", "audit", "u/r", "--since"][..],
        &["guard", "audits", "u/r", "--since", "2026-12-15"][..],
        &["guard", "audit", "u/r", "--since", "2026-12-15", "x"][..],
    ] {
        let (code, err) = run(args);
        assert_eq!(code, 2);
        assert!(err.starts_with("usage: acf"), "{args:?}: {err}");
    }
}

/// SR-70: lệnh chạy tới cuối với `gh` giả trả lời theo đường dẫn: không có gì thì mã 0;
/// một commit đẩy thẳng đổi `acf.toml` thì mã 1.
#[cfg(unix)]
#[test]
fn sr70_guard_audit_ma_thoat() {
    use std::os::unix::fs::PermissionsExt;
    let push = r#"{"activity_type":"push","timestamp":"2026-12-15T03:00:00Z","before":"a1","after":"a2","actor":{"login":"bot"}}"#;
    let created = r#"{"activity_type":"branch_creation","timestamp":"2026-12-01T00:00:00Z","before":"0","after":"a0","actor":{"login":"o"}}"#;
    // `gh --paginate --slurp` trả mảng các trang; trang không phải mảng là lỗi (mã 2).
    for (name, activity, code) in [
        ("sr70a", format!("[[{created}]]"), 0),
        ("sr70b", format!("[[{push},{created}]]"), 1),
        ("sr70c", format!("[{created}]"), 2),
    ] {
        let d = tmp(name);
        let bin = d.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let gh = bin.join("gh");
        // Đường dẫn là tham số cuối; `--paginate --slurp` trả mảng các trang.
        let script = format!(
            r#"#!/bin/sh
for p; do :; done
case "$p" in
  repos/u/r) echo '{{"default_branch":"main"}}' ;;
  repos/u/r/contents/acf.toml*) echo '{{"encoding":"base64","content":""}}' ;;
  repos/u/r/actions/*) echo '{{"workflow_runs":[]}}' ;;
  repos/u/r/pulls*) echo '[]' ;;
  repos/u/r/activity*) echo '{activity}' ;;
  repos/u/r/compare/a1...a2*) echo '{{"total_commits":1,"commits":[{{"sha":"c2"}}]}}' ;;
  repos/u/r/commits/c2*) echo '{{"files":[{{"filename":"acf.toml"}}]}}' ;;
  *) echo "unknown $p (HTTP 404)" >&2; exit 1 ;;
esac
"#
        );
        std::fs::write(&gh, script).unwrap();
        std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = format!(
            "{}:{}",
            bin.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let o = Command::new(env!("CARGO_BIN_EXE_acf"))
            .args(["guard", "audit", "u/r", "--since", "2026-12-15"])
            .current_dir(&d)
            .env("PATH", &path)
            .output()
            .unwrap();
        let out = String::from_utf8_lossy(&o.stdout).to_string();
        let err = String::from_utf8_lossy(&o.stderr).to_string();
        assert_eq!(o.status.code(), Some(code), "{out}{err}");
        if code == 2 {
            assert!(err.contains("a page is not a list"), "{err}");
            continue;
        }
        assert!(
            out.starts_with(if code == 0 {
                "audit: green"
            } else {
                "commit c2:"
            }),
            "{out}"
        );
    }
}
