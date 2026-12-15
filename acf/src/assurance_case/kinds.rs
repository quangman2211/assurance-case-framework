//! SR-66: bảng loại tệp của Design (C-150) chỉ nhận các loại máy kiểm được điều kiện, và kiểm
//! điều kiện của hai loại không cần so với nhánh gốc: `generated` (mọi tệp có dấu sinh ra ở
//! đầu) và `git-ignored` (git bỏ qua, không theo dõi tệp nào). `acf check` in số tệp theo loại.

use crate::assurance_case::legacy::{git, is_kinds_table, kind_paths, names_z, norm, under};
use crate::assurance_case::proof1::{Dossier, Finding, Level};
use std::path::{Path, PathBuf};

/// Các loại bảng loại tệp nhận; loại khác thì đỏ, vì khai một loại máy không kiểm thì không
/// gì giữ nó (C-150).
pub const KINDS: &[&str] = &["append-only", "frozen", "generated", "git-ignored"];

/// Số ký tự đầu tệp tìm dấu sinh ra.
const HEAD: usize = 400;

/// Đầu tệp có dấu sinh ra: `@generated` hay "do not edit" (không phân biệt hoa thường).
pub fn has_mark(text: &str) -> bool {
    let head = text.chars().take(HEAD).collect::<String>().to_lowercase();
    head.contains("do not edit") || head.contains("@generated")
}

/// Một dòng bảng loại tệp.
struct Row {
    file: PathBuf,
    line: usize,
    path: String,
    kind: String,
}

fn rows(d: &Dossier) -> Vec<Row> {
    d.tables
        .iter()
        .filter(|t| is_kinds_table(t))
        .flat_map(|t| {
            t.rows.iter().map(|r| Row {
                file: t.file.clone(),
                line: r.line,
                path: norm(t.cell(r, "Path").trim_matches('`')),
                kind: t.cell(r, "Kind").trim_matches('`').to_string(),
            })
        })
        .filter(|r| !r.path.is_empty())
        .collect()
}

fn red(file: PathBuf, line: usize, msg: String, fix: &str) -> Finding {
    Finding {
        sr: "SR-66",
        file,
        line,
        level: Level::Red,
        msg,
        fix: Some(fix.into()),
    }
}

/// Dòng `nguồn:dòng:mẫu<tab>đường dẫn` của `git check-ignore -v`: luật bỏ qua đến từ một tệp
/// `.gitignore` của repo và không phải mẫu phủ định. `.git/info/exclude` và tệp bỏ qua chung
/// (`core.excludesFile`) là của từng máy, nên không tính: máy xanh thì CI cũng xanh.
fn by_gitignore(line: &str) -> bool {
    let Some((src, rest)) = line.split_once(':') else {
        return false;
    };
    let pat = rest
        .split_once(':')
        .map_or("", |(_, p)| p)
        .split('\t')
        .next()
        .unwrap_or("");
    (src == ".gitignore" || src.ends_with("/.gitignore"))
        && !src.starts_with(".git/")
        && !src.starts_with('/')
        && !pat.starts_with('!')
}

/// Đường dẫn `p` bị một tệp `.gitignore` bỏ qua (xét luật, không xét tệp đã theo dõi).
fn ignored(root: &Path, p: &str) -> bool {
    [p.to_string(), format!("{p}/")].iter().any(|q| {
        git(root)
            .args(["check-ignore", "-v", "--no-index", "--", q])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .is_some_and(|o| by_gitignore(&String::from_utf8_lossy(&o.stdout)))
    })
}

/// SR-66 trên hồ sơ `d` và các tệp git theo dõi `tracked` (đường dẫn, chữ nếu đọc được).
pub fn sr66(root: &Path, d: &Dossier, tracked: &[(String, Option<String>)]) -> Vec<Finding> {
    let mut out = Vec::new();
    for r in rows(d) {
        let mine: Vec<&(String, Option<String>)> = tracked
            .iter()
            .filter(|(f, _)| under(f, std::slice::from_ref(&r.path)))
            .collect();
        match r.kind.as_str() {
            "generated" => {
                if mine.is_empty() {
                    out.push(red(
                        r.file,
                        r.line,
                        format!("generated path `{}` has no file in git", r.path),
                        "write the exact path of a folder of generated files, or delete the row",
                    ));
                    continue;
                }
                out.extend(
                    mine.iter()
                        .filter(|(_, t)| !t.as_deref().is_some_and(has_mark))
                        .map(|(f, _)| {
                            red(
                                PathBuf::from(f),
                                1,
                                format!("`{f}` is in a generated folder but has no `@generated` or `do not edit` mark at its start"),
                                "a generated file says so at its start; a file written by hand is not generated: move it, or give the folder another kind",
                            )
                        }),
                );
            }
            "git-ignored" => {
                if !ignored(root, &r.path) {
                    out.push(red(
                        r.file.clone(),
                        r.line,
                        format!("`{}` is declared git-ignored but .gitignore does not ignore it", r.path),
                        "add the path to .gitignore, or give it another kind",
                    ));
                }
                out.extend(mine.iter().map(|(f, _)| {
                    red(
                        PathBuf::from(f),
                        1,
                        format!("`{f}` is tracked by git in a folder declared git-ignored"),
                        "remove it from git with `git rm --cached`, or give the folder another kind",
                    )
                }));
            }
            k if KINDS.contains(&k) => {}
            "abandoned" => out.push(red(
                r.file,
                r.line,
                "file kind `abandoned` is not checked yet".into(),
                "delete an abandoned folder, or leave it without a kind for now",
            )),
            k => out.push(red(
                r.file,
                r.line,
                format!("unknown file kind `{k}` (known: {})", KINDS.join(", ")),
                "use a kind the machine checks; old records, references and the owner's private files go in acf.toml",
            )),
        }
    }
    out
}

