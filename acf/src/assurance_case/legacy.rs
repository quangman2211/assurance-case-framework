//! SR-62: hồ sơ cũ chỉ được bớt (C-149). Một dự án đã có code giữ tài liệu cũ ở các thư mục
//! khai trong `legacy_records` của `acf.toml`. Dòng mới chỉ viết vào hồ sơ mới; hồ sơ cũ chỉ
//! được xoá dòng hay đổi dòng thành lời trỏ `moved to <mã mới>` khi chuyển. Mỗi điều chỉ ở
//! một chỗ có thẩm quyền.

use crate::assurance_case::proof1::{codes, Dossier, Finding, Level};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Chữ mở đầu lời trỏ.
pub const POINTER: &str = "moved to ";

/// Dòng được phép thêm vào hồ sơ cũ: dòng trống, hay lời trỏ `moved to` kèm ít nhất một mã,
/// mà mọi mã sau chữ ấy đều có trong hồ sơ mới (`defined`) ở cùng commit: lời trỏ treo thì
/// dòng cũ mất mà không có dòng mới.
pub fn allowed(line: &str, defined: &BTreeSet<String>) -> bool {
    line.trim().is_empty()
        || line.find(POINTER).is_some_and(|i| {
            let cs = codes(&line[i + POINTER.len()..]);
            !cs.is_empty() && cs.iter().all(|c| defined.contains(c))
        })
}

/// Đuôi tệp mà loại `append-only` áp được (sổ là văn bản). Tệp khác dưới đường dẫn khai sổ
/// không được miễn gì.
pub const LOG_EXT: &[&str] = &["md", "txt", "log", "csv", "jsonl"];

/// Đường dẫn dạng `/`, không `./` đầu, không `/` cuối.
pub fn norm(p: &str) -> String {
    let p = p.trim().replace('\\', "/");
    let p = p.trim_end_matches('/');
    p.strip_prefix("./").unwrap_or(p).to_string()
}

/// Tên tệp trong dòng `+++ ` của `git diff` (chạy với `core.quotePath=false`).
fn diff_path(l: &str) -> String {
    strip_side(l, "b/")
}

/// Tên ở dòng `--- `/`+++ `: bỏ TAB git thêm sau tên có dấu cách, ngoặc kép, và tiền tố.
fn strip_side(l: &str, side: &str) -> String {
    let f = l.trim_end_matches('\t').trim_matches('"');
    f.strip_prefix(side).unwrap_or(f).to_string()
}

/// Các dòng của khối bắt đầu sau đầu khối ở `lines[i]`: (dòng `-`, dòng `+`, có dấu
/// "No newline at end of file" ngay sau một dòng `-`).
fn hunk_body<'a>(lines: &[&'a str], i: usize) -> (Vec<&'a str>, Vec<&'a str>, bool) {
    let (mut minus, mut plus, mut eol) = (Vec::new(), Vec::new(), false);
    let mut last_minus = false;
    for l in lines.iter().skip(i + 1) {
        if let Some(t) = l.strip_prefix('-') {
            minus.push(t);
            last_minus = true;
        } else if let Some(t) = l.strip_prefix('+') {
            plus.push(t);
            last_minus = false;
        } else if l.starts_with('\\') {
            eol |= last_minus;
        } else {
            break;
        }
    }
    (minus, plus, eol)
}

/// Danh sách tên do git in với `-z` (tách bằng NUL), để tên có `"`, `\` hay TAB không bị đặt
/// trong ngoặc kép.
pub fn names_z(out: &[u8]) -> Vec<String> {
    out.split(|b| *b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .collect()
}

/// `acf.toml` và hồ sơ ở commit `rev`, đọc đúng tập tệp mà `Dossier::load` đọc (thư mục hồ sơ
/// theo `acf.toml` của chính commit ấy, nên đổi `dossier` trong nhánh không làm mất bản cũ).
pub fn at_rev(root: &Path, rev: &str) -> Result<(crate::config::Config, Dossier), String> {
    let show = |p: &str| {
        git(root)
            .args(["show", &format!("{rev}:{p}")])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
    };
    // `acf.toml` ở điểm rẽ mà không đọc được thì báo lỗi, không lặng lẽ coi hồ sơ ở gốc (sẽ mất
    // bảng loại tệp cũ).
    let cfg = match show("acf.toml") {
        Some(t) => {
            crate::config::parse(&t).map_err(|(n, e)| format!("acf.toml:{n} at {rev}: {e}"))?
        }
        None => crate::config::Config::default(),
    };
    let d = norm(&cfg.dossier);
    // `dossier = "."` thành `./choices.md`: `git show rev:./x` đọc từ gốc (`-C root`), nên đúng.
    let join = |f: &str| format!("{d}/{f}").trim_start_matches('/').to_string();
    let mut files: Vec<String> = [
        "choices.md",
        "architecture-characteristics.md",
        "problem-space.md",
        "solution-space.md",
    ]
    .iter()
    .map(|f| join(f))
    .collect();
    for layer in ["problem-space", "solution-space"] {
        let o = git(root)
            .args([
                "ls-tree",
                "-z",
                "--name-only",
                rev,
                "--",
                &format!("{}/", join(layer)),
            ])
            .output()
            .map(|o| o.stdout)
            .unwrap_or_default();
        files.extend(names_z(&o).into_iter().filter(|p| p.ends_with(".md")));
    }
    let texts: Vec<(String, String)> = files
        .into_iter()
        .filter_map(|p| show(&p).map(|t| (p, t)))
        .collect();
    let refs: Vec<(&str, &str)> = texts
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    Ok((cfg, Dossier::from_texts(&refs)))
}

/// Lệnh git không đặt tên có dấu trong ngoặc kép dạng mã bát phân, để tên khớp tên thật.
pub fn git(root: &Path) -> Command {
    let mut c = Command::new("git");
    c.args(["-c", "core.quotePath=false", "-C"]).arg(root);
    c
}

/// Các dòng thêm vào trong một `git diff -U0`: (tệp, số dòng mới, chữ).
pub fn added(diff: &str) -> Vec<(String, usize, String)> {
    let mut out = Vec::new();
    let mut file = String::new();
    let mut n = 0;
    // Dòng `+++ ` chỉ là đầu tệp khi nằm giữa `diff --git` và `@@` đầu tiên; trong khối, dòng
    // nội dung bắt đầu bằng `++ ` cũng thành `+++ `.
    let mut header = false;
    let lines: Vec<&str> = diff.lines().collect();
    // Dòng `+` giống hệt một dòng `-` của cùng khối không phải dòng mới (chỉ đổi dấu xuống
    // dòng cuối tệp hay chỗ đứng).
    let mut same: Vec<&str> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if l.starts_with("diff --git ") {
            header = true;
        } else if let (true, Some(f)) = (header, l.strip_prefix("+++ ")) {
            file = diff_path(f);
        } else if let Some(h) = l.strip_prefix("@@ ") {
            header = false;
            same = hunk_body(&lines, i).0;
            // `@@ -a,b +c,d @@`: dòng mới bắt đầu ở c.
            n = h
                .split_whitespace()
                .find_map(|p| p.strip_prefix('+'))
                .and_then(|p| p.split(',').next())
                .and_then(|p| p.parse().ok())
                .unwrap_or(0);
        } else if let Some(t) = l.strip_prefix('+') {
            if let Some(k) = same.iter().position(|s| *s == t) {
                same.remove(k);
            } else {
                out.push((file.clone(), n, t.to_string()));
            }
            n += 1;
        }
    }
    out
}

