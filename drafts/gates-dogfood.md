# Cổng 1 và cổng 2 của chính repo này (C-68, C-69)

Agent chuẩn bị ngày 12/12/2026; chủ dự án chốt. Trả lời xong thì agent ghi các dòng C, điền Subdomains, thêm bảng Slices vào Specification, rồi xoá tệp này.

## Cổng 1: bài toán

R-1 tới R-9 đã xác nhận ngày 11/12/2026. Đặc tính kiến trúc đã chốt (AC-1 tới AC-3, C-26). Cổng 1 chỉ còn hai câu.

**Câu 1. Business domain, subdomain và loại (ô ④).** Chia lại ngày 12/12/2026 theo Khononov, *Learning Domain-Driven Design* (`isbn-9781098100124`), các câu trích đã qua `kiem_doan`:
- subdomain và loại do chiến lược kinh doanh quyết: "The subdomains and their types are defined by the company’s business strategy" (mục 19 đoạn 1);
- mỗi subdomain là một nhóm use case cùng người làm, cùng thực thể, cùng dữ liệu (mục 21 đoạn 1);
- gọi tên theo việc gì, không theo làm thế nào: "the focus on the functionality—the “what” rather than the “how”" (mục 194 đoạn 3).

Bản đề xuất trước (SD-1 tới SD-5) bỏ, vì đặt tên bằng cơ chế của lời giải (cổng, guard, Proof 1, CLI) và lấy một đặc tính (chất lượng codebase) làm subdomain.

**Business domain:** bảo đảm phần mềm do agent làm (software assurance): chủ dự án tin được phần mềm agent làm ra mà không phải soát (G-1).

| ID | Subdomain (việc gì; tên tạm) | Người làm | Làm việc với | Từ đâu | Loại đề xuất | Vì sao |
|---|---|---|---|---|---|---|
| SD-1 | Xác lập ý chủ dự án: kể vấn đề, chốt yêu cầu, chọn giữa các phương án | chủ dự án; agent đề xuất | Goal, R, lựa chọn | MS-1, MS-2; R-2, R-3 | core | chỗ khác biệt: chỉ chủ dự án quyết; phức tạp, còn đổi nhiều |
| SD-2 | Lập luận bảo đảm: mỗi yêu cầu đạt nhờ lời hứa nào, quy luật nào, có bằng chứng | agent; máy thay người soát | claim, lập luận, bằng chứng | MS-3; R-1 | core | lý do framework tồn tại: tin mà không cần soát |
| SD-3 | Truy gốc: mỗi thứ có vì yêu cầu nào; mất gốc thì bỏ | agent | dấu vết yêu cầu → lời hứa → code | MS-4; R-4 | supporting | cần cho SD-2, tự nó không tạo khác biệt |
| SD-4 | Tra và dẫn nguồn: kiến thức công khai có nguồn, câu trích khớp từng chữ | agent | nguồn, đoạn, câu trích | R-6 | supporting | phần tra ngành đã giải; phần kiểm câu trích riêng nhưng đơn giản |
| SD-5 | Lập kế hoạch giao: chia lát, xếp thứ tự | agent đề xuất; chủ dự án chốt | lát, thứ tự | C-69 | supporting | agile đã có cách; chỉ thêm luật lát khép kín lập luận |
| SD-6 | Đánh giá mã: tìm nợ, thử test bằng đột biến | agent | mã, test | R-8 | generic | ngành đã có công cụ, dùng lại |
| SD-7 | Đưa tới người dùng: cài đặt, hướng dẫn | người lạ | gói cài, hướng dẫn | G-2, R-7 | generic | mọi dự án mã nguồn mở làm như nhau |

- A: đồng ý business domain, bảy subdomain và loại (agent khuyên)
- B: sửa tên, gộp, tách, hay đổi loại dòng nào (tên là của chủ dự án)

**Câu 2. Phạm vi (BP-1).** C-70 chọn đưa framework thành CLI `acf` cho người dùng, nhưng C-62 giữ R-7 (người lạ dùng) ngoài vòng đầu. Hai lựa chọn này vướng nhau.

- A: đưa một phần R-7 vào vòng đầu: người lạ, dự án mới, dùng Claude Code. Dự án đã có code và agent khác vẫn để sau. Agent khuyên cách này, vì CLI không có người lạ dùng thì không kiểm được R-7.
- B: giữ R-7 ngoài vòng đầu; CLI làm trước chỉ cho chủ dự án dùng trên repo khác của mình.
- C: giữ nguyên, hoãn CLI tới sau vòng đầu.

## Cổng 2: kế hoạch

Story map theo luồng của người dùng: cài → `init` → viết hồ sơ → kiểm ở CI → qua cổng. Các lát đề xuất (nếu câu 2 chọn A):

| Lát | Gồm | R | Vì sao thứ tự này |
|---|---|---|---|
| SL-1 (MVP) | `cargo install` được `acf`; `acf init` sinh hồ sơ thư mục từ mẫu nhúng; `acf check` chạy Proof 1 trên hồ sơ đó | R-7 (phần dự án mới) | mỏng nhất chạy từ đầu tới cuối; giá trị cao, rủi ro cao (người lạ có hiểu mẫu không) |
| SL-2 | `acf.toml` thay chỗ ghi cứng; `acf guard install`; GitHub Action; bản build trên Releases | R-2, R-7 | người lạ có cổng giữ quyền như repo này; chạm guard nên cần duyệt |
| SL-3 | `acf status`, `acf gate`, `acf slice`, `acf new` | R-3 | agent hỏi đúng lúc, gom câu hỏi theo cổng |
| SL-2b | Gói phương pháp (C-71): `acf init --method ddd`, `acf method`; gói DDD đầu tiên gồm các bước, cột mẫu, luật kiểm (business domain có trước; subdomain trỏ về MS hoặc CQ; tên không chứa từ của lời giải; loại có dòng C) | R-3, R-6 | ngay sau SL-1 và SL-2: người lạ chia subdomain không bị lỗi agent vừa mắc |
| SL-4 | dự án đã có code, agent khác | R-7 (phần còn lại) | để sau vòng đầu |

Lượng tử: một bản build duy nhất (`acf`), không tách server. Không có đánh đổi đáng kể nên agent tự ghi vào Design (ô ②).

**Câu 3. Lát và thứ tự.**
- A: đồng ý SL-1 tới SL-4 theo thứ tự trên (agent khuyên)
- B: đổi thứ tự hay gộp lát

Khi giá trị và rủi ro kéo về hai hướng khác nhau, agent làm theo Cohn: giá trị cao, rủi ro cao làm trước (README, Gates and slices).
