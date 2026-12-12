# Cold read tài liệu 1 (SR-33)

Ngày 13/12/2026, nhánh `doc-debt-status`. Lời giao: `checks doc-read` (D-24). Phiên agent mới, không có bối cảnh, đọc README.md và CLAUDE.md. Kết quả: 8 câu cũ. Agent giao việc đã kiểm lại từng điểm với tệp thật.

| # | Chỗ | Câu cũ | Bằng chứng | Trạng thái |
|---|---|---|---|---|
| 1 | README.md, mục Examples | Bảng K của ví dụ bộ não "vẫn ghi lịch sử" | `examples/bo-nao/problem-space.md`: K đã theo mẫu, lịch sử ở MS, số liệu ở As-is process | đã sửa |
| 2 | CLAUDE.md, bảng Cấu trúc | `examples/bo-nao/` cả hai tầng "viết ngược từ code" | problem space viết lại từ lần thử 11/12/2026; chỉ solution space viết ngược từ code | đã sửa |
| 3 | CLAUDE.md, Quy tắc làm việc | Bản gốc ở `../cbok/framework-templates/ban-goc/` | thư mục đó không có; bản gốc ở `../cbok/framework-mau/ban-goc/` | đã sửa |
| 4 | CLAUDE.md, Quy tắc làm việc | "ba check bắt buộc" | `.github/branch-protection.json` có bốn: unit-tests, guard, proof1, mutants | đã sửa: trỏ tới tệp thay vì đếm |
| 5 | CLAUDE.md, Việc còn mở | SL-1 "chờ chủ dự án ở cổng 3" | bảng Slices: SL-1 closed (C-76) | giao phiên đang làm SL-2 sửa khi PR #75 merge |
| 6 | CLAUDE.md, Việc còn mở | C-79 check, đổi "Business" (C-80) còn là việc | SR-28 có check; README, `vocabulary.md` đã dùng "business domain" | như 5 |
| 7 | CLAUDE.md, Việc còn mở | Pipeline có cổng (C-68, C-69) còn là việc | README mục Gates and slices, SR-24, SR-28, hồ sơ dogfood qua cổng 1, 2 | như 5 |
| 8 | CLAUDE.md, Việc còn mở | `acf.toml` "chờ duyệt", `acf init`, `acf check` còn là việc | SR-29 (PR #71), SR-26, SR-27 đã có | như 5 |

Điểm 5 tới 8 cùng một mục, cùng một nguyên nhân: danh sách việc viết tay, không trỏ tới chỗ máy giữ (bảng Slices, Unknowns). D-23 không bắt vì mục không mang nhãn trạng thái (KL-26).