/// Mỗi dòng thêm vào mà không phải lời trỏ là một lỗi đỏ.
pub fn sr62(added: &[(String, usize, String)], defined: &BTreeSet<String>) -> Vec<Finding> {
    added
        .iter()
        .filter(|(_, _, t)| !allowed(t, defined))
        .map(|(f, n, t)| Finding {
            sr: "SR-62",
            file: PathBuf::from(f),
            line: *n,
            level: Level::Red,
            msg: if t.contains(POINTER) {
                "`moved to` points to a code the assurance case does not define".into()
            } else {
                "line added to the old records (`legacy_records`); they may only lose lines".into()
            },
            fix: Some(
                "write the new row in the assurance case; in the old records, only delete a row or turn it into `moved to <new code>`"
                    .into(),
            ),
        })
        .collect()
}

/// Đường dẫn khai loại `append-only` (sổ chỉ ghi thêm) trong bảng loại tệp của Design
/// (bảng có cột `Path` và `Kind`, C-150), bỏ dấu `` ` `` và `/` cuối.
pub fn append_only(d: &Dossier) -> Vec<String> {
    kind_paths(d, "append-only")
}

/// Bảng loại tệp: bảng có cột `Path` và `Kind` ở tầng Design (`solution-space.md` hay thư mục
/// `solution-space/`), như C-150 viết; bảng khác có hai cột ấy (thành phần, dịch vụ) không tính.
pub fn is_kinds_table(t: &crate::table::Table) -> bool {
    t.has_header(&["Path", "Kind"])
        && t.file.components().any(|c| {
            let c = c.as_os_str();
            c == "solution-space.md" || c == "solution-space"
        })
}

/// Đường dẫn khai loại `kind` trong bảng loại tệp, chuẩn hoá.
pub fn kind_paths(d: &Dossier, kind: &str) -> Vec<String> {
    d.tables
        .iter()
        .filter(|t| is_kinds_table(t))
        .flat_map(|t| {
            t.rows
                .iter()
                .filter(|r| t.cell(r, "Kind").trim_matches('`') == kind)
                .map(|r| norm(t.cell(r, "Path").trim_matches('`')))
        })
        .filter(|p| !p.is_empty())
        .collect()
}

/// `file` nằm dưới một trong `paths` (hay chính là nó).
pub fn under(file: &str, paths: &[String]) -> bool {
    paths
        .iter()
        .any(|p| file == p || file.starts_with(&format!("{p}/")))
}

/// Khoảng của một đầu hunk `@@ -a,b +c,d @@` theo dấu `sign`: (bắt đầu, số dòng; thiếu là 1).
pub fn range(hunk: &str, sign: char) -> (usize, usize) {
    hunk.split_whitespace()
        .find_map(|p| p.strip_prefix(sign))
        .map(|p| {
            let mut it = p.split(',').map(|x| x.parse::<usize>().unwrap_or(0));
            (it.next().unwrap_or(0), it.next().unwrap_or(1))
        })
        .unwrap_or((0, 0))
}

/// SR-63: trong sổ chỉ ghi thêm, mỗi lần sửa chỉ được thêm dòng ở cuối tệp. `diff` là
/// `git diff -U0`; `old_len(tệp)` là số dòng của tệp ở điểm rẽ (`None`: tệp mới). Tệp mới chỉ
/// được khi bảng loại khai chính đường dẫn của nó (`logs`); tệp mới dưới một thư mục khai là sổ
/// thì đỏ, vì nó được miễn SR-7 mà SR-63 chưa có gì để so.
pub fn sr63(diff: &str, old_len: impl Fn(&str) -> Option<usize>, logs: &[String]) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut file = String::new();
    let mut gone = String::new();
    let mut header = false;
    let lines: Vec<&str> = diff.lines().collect();
    for (i, l) in lines.iter().enumerate() {
        if l.starts_with("diff --git ") {
            header = true;
            continue;
        }
        if !header && !l.starts_with("@@ ") {
            continue;
        }
        if let Some(f) = l.strip_prefix("--- ") {
            gone = strip_side(f, "a/");
            continue;
        }
        if let Some(f) = l.strip_prefix("+++ ") {
            // Tệp bị xoá: `+++ /dev/null`, tên ở dòng `---`.
            if f == "/dev/null" {
                out.push(Finding {
                    sr: "SR-63",
                    file: PathBuf::from(&gone),
                    line: 1,
                    level: Level::Red,
                    msg: "append-only log deleted".into(),
                    fix: Some(
                        "restore the log; an append-only log only gains lines at its end".into(),
                    ),
                });
                // Không xét các khối của tệp đã xoá nữa.
                file.clear();
                header = false;
                continue;
            }
            file = diff_path(f);
            if old_len(&file).is_none() && !logs.contains(&file) {
                out.push(Finding {
                    sr: "SR-63",
                    file: PathBuf::from(&file),
                    line: 1,
                    level: Level::Red,
                    msg: "new file in a folder declared append-only".into(),
                    fix: Some(
                        "declare the new log by its own path in the File kinds table, or keep the file outside the log folder and trace it to an R"
                            .into(),
                    ),
                });
            }
            continue;
        }
        let Some(h) = l.strip_prefix("@@ ") else {
            continue;
        };
        header = false;
        if file.is_empty() {
            continue;
        }
        let ((a, removed), (c, _)) = (range(h, '-'), range(h, '+'));
        let Some(len) = old_len(&file) else {
            continue;
        };
        // Sổ không có xuống dòng cuối tệp: ghi thêm ở cuối biến dòng cuối thành `-b`, `\ No
        // newline`, `+b`, rồi các dòng mới. Dòng cũ giữ nguyên chữ thì vẫn là ghi thêm.
        let (minus, plus, eol) = hunk_body(&lines, i);
        let eol_only = eol
            && a + removed == len + 1
            && plus.len() >= minus.len()
            && plus[..minus.len()] == minus[..];
        let msg = if removed > 0 && !eol_only {
            "line changed or deleted in an append-only log"
        } else if a < len {
            "line inserted before the end of an append-only log"
        } else {
            continue;
        };
        out.push(Finding {
            sr: "SR-63",
            file: PathBuf::from(&file),
            line: c,
            level: Level::Red,
            msg: msg.into(),
            fix: Some(
                "an append-only log only gains lines at its end; add a new line that corrects the old one"
                    .into(),
            ),
        });
    }
    out
}

