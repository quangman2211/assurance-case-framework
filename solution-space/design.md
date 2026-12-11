# Solution space: Design

Bên trong máy. Phần Specification ở `specification.md` (C-27). Agent quyết (ô ②), theo các design constraint trong `choices.md`; mỗi quyết định ghi căn cứ. Phần còn lại của Design viết ở bước 8; hình thái sản phẩm đã chọn ở C-43.

Architecture characteristics nằm ở `architecture-characteristics.md` (AC-1 tới AC-3), tách khỏi tệp này vì thuộc BP-1 và cần CODEOWNERS khoá.

Design constraint đã có trong `choices.md`: C-7, C-8, C-10, C-11, C-13, C-15 tới C-18, C-20, C-39, C-43.

## Decisions

| ID | Decision | Rationale | Date |
|---|---|---|---|
| D-1 | Crate Rust (C-28, C-43) đặt trong `checks/`, không thêm tên mới ở gốc repo | C-35: tên ở gốc là tên công khai; đặt bên trong thì không cần đổi `.github/public-names.txt` | 11/12/2026 |
| D-2 | Bước 7 và bước 8 của một lát đi chung một nhánh; check đỏ được commit trên nhánh, merge cùng code khi xanh | SR-1 chặn merge khi còn check tất định đỏ; README bước 7 | 11/12/2026 |
| D-3 | Thay đổi trỏ về dòng C bằng dòng cuối commit `Choice: C-n` | SR-4 cần chỗ trỏ máy đọc được; quy ước | 11/12/2026 |
| D-4 | Miễn SR-7 (tệp cấu hình công cụ, C-38): `.gitignore`, `.github/`, `Cargo.toml`, `Cargo.lock`, tệp cấu hình formatter và linter. `figures/*.svg` truy qua tài liệu truy được có nhắc tên hình; hình chỉ bản nháp dùng thì miễn như `drafts/`. `examples/` truy qua tài liệu truy được có nhắc thư mục ví dụ (README dẫn tới ví dụ, G-2); mã bên trong ví dụ là của dự án ví dụ nên không tính | C-38. `CLAUDE.md` không miễn: nó chứa quy tắc làm việc, phải truy được | 11/12/2026 |
| D-5 | Lớp giữ của `checks/` (C-41): bảng ánh xạ SR → check và code ở `checks/sr-map.toml`, giữ bằng `guard sr-map` thay vì CODEOWNERS (C-55: chỉ thêm thì xanh, bỏ thì cần `Choice: C-n`); cấu hình mutation testing ở `checks/mutants.toml`; các check của R-2 là tệp chạy riêng `guard` trong `checks/src/bin/guard/`, không dùng mã ngoài thư mục đó; `checks/Cargo.toml` cũng khoá vì nó quyết định cái gì được build. Khoá trong CODEOWNERS ngay | C-41; SR-2 xét theo CODEOWNERS nên tên phải có trước; nếu guard dùng mã ở tệp không khoá thì agent sửa được nó gián tiếp | 11/12/2026 |
| D-6 | Máy phát triển dùng toolchain Rust GNU (`stable-x86_64-pc-windows-gnu`); bản phát hành cho Windows build ở CI. Đổi sang MSVC khi cần crate gọi thư viện C | Chủ dự án chọn GNU 11/12/2026: nhẹ, không cần phần C++ của Build Tools; code Rust thuần như nhau ở hai toolchain | 11/12/2026 |
| D-7 | SR-16 chạy trong job `proof1` (lệnh `checks proof1`), không thêm check bắt buộc mới. Dấu "tra" là một mục riêng trong ô (cách nhau bằng `,` hay `;`): "tra", "tra 11/12/2026", "tra ngày 11/12/2026". Bảng Unknowns không xét. Dòng "tra" thiếu nguồn mà mã ở ô đầu có trong cột Codes của Unknowns thì chỉ báo | C-40, C-37; chữ "tra" trong câu văn ("agent tra hoặc đo") không phải lời khai nguồn; thêm check bắt buộc phải sửa ba tệp khoá |
| D-8 | SR-7 và SR-18 chạy trong job `proof1`. SR-7: một tệp truy được khi nhắc tới một mã có dòng trong hồ sơ, đi theo các mã trong dòng đó tới một R hay một G. SR-18: bảng ánh xạ là `checks/sr-map.toml`, đích là `đường/dẫn` hoặc `đường/dẫn#hàm`; SR có ở cột Codes của Unknowns mà chưa có check thì chỉ báo | C-38, C-41, C-37; không thêm check bắt buộc (D-7) |
| D-9 | SR-4 so bản ở nhánh gốc với bản hiện tại theo mục: dòng C trong `choices.md`; dòng G, O, R, BP và cột prefLabel trong `problem-space/requirements.md`; mã và tên đặc tính trong `architecture-characteristics.md`; từng tên trong `.github/public-names.txt`. Có mục đổi thì phải có commit với dòng `Choice: C-n`, và dòng C đó đủ `actionOption`, Tradeoffs, `Recommendation`, `agent` là chủ dự án, `endTime`. Chạy ở job `proof1` khi là PR | D-3; C-41, C-42 (lớp giữ và Assessment miễn) |
| D-10 | Adapter hook của SR-3 là lệnh `guard hook`: đọc JSON của hook PreToolUse, trả cảnh báo qua `hookSpecificOutput.additionalContext`, luôn thoát 0. Cấu hình ở `.claude/settings.json` trong repo, khoá (C-48) | C-29, C-43, C-48; dạng hook theo https://code.claude.com/docs/en/hooks.md: "String added to Claude's context alongside the tool result.", tra 11/12/2026 |
| D-11 | SR-11 dùng cargo-mutants trên phần đổi của PR (`--in-diff`), chỉ các tệp `.rs` có trong `checks/sr-map.toml`. Mutant sống phải có trong `checks/mutants.toml` kèm lý do. Cài bằng `taiki-e/install-action` theo https://mutants.rs/ci.html: "The recommended way to install cargo-mutants is using install-action", tra 11/12/2026 | C-18, C-20, C-41 |
| D-12 | Nợ code (SR-13) là: `cargo clippy -D warnings` và `cargo fmt --check` ở job `unit-tests`. Bộ đọc JSON viết tay trong `checks/src/json.rs` để giữ D-1 (không thư viện ngoài) | C-16, C-28 |
| D-13 | SR-14 (phần tên) xét mục `pub` trong crate thư viện (có `src/lib.rs`); chạy trong job `proof1`. Tên khớp khi các từ của nó (tách `_` và chữ hoa) đúng bằng một prefLabel, hoặc bằng một prefLabel sau một động từ đứng đầu trong danh sách `VERBS` của `checks/src/naming.rs` | C-17, C-33; tên bên trong là việc agent, nên chỉ xét tên ra khỏi crate |
