//! SR-66: bảng loại tệp của Design (C-150) chỉ nhận các loại máy kiểm được điều kiện, và kiểm
//! điều kiện của hai loại không cần so với nhánh gốc: `generated` (mọi tệp có dấu sinh ra ở
//! đầu) và `git-ignored` (git bỏ qua, không theo dõi tệp nào). `acf check` in số tệp theo loại.

use crate::assurance_case::legacy::{git, is_kinds_table, kind_paths, names_z, norm, under};
use crate::assurance_case::proof1::{Dossier, Finding, Level};
use crate::assurance_case::survey::percent_decode;
use std::path::{Path, PathBuf};

/// Các loại bảng loại tệp nhận; loại khác thì đỏ, vì khai một loại máy không kiểm thì không
/// gì giữ nó (C-150).
pub const KINDS: &[&str] = &[
    "append-only",
    "frozen",
    "generated",
    "git-ignored",
    "abandoned",
];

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

/// SR-66, SR-67 trên hồ sơ `d` ở thư mục `dossier` và các tệp git theo dõi `tracked` (đường dẫn,
/// chữ nếu đọc được).
pub fn sr66(
    root: &Path,
    dossier: &str,
    d: &Dossier,
    tracked: &[(String, Option<String>)],
) -> Vec<Finding> {
    let mut out = Vec::new();
    let gone = kind_paths(d, "abandoned");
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
            "abandoned" => out.extend(abandoned(root, dossier, &r, &gone, &mine, tracked)),
            k if KINDS.contains(&k) => {}
            k => out.push(red(
                r.file,
                r.line,
                format!("unknown file kind `{k}` (known: {})", KINDS.join(", ")),
                match owner_key(k) {
                    Some(key) => format!("`{k}` is confirmed by the owner, not declared here: put the folder in the `{key}` key of acf.toml"),
                    None => "use a kind the machine checks; old records, references and the owner's private files go in acf.toml".into(),
                }
                .as_str(),
            )),
        }
    }
    out
}

