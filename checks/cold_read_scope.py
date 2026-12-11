"""Kiểm phạm vi đọc của một lần cold read (C-27).

Đọc nhật ký (transcript JSONL) của agent cold read, lấy mọi lần gọi công cụ,
so tệp được chạm với checks/cold-read-allow.txt. Chạm ngoài danh sách thì
lần cold read đó không được tính: in từng chỗ lố và thoát mã 1.

Dùng: python -I checks/cold_read_scope.py <transcript.jsonl> <repo_root>
"""
import fnmatch
import json
import re
import sys
from pathlib import Path, PurePosixPath

READ_TOOLS = {"Read": "file_path", "NotebookRead": "notebook_path"}
SEARCH_TOOLS = {"Grep", "Glob"}


def tool_calls(transcript: Path):
    for line in transcript.read_text(encoding="utf-8").splitlines():
        try:
            entry = json.loads(line)
        except json.JSONDecodeError:
            continue
        stack = [entry]
        while stack:
            node = stack.pop()
            if isinstance(node, dict):
                if node.get("type") == "tool_use" and "name" in node:
                    yield node["name"], node.get("input") or {}
                stack.extend(node.values())
            elif isinstance(node, list):
                stack.extend(node)


def relative(path: str, root: Path):
    p = path.replace("\\", "/")
    r = str(root).replace("\\", "/").rstrip("/")
    if p.lower().startswith(r.lower() + "/"):
        p = p[len(r) + 1:]
    elif re.match(r"^[A-Za-z]:/|^/", p):
        return None  # ngoài repo
    while p.startswith("./"):
        p = p[2:]
    return str(PurePosixPath(p))


def allowed(rel: str, patterns):
    return any(fnmatch.fnmatch(rel, pat) for pat in patterns)


def repo_files(root: Path):
    return [str(PurePosixPath(p.relative_to(root))) for p in root.rglob("*")
            if p.is_file() and ".git" not in p.parts]


def main(transcript: str, root: str) -> int:
    root_path = Path(root).resolve()
    patterns = [l.strip() for l in (root_path / "checks/cold-read-allow.txt").read_text(encoding="utf-8").splitlines()
                if l.strip() and not l.startswith("#")]
    files = repo_files(root_path)
    breaches = []
    calls = list(tool_calls(Path(transcript)))
    if not calls:
        # Không có lần gọi công cụ nào: không có bằng chứng agent đã đọc gì, nên không được coi là xanh.
        print("đỏ (nhật ký không có lần gọi công cụ nào, hoặc sai tệp)")
        return 1
    for name, args in calls:
        if name in READ_TOOLS:
            rel = relative(str(args.get(READ_TOOLS[name], "")), root_path)
            if rel is None or not allowed(rel, patterns):
                breaches.append(f"{name}: {args.get(READ_TOOLS[name])}")
        elif name in SEARCH_TOOLS:
            target = relative(str(args.get("path") or "."), root_path) or "<ngoài repo>"
            if not allowed(target, patterns):
                breaches.append(f"{name} trên '{target}' (tìm rộng hơn danh sách được phép)")
        elif name in ("Bash", "PowerShell"):
            cmd = str(args.get("command", ""))
            # Đọc nội dung repo qua GitHub API hay git lịch sử là đường vòng quanh danh sách tệp.
            vong = re.findall(r"gh api \S*?/(contents|pulls|commits|git/|compare|issues|tarball|zipball)\S*", cmd)
            vong += re.findall(r"\bgit (log|show|diff|ls-files|ls-tree|cat-file|grep)\b", cmd)
            vong += re.findall(r"raw\.githubusercontent\.com", cmd)
            if vong:
                breaches.append(f"{name}: đọc vòng qua {', '.join(sorted(set(vong)))}")
            touched = [f for f in files if f in cmd.replace("\\", "/") and not allowed(f, patterns)]
            if touched:
                breaches.append(f"{name}: chạm {', '.join(sorted(set(touched)))}")
        elif name in ("Edit", "Write", "NotebookEdit"):
            breaches.append(f"{name}: cold read chỉ được đọc")
    for b in breaches:
        print("LỐ", b)
    print("đỏ" if breaches else "xanh", f"({len(breaches)} chỗ lố)")
    return 1 if breaches else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2]))