/// SR-66 với `--base`: tệp dưới đường dẫn `generated` mà đã có ở điểm rẽ khỏi `base` và khi
/// ấy chưa có dấu sinh ra thì đỏ. Một tệp viết tay không thành tệp sinh ra bằng cách thêm dấu
/// (và khai thư mục code đã có là `generated` không né được SR-7, SR-59).
pub fn sr66_base(root: &Path, dossier: &str, base: &str) -> Result<Vec<Finding>, String> {
    let out = |args: &[&str]| git(root).args(args).output().map_err(|e| e.to_string());
    let mb = out(&["merge-base", base, "HEAD"])?;
    if !mb.status.success() {
        return Err(String::from_utf8_lossy(&mb.stderr).trim().to_string());
    }
    let mb = String::from_utf8_lossy(&mb.stdout).trim().to_string();
    let gen = Dossier::load(&root.join(dossier))
        .map(|d| kind_paths(&d, "generated"))
        .unwrap_or_default();
    if gen.is_empty() {
        return Ok(Vec::new());
    }
    let mut args = vec!["ls-tree", "-r", "-z", "--name-only", mb.as_str(), "--"];
    args.extend(gen.iter().map(String::as_str));
    let o = out(&args)?;
    if !o.status.success() {
        return Err(String::from_utf8_lossy(&o.stderr).trim().to_string());
    }
    let marked_then = |f: &str| {
        out(&["show", &format!("{mb}:{f}")])
            .ok()
            .filter(|o| o.status.success())
            .is_some_and(|o| has_mark(&String::from_utf8_lossy(&o.stdout)))
    };
    Ok(names_z(&o.stdout)
        .into_iter()
        .filter(|f| under(f, &gen) && root.join(f).is_file() && !marked_then(f))
        .map(|f| {
            red(
                PathBuf::from(&f),
                1,
                format!("`{f}` had no generated mark at the branch point; a file written by hand does not become generated"),
                "take the folder out of the generated kind, and trace the file to an R",
            )
        })
        .collect())
}

/// Dòng `file kinds: …` của `acf check`: số tệp dưới mỗi loại (tệp git theo dõi; với
/// `git-ignored`, tệp git bỏ qua). Hồ sơ chưa có dòng loại nào thì không in.
pub fn counts(root: &Path, d: &Dossier, tracked: &[String]) -> String {
    let rows = rows(d);
    if rows.is_empty() {
        return String::new();
    }
    let paths = |k: &str| -> Vec<String> {
        rows.iter()
            .filter(|r| r.kind == k)
            .map(|r| r.path.clone())
            .collect()
    };
    let parts: Vec<String> = KINDS
        .iter()
        .map(|k| {
            let ps = paths(k);
            let n = if *k == "git-ignored" {
                ignored_files(root, &ps)
            } else {
                tracked.iter().filter(|f| under(f, &ps)).count()
            };
            format!("{k} {n}")
        })
        .collect();
    format!("file kinds: {} files\n", parts.join(", "))
}