/// Chữ của tệp `f` để tìm lời nhắc tên. Symlink: đường dẫn đích ghi trong link (đã tính về gốc
/// repo) cộng chữ đích nguyên văn, vì xoá đích thì link gãy. Tệp không phải UTF-8 vẫn đọc: UTF-16
/// có BOM thì giải mã, còn lại thay byte lạ (tên thư mục hay ở phần ASCII như `include old/x`).
fn text_of(root: &Path, f: &str, t: Option<&str>) -> Option<String> {
    let full = root.join(f);
    if let Ok(target) = std::fs::read_link(&full) {
        let raw = target.to_string_lossy().replace('\\', "/");
        let mut parts: Vec<&str> = f.split('/').collect();
        parts.pop();
        for c in raw.split('/') {
            match c {
                "" | "." => {}
                ".." => {
                    parts.pop();
                }
                c => parts.push(c),
            }
        }
        return Some(format!("{}\n{raw}", parts.join("/")));
    }
    if let Some(t) = t {
        return Some(t.to_string());
    }
    let bytes = std::fs::read(&full).ok()?;
    let utf16 = |le: bool| {
        let units: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&c| {
                if le {
                    u16::from_le_bytes(c)
                } else {
                    u16::from_be_bytes(c)
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    };
    Some(match bytes.get(..2) {
        Some([0xff, 0xfe]) => utf16(true),
        Some([0xfe, 0xff]) => utf16(false),
        _ => String::from_utf8_lossy(&bytes).into_owned(),
    })
}

/// Đường dẫn trong lệnh shell: bọc `'…'` (dấu `'` bên trong thành `'\''`).
fn quoted(p: &str) -> String {
    format!("'{}'", p.replace('\'', "'\\''"))
}

/// Tệp hồ sơ, tính từ gốc repo: đúng tập `Dossier::load` đọc; hồ sơ không ở gốc thì mọi tệp dưới
/// thư mục hồ sơ (cả bằng chứng).
fn in_dossier(dossier: &str, f: &str) -> bool {
    let dir = norm(dossier);
    let dir = if dir == "." { String::new() } else { dir };
    if !dir.is_empty() {
        return under(f, std::slice::from_ref(&dir));
    }
    [
        "choices.md",
        "architecture-characteristics.md",
        "problem-space.md",
        "solution-space.md",
    ]
    .contains(&f)
        || ["problem-space/", "solution-space/"].iter().any(|d| {
            f.strip_prefix(d)
                .is_some_and(|n| !n.contains('/') && n.ends_with(".md"))
        })
}

/// SR-67: đường dẫn khai `abandoned` (đã bỏ, C-150 lát L5). Không tệp nào ngoài nó, ngoài hồ sơ
/// và ngoài các đường dẫn `abandoned` khác (xoá cùng nhau) nhắc tên nó (cùng luật với `acf
/// survey`), không thì đỏ ở dòng khai; đủ điều kiện thì ra một MARK đề xuất xoá. Tệp dưới đó
/// không được miễn SR-7, SR-59: khai đã bỏ không làm bớt lỗi, xoá mới làm bớt.
fn abandoned(
    root: &Path,
    dossier: &str,
    r: &Row,
    gone: &[String],
    mine: &[&(String, Option<String>)],
    tracked: &[(String, Option<String>)],
) -> Vec<Finding> {
    let at = |level, msg: String, fix: String| Finding {
        sr: "SR-67",
        file: r.file.clone(),
        line: r.line,
        level,
        msg,
        fix: Some(fix),
    };
    if mine.is_empty() {
        return vec![at(
            Level::Red,
            format!("abandoned path `{}` has no file in git", r.path),
            "write the exact path of the folder, or delete the row".into(),
        )];
    }
    let files: Vec<&str> = mine.iter().map(|(f, _)| f.as_str()).collect();
    let by = tracked.iter().find(|(f, t)| {
        !under(f, gone)
            && f != crate::assurance_case::debt::FILE
            && !in_dossier(dossier, f)
            && text_of(root, f, t.as_deref()).is_some_and(|t| {
                crate::assurance_case::survey::mention(&r.path, &files, &percent_decode(&t)).1
            })
    });
    match by {
        Some((f, _)) => vec![at(
            Level::Red,
            format!("`{}` is declared abandoned but `{f}` names it", r.path),
            "a folder another file still names is not abandoned: give it another kind, or remove the mention".into(),
        )],
        None => vec![at(
            Level::Mark,
            format!("`{}` is abandoned: delete it", r.path),
            format!(
                "`git rm -r -- {}`; until then its files still count as not adopted (SR-7, SR-59)",
                quoted(&r.path)
            ),
        )],
    }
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

/// Khoá `acf.toml` của một loại do chủ dự án xác nhận (C-150), theo tên loại người ta hay viết
/// vào bảng loại tệp.
fn owner_key(kind: &str) -> Option<&'static str> {
    match kind {
        "legacy-records" | "legacy_records" | "old-records" => Some("legacy_records"),
        "references" | "reference" => Some("references"),
        _ => None,
    }
}

/// Loại do chủ dự án xác nhận qua `acf.toml` khoá (C-150, lát L4): hồ sơ cũ (`legacy_records`,
/// SR-62) và kho tham chiếu (`references`, SR-39). (tên loại, đường dẫn).
pub fn owner_kinds(legacy: &[String], refdir: &str) -> Vec<(&'static str, Vec<String>)> {
    let paths = |ps: &[String]| -> Vec<String> {
        ps.iter()
            .map(|p| norm(p))
            .filter(|p| !p.is_empty() && p != ".")
            .collect()
    };
    vec![
        ("legacy-records", paths(legacy)),
        ("references", paths(&[refdir.to_string()])),
    ]
}

/// Dòng bảng loại `kind` ở `path` được nằm trong đường dẫn `p` của loại `owner` ở `acf.toml`:
/// sổ (`append-only`, `frozen`) trong thư mục hồ sơ cũ, vì SR-63, SR-65 xét sổ ấy thay SR-62.
fn nested_ok(owner: &str, p: &str, kind: &str, path: &str) -> bool {
    owner == "legacy-records"
        && (kind == "append-only" || kind == "frozen")
        && path != p
        && under(path, &[p.to_string()])
}

/// SR-68: một thư mục một loại. Dòng của bảng loại tệp mà đường dẫn trùng, nằm trong, hay chứa
/// một đường dẫn của loại khai ở `acf.toml` (`owner`) thì đỏ ở dòng khai, trừ sổ nằm trong thư
/// mục hồ sơ cũ (`nested_ok`). Hai loại của `acf.toml` lồng nhau thì đỏ ở `acf.toml`.
pub fn sr68(d: &Dossier, owner: &[(&str, Vec<String>)]) -> Vec<Finding> {
    let mut out = Vec::new();
    let overlap = |a: &str, b: &str| under(a, &[b.to_string()]) || under(b, &[a.to_string()]);
    for r in rows(d) {
        for (k, ps) in owner {
            if let Some(p) = ps
                .iter()
                .find(|p| overlap(&r.path, p) && !nested_ok(k, p, &r.kind, &r.path))
            {
                out.push(Finding {
                    sr: "SR-68",
                    file: r.file.clone(),
                    line: r.line,
                    level: Level::Red,
                    msg: format!("`{}` overlaps `{p}`, which acf.toml makes kind `{k}`; a folder has one kind", r.path),
                    fix: Some(format!("the owner confirms `{k}` in acf.toml: delete this row, or ask the owner to take `{p}` out of acf.toml (a log inside old records may stay `append-only` or `frozen`)")),
                });
            }
        }
    }
    for (i, (k1, ps1)) in owner.iter().enumerate() {
        for (k2, ps2) in &owner[i + 1..] {
            for p1 in ps1 {
                if let Some(p2) = ps2.iter().find(|p2| overlap(p1, p2)) {
                    out.push(Finding {
                        sr: "SR-68",
                        file: PathBuf::from("acf.toml"),
                        line: 1,
                        level: Level::Red,
                        msg: format!("`{p1}` (kind `{k1}`) overlaps `{p2}` (kind `{k2}`); a folder has one kind"),
                        fix: Some("ask the owner to keep each folder under one key of acf.toml".into()),
                    });
                }
            }
        }
    }
    out
}

/// Dòng `file kinds: …` của `acf check`: số tệp dưới mỗi loại của bảng (tệp git theo dõi; với
/// `git-ignored`, tệp mà các tệp `.gitignore` bỏ qua), rồi số tệp dưới mỗi loại khai ở `acf.toml`
/// (`owner`). Tệp dưới một đường dẫn của `acf.toml` chỉ tính cho loại ấy. Không loại nào có
/// đường dẫn thì không in.
pub fn counts(
    root: &Path,
    d: &Dossier,
    tracked: &[String],
    owner: &[(&str, Vec<String>)],
) -> String {
    let rows = rows(d);
    let mine: Vec<String> = rows.iter().map(|r| r.path.clone()).collect();
    // Tệp dưới một dòng của bảng (như sổ trong thư mục hồ sơ cũ) tính cho loại của bảng; còn lại
    // tính cho loại đầu tiên của `acf.toml` chứa nó, để không tệp nào bị đếm hai lần.
    let mut n_owned = vec![0usize; owner.len()];
    for f in tracked.iter().filter(|f| !under(f, &mine)) {
        if let Some(i) = owner.iter().position(|(_, ps)| under(f, ps)) {
            n_owned[i] += 1;
        }
    }
    if rows.is_empty() && n_owned.iter().all(|n| *n == 0) {
        return String::new();
    }
    let owned: Vec<String> = owner
        .iter()
        .zip(&n_owned)
        .map(|((k, _), n)| format!("{k} {n}"))
        .collect();
    let theirs: Vec<String> = owner.iter().flat_map(|(_, ps)| ps.clone()).collect();
    let tracked: Vec<String> = tracked
        .iter()
        .filter(|f| under(f, &mine) || !under(f, &theirs))
        .cloned()
        .collect();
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
    format!(
        "file kinds: {} files; in acf.toml: {} files\n",
        parts.join(", "),
        owned.join(", ")
    )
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
        let f = sr66(&d, ".", &dos, &tr);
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
        let f = sr66(&d, ".", &dos, &tr);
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
            counts(&d, &dos, &names, &owner_kinds(&[], "references")),
            "file kinds: append-only 0, frozen 0, generated 0, git-ignored 3, abandoned 0 files; in acf.toml: legacy-records 0, references 0 files\n"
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
                &format!("{KINDS_HEAD}| `old` | rubbish | x |\n"),
            ),
            ("solution-space/specification.md", "x\n"),
        ]);
        let (dos, tr) = load(&d);
        let f = sr66(&d, ".", &dos, &tr);
        assert_eq!(
            msgs(&f),
            ["unknown file kind `rubbish` (known: append-only, frozen, generated, git-ignored, abandoned)"],
            "{f:?}"
        );
        assert!(f[0].file.ends_with("solution-space/design.md"));
    }

    #[test]
    fn sr67_da_bo() {
        let d = repo(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            (
                "solution-space.md",
                &format!(
                    "{KINDS_HEAD}| `ban-cu` | abandoned | x |\n| `cu/ban` | abandoned | x |\n| `nope` | abandoned | x |\n"
                ),
            ),
            ("ban-cu/a.md", "x\n"),
            ("cu/ban/guide.md", "x\n"),
            // Hồ sơ và danh sách nợ nhắc đường dẫn thì không tính là còn dùng.
            ("acf-debt.txt", "SR-7\tban-cu/a.md\tu\n"),
            // Link mã hoá `%XX` vẫn là nhắc tên.
            ("README.md", "see [guide](cu%2Fban/guide.md)\n"),
        ]);
        let (dos, tr) = load(&d);
        let f = sr66(&d, ".", &dos, &tr);
        let got: Vec<(&str, Level, usize, String)> = f
            .iter()
            .map(|x| (x.sr, x.level, x.line, x.msg.clone()))
            .collect();
        assert_eq!(
            got,
            [
                (
                    "SR-67",
                    Level::Mark,
                    3,
                    "`ban-cu` is abandoned: delete it".to_string()
                ),
                (
                    "SR-67",
                    Level::Red,
                    4,
                    "`cu/ban` is declared abandoned but `README.md` names it".to_string()
                ),
                (
                    "SR-67",
                    Level::Red,
                    5,
                    "abandoned path `nope` has no file in git".to_string()
                ),
            ],
            "{f:?}"
        );
        assert!(f[0]
            .fix
            .as_deref()
            .unwrap()
            .contains("`git rm -r -- 'ban-cu'`"));
        // Khai đã bỏ không làm bớt lỗi: tệp vẫn phải truy về R cho tới khi xoá.
        let k = crate::assurance_case::legacy::kinded(Some(&dos), &[]);
        assert!(!k.covers("ban-cu/a.md"));
        let names: Vec<String> = tr.iter().map(|(p, _)| p.clone()).collect();
        assert_eq!(
            counts(&d, &dos, &names, &owner_kinds(&[], "references")),
            "file kinds: append-only 0, frozen 0, generated 0, git-ignored 0, abandoned 2 files; in acf.toml: legacy-records 0, references 0 files\n"
        );
        // Tên thư mục cuối nhắc nguyên văn ở tệp khác cũng chặn, như `acf survey`.
        write(&d, &[("notes.txt", "the ban-cu folder\n")]);
        g(&d, &["add", "-A"]);
        let (dos, tr) = load(&d);
        let f = sr66(&d, ".", &dos, &tr);
        assert_eq!(
            f[0].msg,
            "`ban-cu` is declared abandoned but `notes.txt` names it"
        );
    }

    #[test]
    fn sr67_tep_la_va_link() {
        let rows = "| `a-latin` | abandoned | x |\n| `b-utf16` | abandoned | x |\n| `b-be` | abandoned | x |\n| `c-link` | abandoned | x |\n| `ban cu` | abandoned | x |\n| `m-one` | abandoned | x |\n| `m-two` | abandoned | x |\n";
        let d = repo(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            ("solution-space.md", &format!("{KINDS_HEAD}{rows}")),
            // Hồ sơ ở gốc: tệp hồ sơ không có bảng cũng không tính.
            ("problem-space/notes.md", "a-latin b-utf16 c-link\n"),
            ("a-latin/latin-a.md", "x\n"),
            ("b-utf16/setup-b.md", "x\n"),
            ("b-be/reg-be.md", "x\n"),
            ("c-link/linked-c.md", "x\n"),
            ("ban cu/x.md", "x\n"),
            // Hai thư mục đã bỏ nhắc nhau: xoá cùng nhau, nên không tính.
            ("m-one/n.md", "see m-two\n"),
            ("m-two/n.md", "see m-one\n"),
        ]);
        // Tệp Latin-1 (không phải UTF-8) và tệp UTF-16 có BOM vẫn được đọc.
        let mut latin = b"include a-latin/latin-a.md \xa9\n".to_vec();
        latin.push(0xa9);
        std::fs::write(d.join("build.mk"), latin).unwrap();
        let mut utf16 = vec![0xffu8, 0xfe];
        for u in "ref b-utf16\r\n".encode_utf16() {
            utf16.extend(u.to_le_bytes());
        }
        std::fs::write(d.join("setup.ps1"), utf16).unwrap();
        let mut be = vec![0xfeu8, 0xff];
        for u in "key b-be\r\n".encode_utf16() {
            be.extend(u.to_be_bytes());
        }
        std::fs::write(d.join("tool.reg"), be).unwrap();
        // Symlink trỏ vào thư mục đã bỏ: xoá thì link gãy.
        std::fs::create_dir_all(d.join("docs")).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("../c-link/linked-c.md", d.join("docs/g.md")).unwrap();
        g(&d, &["add", "-A"]);
        let (dos, tr) = load(&d);
        let f = sr66(&d, ".", &dos, &tr);
        let mut want = vec![
            "`a-latin` is declared abandoned but `build.mk` names it".to_string(),
            "`b-utf16` is declared abandoned but `setup.ps1` names it".to_string(),
            "`b-be` is declared abandoned but `tool.reg` names it".to_string(),
        ];
        if cfg!(unix) {
            want.push("`c-link` is declared abandoned but `docs/g.md` names it".into());
        }
        want.extend([
            "`ban cu` is abandoned: delete it".to_string(),
            "`m-one` is abandoned: delete it".to_string(),
            "`m-two` is abandoned: delete it".to_string(),
        ]);
        let got: Vec<String> = msgs(&f)
            .into_iter()
            .filter(|m| cfg!(unix) || !m.contains("c-link"))
            .collect();
        assert_eq!(got, want, "{f:?}");
        let fix = |p: &str| {
            f.iter()
                .find(|x| x.msg.contains(p))
                .and_then(|x| x.fix.clone())
                .unwrap()
        };
        assert!(fix("`ban cu`").starts_with("`git rm -r -- 'ban cu'`"));
        assert_eq!(quoted("it's"), "'it'\\''s'");
        assert!(in_dossier("ac", "ac/evidence/x.md"));
        assert!(!in_dossier("ac", "choices.md"));
        assert!(in_dossier(".", "solution-space/design.md"));
        assert!(!in_dossier(".", "solution-space/x/y.md"));
        assert!(!in_dossier(".", "solution-space/notes.txt"));
        assert!(!in_dossier("./", "README.md"));
    }

    #[test]
    fn sr67_ho_so_trong_thu_muc() {
        // Hồ sơ ở `ac/`: mọi tệp dưới đó (cả bằng chứng) nhắc đường dẫn thì không tính; tệp ngoài
        // hồ sơ trùng tên tệp hồ sơ thì vẫn tính.
        let d = repo(&[
            ("ac/choices.md", "x\n"),
            ("ac/problem-space.md", "x\n"),
            (
                "ac/solution-space.md",
                &format!("{KINDS_HEAD}| `ban-cu` | abandoned | x |\n"),
            ),
            ("ac/evidence/survey.md", "ban-cu: abandoned\n"),
            ("ban-cu/a.md", "x\n"),
        ]);
        let tr = crate::trace::load_files(&d).unwrap();
        let dos = Dossier::load(&d.join("ac")).unwrap();
        let f = sr66(&d, "ac", &dos, &tr);
        assert_eq!(msgs(&f), ["`ban-cu` is abandoned: delete it"], "{f:?}");
        write(&d, &[("solution-space.md", "ban-cu\n")]);
        g(&d, &["add", "-A"]);
        let tr = crate::trace::load_files(&d).unwrap();
        let f = sr66(&d, "ac", &dos, &tr);
        assert_eq!(
            msgs(&f),
            ["`ban-cu` is declared abandoned but `solution-space.md` names it"],
            "{f:?}"
        );
    }

    #[test]
    fn sr68_mot_thu_muc_mot_loai() {
        assert_eq!(
            owner_kinds(&[".".into(), "a/".into(), String::new()], "./refs/"),
            vec![
                ("legacy-records", vec!["a".to_string()]),
                ("references", vec!["refs".to_string()]),
            ]
        );
        let d = repo(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            (
                "solution-space.md",
                &format!(
                    "{KINDS_HEAD}| `ho-so-cu/a` | frozen | x |\n| `refs` | generated | x |\n| `docs` | append-only | x |\n| `nhat-ky` | append-only | x |\n| `x` | legacy-records | x |\n| `ho-so-cu/so.md` | append-only | x |\n| `ho-so-cu/g` | generated | x |\n| `ho-so-cu` | frozen | x |\n"
                ),
            ),
            ("ho-so-cu/a/b.md", "x\n"),
            ("ho-so-cu/so.md", "x\n"),
            ("ho-so-cu/g/h.rs", "// @generated\n"),
            ("refs/sach.md", "x\n"),
            ("docs/cu/d.md", "x\n"),
            ("nhat-ky/e.md", "x\n"),
        ]);
        let owner = owner_kinds(&["ho-so-cu".into(), "docs/cu".into()], "refs");
        let (dos, tr) = load(&d);
        let f = sr68(&dos, &owner);
        let got: Vec<(usize, String)> = f.iter().map(|x| (x.line, x.msg.clone())).collect();
        // Sổ (`append-only`, `frozen`) nằm trong thư mục hồ sơ cũ thì được (SR-63, SR-65 xét
        // nó thay SR-62); loại khác nằm trong, dòng trùng hay chứa thì đỏ.
        assert_eq!(
            got,
            [
                (4, "`refs` overlaps `refs`, which acf.toml makes kind `references`; a folder has one kind".to_string()),
                (5, "`docs` overlaps `docs/cu`, which acf.toml makes kind `legacy-records`; a folder has one kind".to_string()),
                (9, "`ho-so-cu/g` overlaps `ho-so-cu`, which acf.toml makes kind `legacy-records`; a folder has one kind".to_string()),
                (10, "`ho-so-cu` overlaps `ho-so-cu`, which acf.toml makes kind `legacy-records`; a folder has one kind".to_string()),
            ],
            "{f:?}"
        );
        assert!(f.iter().all(|x| x.sr == "SR-68" && x.level == Level::Red));
        assert!(nested_ok("legacy-records", "a", "frozen", "a/b"));
        assert!(!nested_ok("references", "a", "frozen", "a/b"));
        assert!(!nested_ok("legacy-records", "a", "frozen", "a"));
        assert!(!nested_ok("legacy-records", "a/b", "append-only", "a"));
        // Loại do chủ dự án xác nhận mà khai ở bảng: lời sửa chỉ khoá `acf.toml`.
        let f = sr66(&d, ".", &dos, &tr);
        let x = f
            .iter()
            .find(|x| x.msg.contains("`legacy-records`"))
            .unwrap();
        assert!(
            x.fix
                .as_deref()
                .unwrap()
                .contains("the `legacy_records` key of acf.toml"),
            "{x:?}"
        );
        assert_eq!(owner_key("reference"), Some("references"));
        assert_eq!(owner_key("old-records"), Some("legacy_records"));
        assert_eq!(owner_key("legacy_records"), Some("legacy_records"));
        assert_eq!(owner_key("vendor"), None);
    }

    #[test]
    fn sr68_so_trong_ho_so_cu() {
        // Cấu hình như một repo thật: hồ sơ cũ `docs`, `README.md`; sổ khai trong `docs/so`.
        let d = repo(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            (
                "solution-space.md",
                &format!(
                    "{KINDS_HEAD}| `docs/so/a.md` | frozen | x |\n| `docs/so/b.md` | append-only | x |\n"
                ),
            ),
            ("docs/so/a.md", "x\n"),
            ("docs/so/b.md", "x\n"),
            ("docs/x.md", "x\n"),
            ("README.md", "x\n"),
            ("refs/s.md", "x\n"),
        ]);
        let owner = owner_kinds(&["docs".into(), "README.md".into()], "refs");
        let (dos, tr) = load(&d);
        assert!(sr68(&dos, &owner).is_empty());
        // Tệp sổ tính cho loại của bảng, không tính lại cho hồ sơ cũ.
        let names: Vec<String> = tr.iter().map(|(p, _)| p.clone()).collect();
        assert_eq!(
            counts(&d, &dos, &names, &owner),
            "file kinds: append-only 1, frozen 1, generated 0, git-ignored 0, abandoned 0 files; in acf.toml: legacy-records 2, references 1 files\n"
        );
        // Hai khoá của `acf.toml` lồng nhau: đỏ ở `acf.toml`, và mỗi tệp chỉ đếm một lần.
        let owner = owner_kinds(&["refs".into()], "refs");
        let f = sr68(&dos, &owner);
        assert_eq!(
            f.iter().map(|x| (x.file.display().to_string(), x.msg.clone())).collect::<Vec<_>>(),
            [(
                "acf.toml".to_string(),
                "`refs` (kind `legacy-records`) overlaps `refs` (kind `references`); a folder has one kind".to_string()
            )]
        );
        assert!(counts(&d, &dos, &names, &owner)
            .ends_with("in acf.toml: legacy-records 1, references 0 files\n"));
        // Không có dòng bảng nhưng có tệp dưới `acf.toml`: vẫn in.
        let e = repo(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            ("solution-space.md", "x\n"),
            ("refs/s.md", "x\n"),
        ]);
        let (dos, tr) = load(&e);
        let names: Vec<String> = tr.iter().map(|(p, _)| p.clone()).collect();
        assert_eq!(
            counts(&e, &dos, &names, &owner_kinds(&[], "refs")),
            "file kinds: append-only 0, frozen 0, generated 0, git-ignored 0, abandoned 0 files; in acf.toml: legacy-records 0, references 1 files\n"
        );
        assert_eq!(counts(&e, &dos, &names, &owner_kinds(&[], "khac")), "");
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
        let f = sr66(&d, ".", &dos, &tr);
        assert_eq!(
            msgs(&f),
            ["unknown file kind `reference` (known: append-only, frozen, generated, git-ignored, abandoned)"],
            "{f:?}"
        );
        assert_eq!(f[0].line, 5);
        let names: Vec<String> = tr.iter().map(|(p, _)| p.clone()).collect();
        assert_eq!(
            counts(&d, &dos, &names, &owner_kinds(&[], "references")),
            "file kinds: append-only 2, frozen 1, generated 1, git-ignored 0, abandoned 0 files; in acf.toml: legacy-records 0, references 0 files\n"
        );
        // Chưa có dòng loại nào thì không in.
        let e = repo(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            ("solution-space.md", KINDS_HEAD),
        ]);
        let (dos, _) = load(&e);
        assert_eq!(
            counts(&e, &dos, &names, &owner_kinds(&[], "references")),
            ""
        );
    }
}