/// Đường dẫn đã có loại (C-150): các sổ chỉ ghi thêm trong bảng loại tệp và các thư mục
/// `legacy_records`.
#[derive(Default)]
pub struct Kinded {
    pub legacy: Vec<String>,
    pub logs: Vec<String>,
    /// Lưu trữ đóng băng (SR-65): như sổ, chỉ tệp văn bản được miễn, để khai thư mục code là
    /// đóng băng không né được SR-7.
    pub frozen: Vec<String>,
    /// Nội dung sinh ra (SR-66): mọi tệp phải có dấu sinh ra ở đầu, nên tệp nào cũng miễn.
    pub generated: Vec<String>,
}

impl Kinded {
    /// Tệp chỉ chịu luật của loại (SR-62, SR-63): SR-7 không bắt truy về R, SR-59 không coi là
    /// chưa áp. Dưới đường dẫn sổ chỉ tệp văn bản (`LOG_EXT`) mới được miễn, để khai một thư mục
    /// code là sổ không né được SR-7. Dưới `legacy_records`, dòng thêm nào cũng đỏ SR-62 nên tệp
    /// nào cũng chỉ bớt được.
    pub fn covers(&self, file: &str) -> bool {
        let ext = file.rsplit_once('.').map_or("", |(_, e)| e);
        under(file, &self.legacy)
            || under(file, &self.generated)
            || (LOG_EXT.contains(&ext) && (under(file, &self.logs) || under(file, &self.frozen)))
    }
}

/// `Kinded` của hồ sơ `d` và `legacy_records` `dirs`.
pub fn kinded(d: Option<&Dossier>, dirs: &[String]) -> Kinded {
    Kinded {
        legacy: dirs
            .iter()
            .map(|p| norm(p))
            .filter(|p| !p.is_empty())
            .collect(),
        logs: d.map(append_only).unwrap_or_default(),
        frozen: d.map(|d| kind_paths(d, "frozen")).unwrap_or_default(),
        generated: d.map(|d| kind_paths(d, "generated")).unwrap_or_default(),
    }
}

/// SR-62 và SR-63 với `--base`: so cây làm việc với điểm rẽ khỏi `base`. Sổ chỉ ghi thêm đọc
/// từ hồ sơ ở `dossier`. SR-62 xét các thư mục `dirs` (`legacy_records`) trừ các sổ; SR-63 xét
/// các sổ.
pub fn sr62_base(
    root: &Path,
    dossier: &Path,
    dirs: &[String],
    base: &str,
) -> Result<Vec<Finding>, String> {
    let d = Dossier::load(dossier).ok();
    let logs = d.as_ref().map(append_only).unwrap_or_default();
    let defined = d.map(|d| d.defined()).unwrap_or_default();
    let dirs: Vec<String> = dirs
        .iter()
        .map(|p| norm(p))
        .filter(|p| !p.is_empty())
        .collect();
    sr62_63(root, &dirs, &logs, &defined, base)
}

/// Phần chạy git của `sr62_base`, với danh sách sổ cho sẵn.
pub fn sr62_63(
    root: &Path,
    dirs: &[String],
    logs: &[String],
    defined: &BTreeSet<String>,
    base: &str,
) -> Result<Vec<Finding>, String> {
    let git = |args: &[&str]| git(root).args(args).output().map_err(|e| e.to_string());
    let mb = git(&["merge-base", base, "HEAD"])?;
    if !mb.status.success() {
        return Err(String::from_utf8_lossy(&mb.stderr).trim().to_string());
    }
    let mb = String::from_utf8_lossy(&mb.stdout).trim().to_string();
    // Sổ và hồ sơ cũ khai ở điểm rẽ cũng xét: đổi `dossier`, bỏ dòng khai hay bỏ khoá trong nhánh
    // không né được luật.
    let (base_cfg, base_d) = at_rev(root, &mb)?;
    let base_logs = append_only(&base_d);
    let mut logs = logs.to_vec();
    for p in base_logs.clone() {
        if !logs.contains(&p) {
            logs.push(p);
        }
    }
    let mut dirs = dirs.to_vec();
    for p in base_cfg
        .legacy_records
        .iter()
        .map(|p| norm(p))
        .filter(|p| !p.is_empty())
    {
        if !dirs.contains(&p) {
            dirs.push(p);
        }
    }
    let (dirs, logs) = (&dirs[..], &logs[..]);
    if dirs.is_empty() && logs.is_empty() {
        return Ok(Vec::new());
    }
    let diff_of = |paths: &[String]| -> Result<String, String> {
        // `--text --no-textconv`: tệp mà `.gitattributes` đánh `-diff` hay `binary` vẫn ra từng
        // dòng, để SR-62, SR-63 không im lặng trước "Binary files differ".
        let mut args = vec![
            "diff",
            "-U0",
            "--no-renames",
            "--inter-hunk-context=0",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            "--text",
            "--no-textconv",
            "--no-color",
            "--no-ext-diff",
            mb.as_str(),
            "--",
        ];
        args.extend(paths.iter().map(String::as_str));
        let o = git(&args)?;
        if !o.status.success() {
            return Err(String::from_utf8_lossy(&o.stderr).trim().to_string());
        }
        Ok(String::from_utf8_lossy(&o.stdout).to_string())
    };
    let mut out = Vec::new();
    if !dirs.is_empty() {
        // Sổ trong hồ sơ cũ thoát SR-62 khi đã khai ở điểm rẽ. Sổ khai mới trong nhánh chỉ thoát
        // khi ở điểm rẽ tệp đã là sổ thật (`survey::log_at`; tệp chưa có thì không): khai một hồ
        // sơ cũ là sổ, hay đổi tên, chuyển, chép nó sang tệp mới rồi khai, mà ghi thêm vào thì
        // vẫn đỏ. Sổ mới trong hồ sơ cũ khai ở một PR trước, rồi mới ghi. Xét mỗi tệp một lần.
        let all = added(&diff_of(dirs)?);
        let free: BTreeSet<&str> = all
            .iter()
            .map(|(f, _, _)| f.as_str())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter(|f| {
                // Sổ đã khai ở điểm rẽ chỉ miễn tệp đã có khi ấy: chuyển, chép hồ sơ cũ vào thư
                // mục sổ, hay tạo tệp mới có nội dung trong đó, vẫn tính cho SR-62.
                (under(f, &base_logs)
                    && git(&["cat-file", "-e", &format!("{mb}:{f}")])
                        .is_ok_and(|o| o.status.success()))
                    || (under(f, logs) && crate::assurance_case::survey::log_at(root, f, &mb))
            })
            .collect();
        let lines: Vec<_> = all
            .iter()
            .filter(|(f, _, _)| !free.contains(f.as_str()))
            .cloned()
            .collect();
        out.extend(sr62(&lines, defined));
        out.extend(declared_logs(root, &mb, logs, &base_logs, dirs)?);
    }
    if !logs.is_empty() {
        let old_len = |f: &str| {
            let o = git(&["show", &format!("{mb}:{f}")]).ok()?;
            o.status
                .success()
                .then(|| String::from_utf8_lossy(&o.stdout).lines().count())
        };
        out.extend(sr63(&diff_of(logs)?, old_len, logs));
    }
    Ok(out)
}