/// Số tệp git bỏ qua dưới `paths`.
fn ignored_files(root: &Path, paths: &[String]) -> usize {
    if paths.is_empty() {
        return 0;
    }
    // Chỉ các tệp `.gitignore` (không `--exclude-standard`), như `ignored`.
    let mut args = vec![
        "ls-files",
        "-z",
        "-o",
        "-i",
        "--exclude-per-directory=.gitignore",
        "--",
    ];
    args.extend(paths.iter().map(String::as_str));
    git(root)
        .args(&args)
        .output()
        .map(|o| names_z(&o.stdout).len())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{git as g, repo, write};

    const KINDS_HEAD: &str = "| Path | Kind | Evidence |\n|---|---|---|\n";

    fn load(d: &Path) -> (Dossier, Vec<(String, Option<String>)>) {
        (
            Dossier::load(d).unwrap(),
            crate::trace::load_files(d).unwrap(),
        )
    }

    fn msgs(f: &[Finding]) -> Vec<String> {
        f.iter().map(|x| x.msg.clone()).collect()
    }

    #[test]
    fn sr66_dau_sinh_ra() {
        assert!(has_mark("// @generated by protoc\nx"));
        assert!(has_mark("# DO NOT EDIT\n"));
        assert!(!has_mark("viết tay\n"));
        let far = format!("{}@generated", "x".repeat(HEAD - 9));
        assert!(!has_mark(&far), "dấu phải nằm ở đầu tệp");
        let near = format!("{}@generated", "x".repeat(HEAD - 10));
        assert!(has_mark(&near));
    }

    #[test]
    fn sr66_sinh_ra() {
        let d = repo(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            (
                "solution-space.md",
                &format!("{KINDS_HEAD}| `gen` | generated | x |\n| `nope` | generated | x |\n"),
            ),
            ("gen/a.rs", "// @generated\nfn a() {}\n"),
            ("gen/b.rs", "fn b() {}\n"),
            ("gen/c.png", "\u{0}\u{1}"),
        ]);
        std::fs::write(d.join("gen/c.png"), [0xffu8, 0xfe, 0]).unwrap();
        g(&d, &["add", "-A"]);
        g(&d, &["commit", "-qm", "png"]);
        let (dos, tr) = load(&d);
        let f = sr66(&d, &dos, &tr);
        let mut files: Vec<String> = f
            .iter()
            .map(|x| x.file.display().to_string())
            .filter(|x| x.starts_with("gen/"))
            .collect();
        files.sort();
        assert_eq!(files, ["gen/b.rs", "gen/c.png"], "{f:?}");
        assert!(
            msgs(&f).contains(&"generated path `nope` has no file in git".to_string()),
            "{f:?}"
        );
        assert_eq!(f.len(), 3, "{f:?}");
        let row = f.iter().find(|x| x.msg.contains("`nope`")).unwrap();
        assert!(row.file.ends_with("solution-space.md"));
        assert_eq!(row.line, 4);
        assert!(f.iter().all(|x| x.sr == "SR-66" && x.level == Level::Red));
        // Tệp dưới `generated` không bị SR-7 bắt truy về R, kể cả tệp code.
        let k = crate::assurance_case::legacy::kinded(Some(&dos), &[]);
        assert!(k.covers("gen/a.rs"));
        assert!(!k.covers("src/a.rs"));
    }

    #[test]
    fn sr66_git_bo_qua() {
        let d = repo(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            (
                "solution-space.md",
                &format!(
                    "{KINDS_HEAD}| `target` | git-ignored | x |\n| `build` | git-ignored | x |\n| `out` | git-ignored | x |\n"
                ),
            ),
            (".gitignore", "/target\nout/\n"),
            ("out/kept.txt", "x\n"),
        ]);
        // `git add -A` của `repo` bỏ qua `out/kept.txt`; thêm ép để có tệp theo dõi.
        g(&d, &["add", "-f", "out/kept.txt"]);
        g(&d, &["commit", "-qm", "kept"]);
        write(
            &d,
            &[("target/a.o", "x"), ("out/b.o", "x"), ("out/c.o", "x")],
        );
        // `build` chỉ bị bỏ qua ở máy này (`.git/info/exclude`, `core.excludesFile`): vẫn đỏ, và
        // tệp dưới đó không đếm, để máy và CI cho cùng kết quả.
        write(
            &d,
            &[
                (".git/info/exclude", "build\n"),
                ("excl", "build/\n"),
                ("build/x.o", "x"),
            ],
        );
        g(&d, &["config", "core.excludesFile", "excl"]);
        let (dos, tr) = load(&d);
        let f = sr66(&d, &dos, &tr);
        assert_eq!(
            msgs(&f),
            [
                "`build` is declared git-ignored but .gitignore does not ignore it",
                "`out/kept.txt` is tracked by git in a folder declared git-ignored",
            ],
            "{f:?}"
        );
        assert_eq!(f[0].line, 4);
        assert_eq!(f[1].file, PathBuf::from("out/kept.txt"));
        let names: Vec<String> = tr.iter().map(|(p, _)| p.clone()).collect();
        assert_eq!(
            counts(&d, &dos, &names),
            "file kinds: append-only 0, frozen 0, generated 0, git-ignored 3 files\n"
        );
    }

    #[test]
    fn sr66_chi_tinh_gitignore() {
        assert!(by_gitignore(".gitignore:1:out/\tout\n"));
        assert!(by_gitignore("sub/.gitignore:2:*.o\tsub/a.o\n"));
        assert!(!by_gitignore(".gitignore:3:!keep.o\tkeep.o\n"));
        assert!(!by_gitignore(".git/info/exclude:1:build\tbuild\n"));
        assert!(!by_gitignore("/home/u/.gitignore:1:build\tbuild\n"));
        assert!(!by_gitignore("/home/u/.config/git/ignore:1:build\tbuild\n"));
        assert!(!by_gitignore(""));
    }

    #[test]
    fn sr66_sinh_ra_so_voi_nhanh_goc() {
        // Ở điểm rẽ `src/a.rs` viết tay, `gen/old.rs` đã có dấu.
        let d = repo(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            (
                "solution-space.md",
                &format!("{KINDS_HEAD}| `gen` | generated | x |\n"),
            ),
            ("src/a.rs", "fn a() {}\n"),
            ("gen/old.rs", "// @generated\nfn o() {}\n"),
        ]);
        g(&d, &["checkout", "-q", "-b", "pr"]);
        assert!(sr66_base(&d, ".", "base").unwrap().is_empty());
        // Khai `src` là `generated` và thêm dấu: đỏ ở tệp đã có mà khi ấy chưa có dấu.
        write(
            &d,
            &[
                (
                    "solution-space.md",
                    &format!("{KINDS_HEAD}| `gen` | generated | x |\n| `src` | generated | x |\n"),
                ),
                ("src/a.rs", "// @generated\nfn a() { 1; }\n"),
                ("src/new.rs", "// @generated\n"),
                ("gen/old.rs", "// @generated\nfn o() { 2; }\n"),
            ],
        );
        let f = sr66_base(&d, ".", "base").unwrap();
        assert_eq!(
            msgs(&f),
            ["`src/a.rs` had no generated mark at the branch point; a file written by hand does not become generated"],
            "{f:?}"
        );
        assert_eq!((f[0].sr, f[0].line), ("SR-66", 1));
        // Tệp đã xoá thì không xét.
        std::fs::remove_file(d.join("src/a.rs")).unwrap();
        assert!(sr66_base(&d, ".", "base").unwrap().is_empty());
        assert!(sr66_base(&d, ".", "no-such-branch").is_err());
    }

    #[test]
    fn sr66_chi_bang_o_design() {
        // Bảng có cột `Path`, `Kind` ở tầng khác Design không phải bảng loại tệp.
        let d = repo(&[
            ("choices.md", "x\n"),
            (
                "problem-space.md",
                &format!("{KINDS_HEAD}| `svc` | service | x |\n"),
            ),
            (
                "solution-space/design.md",
                &format!("{KINDS_HEAD}| `old` | abandoned | x |\n"),
            ),
            ("solution-space/specification.md", "x\n"),
        ]);
        let (dos, tr) = load(&d);
        let f = sr66(&d, &dos, &tr);
        assert_eq!(
            msgs(&f),
            ["file kind `abandoned` is not checked yet"],
            "{f:?}"
        );
        assert!(f[0].file.ends_with("solution-space/design.md"));
    }

    #[test]
    fn sr66_loai_la_va_dem() {
        let d = repo(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            (
                "solution-space.md",
                &format!(
                    "{KINDS_HEAD}| `log` | append-only | x |\n| `old` | frozen | x |\n| `sach` | reference | x |\n| `gen` | `generated` | x |\n|  | generated | x |\n"
                ),
            ),
            ("log/a.md", "x\n"),
            ("log/b.md", "x\n"),
            ("old/c.md", "x\n"),
            ("gen/d.rs", "// @generated\n"),
            ("sach/e.md", "x\n"),
            (".gitignore", "tmp/\n"),
        ]);
        // Tệp git bỏ qua ngoài mọi đường dẫn `git-ignored` thì không đếm.
        write(&d, &[("tmp/x", "x")]);
        let (dos, tr) = load(&d);
        let f = sr66(&d, &dos, &tr);
        assert_eq!(
            msgs(&f),
            ["unknown file kind `reference` (known: append-only, frozen, generated, git-ignored)"],
            "{f:?}"
        );
        assert_eq!(f[0].line, 5);
        let names: Vec<String> = tr.iter().map(|(p, _)| p.clone()).collect();
        assert_eq!(
            counts(&d, &dos, &names),
            "file kinds: append-only 2, frozen 1, generated 1, git-ignored 0 files\n"
        );
        // Chưa có dòng loại nào thì không in.
        let e = repo(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            ("solution-space.md", KINDS_HEAD),
        ]);
        let (dos, _) = load(&e);
        assert_eq!(counts(&e, &dos, &names), "");
    }
}