/// SR-62 lúc khai sổ: sổ khai mới (chưa khai ở điểm rẽ `mb`) mà phủ một tệp hồ sơ cũ (`dirs`) đã
/// có ở điểm rẽ và chưa là sổ thật thì đỏ ở chính tệp ấy, để khai ở PR này rồi ghi ở PR sau không
/// né được.
fn declared_logs(
    root: &Path,
    mb: &str,
    logs: &[String],
    base_logs: &[String],
    dirs: &[String],
) -> Result<Vec<Finding>, String> {
    let mut out = Vec::new();
    for p in logs.iter().filter(|p| !under(p, base_logs)) {
        let o = git(root)
            .args(["ls-tree", "-r", "-z", "--name-only", mb, "--", p])
            .output()
            .map_err(|e| e.to_string())?;
        if !o.status.success() {
            return Err(String::from_utf8_lossy(&o.stderr).trim().to_string());
        }
        for f in names_z(&o.stdout)
            .into_iter()
            .filter(|f| under(f, std::slice::from_ref(p)) && under(f, dirs) && !under(f, base_logs))
            .filter(|f| !crate::assurance_case::survey::log_at(root, f, mb))
        {
            out.push(Finding {
                sr: "SR-62",
                file: PathBuf::from(&f),
                line: 1,
                level: Level::Red,
                msg: format!("`{f}` is an old record, not a log at the branch point; it cannot be declared append-only"),
                fix: Some("take it out of the append-only row: old records only lose lines or turn them into pointers; new lines go into the assurance case".into()),
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sr62_loi_tro_va_dong_them() {
        let def: BTreeSet<String> = ["BP-3".to_string(), "R-1".to_string()].into();
        let allowed = |l: &str| super::allowed(l, &def);
        assert!(allowed(""));
        assert!(allowed("   "));
        assert!(allowed("| BR-12 | moved to BP-3 |"));
        assert!(!allowed("| BR-12 | moved to the new place |"));
        assert!(!allowed("| BR-13 | a new rule |"));
        // Mã đứng trước `moved to` không tính: lời trỏ phải trỏ sau chữ ấy.
        assert!(!allowed("| R-1 | moved to the new place |"));
        // Lời trỏ treo: mã chưa có trong hồ sơ mới thì đỏ (giấu được nợ).
        assert!(!allowed("| BR-12 | moved to KL-1 |"));
        assert!(!allowed("| BR-12 | moved to BP-3, KL-1 |"));
        assert!(allowed("| BR-12 | moved to BP-3, R-1 |"));
        // Lời của chủ dự án sang sổ lời (ST), luật sang BP, mục tiêu sang G.
        let def2: BTreeSet<String> = ["ST-1".to_string(), "G-2".to_string()].into();
        assert!(super::allowed("| x | moved to ST-1 |", &def2));
        assert!(super::allowed("| x | moved to G-2 |", &def2));
        assert!(!allowed("| x | moved to ST-1 |"));
        let diff = "diff --git a/docs/a.md b/docs/a.md\n--- a/docs/a.md\n+++ b/docs/a.md\n@@ -3 +3 @@\n-| BR-12 | old |\n+| BR-12 | moved to BP-3 |\n@@ -9,0 +10,2 @@\n+| BR-13 | new |\n+\n";
        let a = added(diff);
        assert_eq!(
            a,
            [
                (
                    "docs/a.md".to_string(),
                    3,
                    "| BR-12 | moved to BP-3 |".to_string()
                ),
                ("docs/a.md".to_string(), 10, "| BR-13 | new |".to_string()),
                ("docs/a.md".to_string(), 11, String::new()),
            ]
        );
        let f = sr62(&a, &def);
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].file.to_string_lossy().to_string(), f[0].line),
            ("docs/a.md".into(), 10)
        );
    }

    #[test]
    fn sr63_so_chi_ghi_them() {
        let d = Dossier::from_texts(&[(
            "solution-space.md",
            "| Path | Kind | Evidence |\n|---|---|---|\n| `docs/so/` | `append-only` | x |\n| docs/adr | old-records | y |\n| | append-only | z |\n",
        )]);
        assert_eq!(append_only(&d), ["docs/so"]);
        assert!(under("docs/so/a.md", &["docs/so".into()]));
        assert!(under("docs/so", &["docs/so".into()]));
        assert!(!under("docs/sox/a.md", &["docs/so".into()]));
        assert_eq!(range("-4 +4,2 @@", '-'), (4, 1));
        assert_eq!(range("-4 +4,2 @@", '+'), (4, 2));
        let len = |f: &str| (f != "docs/so/new.md").then_some(5);
        // Thêm ở cuối: được. Tệp mới: được.
        assert!(sr63(
            "diff --git x\n+++ b/docs/so/a.md\n@@ -5,0 +6,2 @@\n+x\n+y\n",
            len,
            &[]
        )
        .is_empty());
        // Tệp mới: chỉ được khi khai chính đường dẫn của nó.
        let new = "diff --git x\n+++ b/docs/so/new.md\n@@ -0,0 +1 @@\n+x\n";
        assert!(sr63(new, len, &["docs/so/new.md".to_string()]).is_empty());
        let f = sr63(new, len, &["docs/so".to_string()]);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].msg, "new file in a folder declared append-only");
        // Xoá cả sổ: đỏ ở chính tệp ấy.
        let f = sr63(
            "diff --git x\n--- a/docs/so/a.md\n+++ /dev/null\n@@ -1 +0,0 @@\n-x\n",
            len,
            &[],
        );
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].file.clone(), f[0].line, f[0].msg.as_str()),
            (PathBuf::from("docs/so/a.md"), 1, "append-only log deleted")
        );
        // Dòng nội dung bắt đầu bằng `++ ` hay `-- ` trong khối không phải đầu tệp.
        let tricky = "diff --git x\n--- a/docs/so/a.md\n+++ b/docs/so/a.md\n@@ -5,0 +6,2 @@\n+++ dem\n+--- x\n";
        assert!(
            sr63(tricky, len, &[]).is_empty(),
            "{:?}",
            sr63(tricky, len, &[])
        );
        assert_eq!(
            added(tricky),
            [
                ("docs/so/a.md".to_string(), 6, "++ dem".to_string()),
                ("docs/so/a.md".to_string(), 7, "--- x".to_string())
            ]
        );
        // Không có `diff --git`: không có tệp nào.
        assert!(sr63("+++ b/docs/so/new.md\n@@ -0,0 +1 @@\n+x\n", len, &[]).is_empty());
        // Chèn giữa, sửa, xoá: đỏ.
        let f = sr63(
            "diff --git x\n+++ b/docs/so/a.md\n@@ -2,0 +3 @@\n+x\n",
            len,
            &[],
        );
        assert_eq!((f.len(), f[0].line), (1, 3));
        assert!(f[0].msg.contains("inserted"));
        let f = sr63(
            "diff --git x\n+++ b/docs/so/a.md\n@@ -4 +4 @@\n-a\n+b\n",
            len,
            &[],
        );
        assert!(f[0].msg.contains("changed or deleted"), "{f:?}");
        let f = sr63(
            "diff --git x\n+++ b/docs/so/a.md\n@@ -1,2 +0,0 @@\n-a\n-b\n",
            len,
            &[],
        );
        assert_eq!(f.len(), 1);
    }

    #[test]
    fn sr63_so_voi_nhanh_goc() {
        let d = crate::testutil::repo(&[
            ("docs/so/log.md", "| L-1 | a |\n"),
            ("docs/adr/a.md", "| BR-1 | a |\n"),
        ]);
        let dirs = vec!["docs".to_string()];
        let logs = vec!["docs/so".to_string()];
        // Ở nhánh gốc sổ đã là sổ thật: hai commit, lần nào cũng chỉ ghi thêm.
        crate::testutil::write(&d, &[("docs/so/log.md", "| L-1 | a |\n| L-2 | b |\n")]);
        crate::testutil::git(&d, &["commit", "-qam", "ghi them"]);
        crate::testutil::git(&d, &["checkout", "-q", "-b", "pr"]);
        // Cấu hình diff của người dùng không làm lệch tên tệp.
        crate::testutil::git(&d, &["config", "diff.mnemonicPrefix", "true"]);
        // Ghi thêm vào sổ: không đỏ, kể cả SR-62 dù sổ nằm trong `legacy_records`.
        crate::testutil::write(
            &d,
            &[("docs/so/log.md", "| L-1 | a |\n| L-2 | b |\n| L-3 | c |\n")],
        );
        assert!(sr62_63(&d, &dirs, &logs, &BTreeSet::new(), "base")
            .unwrap()
            .is_empty());
        // Thêm dòng vào hồ sơ cũ ngoài sổ: SR-62 vẫn đỏ.
        crate::testutil::write(&d, &[("docs/adr/a.md", "| BR-1 | a |\n| BR-2 | b |\n")]);
        let f = sr62_63(&d, &dirs, &logs, &BTreeSet::new(), "base").unwrap();
        assert_eq!(f.iter().map(|x| x.sr).collect::<Vec<_>>(), ["SR-62"]);
        // Sửa dòng cũ của sổ: SR-63 đỏ.
        crate::testutil::write(
            &d,
            &[
                ("docs/so/log.md", "| L-1 | x |\n| L-2 | b |\n"),
                ("docs/adr/a.md", "| BR-1 | a |\n"),
            ],
        );
        let f = sr62_63(&d, &dirs, &logs, &BTreeSet::new(), "base").unwrap();
        assert_eq!(f.iter().map(|x| x.sr).collect::<Vec<_>>(), ["SR-63"]);
        assert!(sr62_63(&d, &[], &[], &BTreeSet::new(), "base")
            .unwrap()
            .is_empty());
        assert!(sr62_63(&d, &[], &logs, &BTreeSet::new(), "nowhere").is_err());
        // Đường dẫn làm git lỗi: báo lỗi, không im lặng.
        assert!(sr62_63(&d, &["/abs".to_string()], &[], &BTreeSet::new(), "base").is_err());
    }

    /// Repo có hồ sơ cũ `docs/` ở nhánh gốc: `cu.md` một commit, `sua.md` có lần sửa dòng, `k.md`
    /// là sổ thật (hai commit chỉ ghi thêm), `k.rs` tệp code cùng lịch sử; đứng ở nhánh `pr`.
    fn repo_ho_so_cu() -> std::path::PathBuf {
        let d = crate::testutil::repo(&[
            ("docs/cu.md", "| BR-1 | a |\n"),
            ("docs/sua.md", "| BR-1 | a |\n"),
            ("docs/k.rs", "a\n"),
            ("docs/k.md", "a\n"),
        ]);
        crate::testutil::write(
            &d,
            &[
                ("docs/sua.md", "| BR-1 | x |\n"),
                ("docs/k.rs", "a\nb\n"),
                ("docs/k.md", "a\nb\n"),
            ],
        );
        crate::testutil::git(&d, &["commit", "-qam", "sua"]);
        crate::testutil::write(&d, &[("docs/sua.md", "| BR-1 | x |\n| BR-2 | y |\n")]);
        crate::testutil::git(&d, &["commit", "-qam", "them"]);
        crate::testutil::git(&d, &["checkout", "-q", "-b", "pr"]);
        d
    }

    #[test]
    fn sr62_vao_thu_muc_so_da_khai() {
        // Ở điểm rẽ đã khai thư mục sổ `docs/so` (có `docs/so/a.md`) trong hồ sơ cũ `docs`.
        let d = crate::testutil::repo(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            (
                "solution-space.md",
                "| Path | Kind | Evidence |\n|---|---|---|\n| `docs/so` | append-only | x |\n| `docs/mix/b.md` | append-only | x |\n",
            ),
            ("docs/so/a.md", "| L-1 | a |\n"),
            ("docs/mix/b.md", "| L-1 | a |\n"),
            ("docs/r.md", "| R-1 | a |\n"),
        ]);
        crate::testutil::git(&d, &["checkout", "-q", "-b", "pr"]);
        let dirs = vec!["docs".to_string()];
        // Chuyển hồ sơ cũ vào thư mục sổ rồi ghi thêm: tệp mới ở điểm rẽ, vẫn đỏ SR-62.
        crate::testutil::git(&d, &["mv", "docs/r.md", "docs/so/r.md"]);
        crate::testutil::write(&d, &[("docs/so/r.md", "| R-1 | a |\n| R-3 | c |\n")]);
        crate::testutil::git(&d, &["add", "-A"]);
        // Khai thư mục cha của một sổ đã khai: sổ ấy không bị xét lại lúc khai.
        let logs = vec!["docs/so".to_string(), "docs/mix".to_string()];
        let f = sr62_63(&d, &dirs, &logs, &BTreeSet::new(), "base").unwrap();
        let got: Vec<(&str, String, usize)> = f
            .iter()
            .map(|x| (x.sr, x.file.display().to_string(), x.line))
            .collect();
        let r = "docs/so/r.md".to_string();
        assert_eq!(
            got,
            [
                ("SR-62", r.clone(), 1),
                ("SR-62", r.clone(), 2),
                ("SR-63", r.clone(), 1)
            ],
            "{f:?}"
        );
        // Ghi thêm vào sổ đã có ở điểm rẽ: được.
        crate::testutil::git(&d, &["reset", "-q", "--hard", "base"]);
        crate::testutil::write(&d, &[("docs/so/a.md", "| L-1 | a |\n| L-2 | b |\n")]);
        assert!(sr62_63(&d, &dirs, &logs, &BTreeSet::new(), "base")
            .unwrap()
            .is_empty());
    }

    #[test]
    fn sr62_doi_ten_va_chep_khong_ne_duoc() {
        let d = repo_ho_so_cu();
        let dirs = vec!["docs".to_string()];
        // Đổi tên hay chép hồ sơ cũ sang tệp mới, khai là sổ rồi ghi thêm: vẫn đỏ. Sổ mới trong
        // hồ sơ cũ phải khai ở một PR trước (khi ấy nó đã khai ở điểm rẽ).
        crate::testutil::write(
            &d,
            &[
                ("docs/cu.md", "| BR-1 | a |\n"),
                ("docs/sua.md", "| BR-1 | x |\n| BR-2 | y |\n"),
                ("docs/cu2.md", "| BR-1 | a |\n| BR-9 | moi |\n"),
            ],
        );
        crate::testutil::git(&d, &["add", "-A"]);
        let logs = vec!["docs/cu2.md".to_string()];
        let f = sr62_63(&d, &dirs, &logs, &BTreeSet::new(), "base").unwrap();
        assert_eq!(
            f.iter()
                .map(|x| (x.sr, x.file.display().to_string()))
                .collect::<Vec<_>>(),
            [
                ("SR-62", "docs/cu2.md".to_string()),
                ("SR-62", "docs/cu2.md".to_string())
            ],
            "{f:?}"
        );
        // Sổ thật ở điểm rẽ (`docs/k.md`), khai trong nhánh rồi ghi thêm: được.
        crate::testutil::git(&d, &["rm", "-q", "-f", "docs/cu2.md"]);
        crate::testutil::write(&d, &[("docs/k.md", "a\nb\nc\n")]);
        let logs = vec!["docs/k.md".to_string()];
        assert!(sr62_63(&d, &dirs, &logs, &BTreeSet::new(), "base")
            .unwrap()
            .is_empty());
    }

    #[test]
    fn sr62_khai_so_moi_khong_ne_duoc() {
        // Ở nhánh gốc: hồ sơ cũ `docs/cu.md` (một commit) và `docs/sua.md` (có lần sửa dòng),
        // chưa khai sổ nào.
        let d = repo_ho_so_cu();
        // Sổ thật: tệp văn bản, hai commit chỉ ghi thêm; tệp code cùng lịch sử thì không.
        use crate::assurance_case::survey::log_at;
        assert!(log_at(&d, "docs/k.md", "base"));
        assert!(!log_at(&d, "docs/k.rs", "base"));
        assert!(!log_at(&d, "docs/cu.md", "base"));
        assert!(!log_at(&d, "docs/sua.md", "base"));
        let dirs = vec!["docs".to_string()];
        // Nhánh khai hai tệp là sổ rồi ghi thêm: SR-62 vẫn đỏ, vì ở điểm rẽ chúng chưa là sổ.
        let logs = vec!["docs/cu.md".to_string(), "docs/sua.md".to_string()];
        crate::testutil::write(
            &d,
            &[
                ("docs/cu.md", "| BR-1 | a |\n| BR-9 | moi |\n"),
                (
                    "docs/sua.md",
                    "| BR-1 | x |\n| BR-2 | y |\n| BR-9 | moi |\n",
                ),
            ],
        );
        let f = sr62_63(&d, &dirs, &logs, &BTreeSet::new(), "base").unwrap();
        let mut files: Vec<String> = f
            .iter()
            .filter(|x| x.sr == "SR-62")
            .map(|x| x.file.display().to_string())
            .collect();
        files.sort();
        // Mỗi tệp hai lỗi: dòng thêm, và khai hồ sơ cũ là sổ.
        assert_eq!(
            files,
            ["docs/cu.md", "docs/cu.md", "docs/sua.md", "docs/sua.md"],
            "{f:?}"
        );
        // Chỉ khai (chưa ghi thêm) hồ sơ cũ là sổ: đỏ ngay lúc khai, để tách hai PR không né được.
        crate::testutil::write(
            &d,
            &[
                ("docs/cu.md", "| BR-1 | a |\n"),
                ("docs/sua.md", "| BR-1 | x |\n| BR-2 | y |\n"),
            ],
        );
        let f = sr62_63(&d, &dirs, &["docs".to_string()], &BTreeSet::new(), "base").unwrap();
        let mut got: Vec<String> = f.iter().map(|x| x.file.display().to_string()).collect();
        got.sort();
        assert_eq!(got, ["docs/cu.md", "docs/k.rs", "docs/sua.md"], "{f:?}");
        assert!(f[0].msg.contains("cannot be declared append-only"), "{f:?}");
        // Sổ khai ngoài hồ sơ cũ: luật này không xét (SR-63 lo phần ghi).
        assert!(sr62_63(
            &d,
            &["docs/cu.md".to_string()],
            &["docs/sua.md".to_string()],
            &BTreeSet::new(),
            "base"
        )
        .unwrap()
        .is_empty());
        // Khai một sổ mới chưa có tệp nào ở điểm rẽ: được.
        assert!(sr62_63(
            &d,
            &dirs,
            &["docs/so-moi".to_string()],
            &BTreeSet::new(),
            "base"
        )
        .unwrap()
        .is_empty());
    }

    #[test]
    fn sr62_so_da_khai_o_diem_re() {
        // Sổ đã khai ở điểm rẽ (như sổ của một repo đã áp dụng): không bị xét lại lúc khai, dù
        // lịch sử của nó chưa đủ để `log_at` nhận là sổ.
        let d = crate::testutil::repo(&[
            ("choices.md", "x\n"),
            ("problem-space.md", "x\n"),
            (
                "solution-space.md",
                "| Path | Kind | Evidence |\n|---|---|---|\n| `docs/so.md` | append-only | x |\n",
            ),
            ("docs/so.md", "| L-1 | a |\n"),
        ]);
        crate::testutil::git(&d, &["checkout", "-q", "-b", "pr"]);
        crate::testutil::write(&d, &[("docs/so.md", "| L-1 | a |\n| L-2 | b |\n")]);
        let logs = vec!["docs/so.md".to_string()];
        assert!(
            sr62_63(&d, &["docs".to_string()], &logs, &BTreeSet::new(), "base")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn sr62_63_ten_cach_va_cuoi_tep() {
        let len = |f: &str| (f != "docs/so/new.md").then_some(5);
        // Tên có dấu cách: git thêm TAB sau tên ở dòng `---`/`+++`.
        let sp = "diff --git x\n--- a/docs/nk/so co cach.md\t\n+++ b/docs/nk/so co cach.md\t\n@@ -5,0 +6 @@\n+f\n";
        assert!(sr63(sp, len, &[]).is_empty(), "{:?}", sr63(sp, len, &[]));
        assert_eq!(added(sp)[0].0, "docs/nk/so co cach.md");
        let gone =
            "diff --git x\n--- a/docs/nk/so co cach.md\t\n+++ /dev/null\n@@ -1,5 +0,0 @@\n-a\n";
        assert_eq!(
            sr63(gone, len, &[])[0].file,
            PathBuf::from("docs/nk/so co cach.md")
        );
        // Sổ thiếu xuống dòng cuối tệp: ghi thêm ở cuối vẫn là ghi thêm.
        let eol = "diff --git x\n--- a/docs/so/a.md\n+++ b/docs/so/a.md\n@@ -5 +5,2 @@\n-e\n\\ No newline at end of file\n+e\n+f\n";
        assert!(sr63(eol, len, &[]).is_empty(), "{:?}", sr63(eol, len, &[]));
        assert_eq!(
            added(eol),
            [("docs/so/a.md".to_string(), 6, "f".to_string())]
        );
        // Chỉ thêm xuống dòng cuối tệp, không thêm dòng: chữ không đổi, không đỏ.
        let nl = "diff --git x\n--- a/docs/so/a.md\n+++ b/docs/so/a.md\n@@ -5 +5 @@\n-e\n\\ No newline at end of file\n+e\n";
        assert!(sr63(nl, len, &[]).is_empty());
        assert!(added(nl).is_empty());
        // Sửa dòng cuối, hay dấu ở dòng giữa: vẫn đỏ.
        let edit = eol.replace("+e\n+f", "+E\n+f");
        assert_eq!(sr63(&edit, len, &[]).len(), 1);
        let mid = eol.replace("@@ -5 +5,2 @@", "@@ -3 +3,2 @@");
        assert_eq!(sr63(&mid, len, &[]).len(), 1);
        let noeol = eol.replace("\\ No newline at end of file\n", "");
        assert_eq!(sr63(&noeol, len, &[]).len(), 1);
    }

    #[test]
    fn sr63_doi_ten_va_chep() {
        // `diff.renames` của người dùng không làm đổi tên hay chép sổ thành im lặng.
        let d = crate::testutil::repo(&[("docs/nk/s.md", "a\nb\n")]);
        crate::testutil::git(&d, &["config", "diff.renames", "copies"]);
        let logs = vec!["docs/nk".to_string()];
        crate::testutil::git(&d, &["mv", "docs/nk/s.md", "docs/nk/t.md"]);
        let f = sr62_63(&d, &[], &logs, &BTreeSet::new(), "base").unwrap();
        let msgs: Vec<_> = f
            .iter()
            .map(|x| (x.file.display().to_string(), x.msg.as_str()))
            .collect();
        assert!(
            msgs.contains(&("docs/nk/s.md".into(), "append-only log deleted")),
            "{msgs:?}"
        );
        assert!(
            msgs.contains(&(
                "docs/nk/t.md".into(),
                "new file in a folder declared append-only"
            )),
            "{msgs:?}"
        );
        // Chép sổ sang tệp mới cùng thư mục (với `diff.renames=copies`), cùng lúc ghi thêm vào
        // sổ: git chỉ dò bản chép từ tệp đã đổi; không có `--no-renames` thì tệp mới mất dòng `+++`.
        crate::testutil::git(&d, &["mv", "docs/nk/t.md", "docs/nk/s.md"]);
        std::fs::copy(d.join("docs/nk/s.md"), d.join("docs/nk/u.md")).unwrap();
        crate::testutil::write(&d, &[("docs/nk/s.md", "a\nb\nc\n")]);
        crate::testutil::git(&d, &["add", "-A"]);
        let f = sr62_63(&d, &[], &logs, &BTreeSet::new(), "base").unwrap();
        let msgs: Vec<_> = f
            .iter()
            .map(|x| (x.file.display().to_string(), x.msg.as_str()))
            .collect();
        assert_eq!(
            msgs,
            [(
                "docs/nk/u.md".to_string(),
                "new file in a folder declared append-only"
            )]
        );
        // `diff.interHunkContext` không gộp khối và chèn dòng ngữ cảnh: tệp hồ sơ cũ thiếu
        // xuống dòng cuối, xoá một dòng giữa và thêm dấu xuống dòng cuối thì không có dòng mới.
        let e = crate::testutil::repo(&[(
            "docs/old/a.md",
            "| BR-1 | a |\n| BR-2 | b |\n| BR-3 | c |\n| BR-4 | d |",
        )]);
        crate::testutil::git(&e, &["config", "diff.interHunkContext", "5"]);
        crate::testutil::write(
            &e,
            &[(
                "docs/old/a.md",
                "| BR-1 | a |\n| BR-3 | c |\n| BR-4 | d |\n",
            )],
        );
        let dirs = vec!["docs/old".to_string()];
        assert!(sr62_63(&e, &dirs, &[], &BTreeSet::new(), "base")
            .unwrap()
            .is_empty());
    }

    #[test]
    fn sr63_so_khai_o_diem_re() {
        // Đổi `dossier` và bỏ dòng khai sổ trong nhánh: sổ khai ở điểm rẽ vẫn được SR-63 xét.
        let k =
            "| Path | Kind | Evidence |\n|---|---|---|\n| `docs/so/log.md` | append-only | x |\n";
        let d = crate::testutil::repo(&[
            (
                "acf.toml",
                "dossier = \"ac\"\nlegacy_records = [\"docs/old\"]\n",
            ),
            ("ac/choices.md", "x\n"),
            ("ac/problem-space.md", "x\n"),
            ("ac/solution-space.md", k),
            ("docs/so/log.md", "a\nb\n"),
            ("docs/old/r.md", "| BR-1 | a |\n"),
        ]);
        crate::testutil::git(&d, &["mv", "ac", "ac2"]);
        crate::testutil::write(
            &d,
            &[
                ("acf.toml", "dossier = \"ac2\"\n"),
                ("ac2/solution-space.md", "x\n"),
                ("docs/so/log.md", "X\nb\n"),
                ("docs/old/r.md", "| BR-1 | a |\n| BR-2 | b |\n"),
            ],
        );
        let f = sr62_base(&d, &d.join("ac2"), &[], "base").unwrap();
        let srs: Vec<&str> = f.iter().map(|x| x.sr).collect();
        assert!(srs.contains(&"SR-63"), "{f:?}");
        assert!(srs.contains(&"SR-62"), "{f:?}");
    }

    #[test]
    fn sr62_63_tep_nhi_phan() {
        // `.gitattributes` đánh `-diff` thì git chỉ in "Binary files differ"; SR-62, SR-63 vẫn xét.
        let d = crate::testutil::repo(&[
            (".gitattributes", "*.jsonl -diff\ndocs/old/** binary\n"),
            ("docs/so/log.jsonl", "{\"a\":1}\n{\"b\":2}\n"),
            ("docs/old/r.md", "| BR-1 | a |\n"),
        ]);
        let dirs = vec!["docs/old".to_string()];
        let logs = vec!["docs/so".to_string()];
        crate::testutil::write(
            &d,
            &[
                ("docs/so/log.jsonl", "{\"a\":9}\n{\"b\":2}\n"),
                ("docs/old/r.md", "| BR-1 | a |\n| BR-2 | b |\n"),
                ("docs/old/blob.bin", "x\u{0}y\n"),
            ],
        );
        crate::testutil::git(&d, &["add", "-A"]);
        let f = sr62_63(&d, &dirs, &logs, &BTreeSet::new(), "base").unwrap();
        let got: Vec<_> = f
            .iter()
            .map(|x| (x.sr, x.file.display().to_string()))
            .collect();
        assert!(
            got.contains(&("SR-63", "docs/so/log.jsonl".into())),
            "{got:?}"
        );
        assert!(got.contains(&("SR-62", "docs/old/r.md".into())), "{got:?}");
        assert!(
            got.contains(&("SR-62", "docs/old/blob.bin".into())),
            "{got:?}"
        );
    }

    #[test]
    fn sr62_so_voi_nhanh_goc() {
        let d = crate::testutil::repo(&[
            ("docs/a.md", "| BR-1 | a |\n| BR-2 | b |\n| BR-3 | c |\n"),
            ("other.md", "x\n"),
        ]);
        let dirs = vec!["docs".to_string()];
        assert!(sr62_base(&d, &d, &dirs, "base").unwrap().is_empty());
        // Xoá BR-1, đổi BR-2 thành lời trỏ, thêm BR-4; tệp ngoài hồ sơ cũ thì không xét.
        crate::testutil::write(
            &d,
            &[
                (
                    "docs/a.md",
                    "| BR-2 | moved to BP-1 |\n| BR-3 | c |\n| BR-4 | d |\n",
                ),
                ("other.md", "x\ny\n"),
            ],
        );
        // BP-1 chưa có trong hồ sơ mới: lời trỏ treo, đỏ.
        let f = sr62_base(&d, &d, &dirs, "base").unwrap();
        assert_eq!(f.len(), 2, "{f:?}");
        assert!(f[0].msg.contains("does not define"), "{f:?}");
        crate::testutil::write(
            &d,
            &[
                ("choices.md", "x\n"),
                (
                    "problem-space.md",
                    "| ID | Policy |\n|---|---|\n| BP-1 | p |\n",
                ),
                ("solution-space.md", "x\n"),
            ],
        );
        let f = sr62_base(&d, &d, &dirs, "base").unwrap();
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].line, 3);
        assert!(sr62_base(&d, &d, &[], "base").unwrap().is_empty());
        assert!(sr62_base(&d, &d, &dirs, "nowhere").is_err());
    }
}
