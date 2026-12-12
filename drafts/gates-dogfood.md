# Cổng 1 và cổng 2 của chính repo này (C-68, C-69)

Agent chuẩn bị ngày 12/12/2026; chủ dự án chốt. Trả lời xong thì agent ghi các dòng C, điền Subdomains, thêm bảng Slices vào Specification, rồi xoá tệp này.

## Cổng 1: bài toán

R-1 tới R-9 đã xác nhận ngày 11/12/2026. Đặc tính kiến trúc đã chốt (AC-1 tới AC-3, C-26). Cổng 1 chỉ còn hai câu.

**Câu 1. Loại subdomain (ô ④).** Agent đề xuất:

| ID | Subdomain | Loại đề xuất | Lý do |
|---|---|---|---|
| SD-1 | Giữ quyền quyết của chủ dự án (cổng, tệp khoá, guard) | core | lợi thế riêng: không công cụ SDD nào giữ việc chỉ chủ dự án đổi R |
| SD-2 | Lập luận và bằng chứng (S, K ⊢ R, trace, Proof 1) | core | lõi của framework (C-51) |
| SD-3 | Nguồn và trích dẫn (reference corpus, project corpus) | supporting | cần cho R-6, nhưng phần tra là việc của bộ não |
| SD-4 | Chất lượng codebase (nợ, mutation, tên) | generic | ngành đã có công cụ (linter, cargo-mutants); framework chỉ nối vào |
| SD-5 | Đưa tới người dùng (cài, CLI, Action, phát hành) | generic | cách làm chuẩn của ngành |

- A: đồng ý cả bảng (agent khuyên)
- B: sửa loại của dòng nào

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
| SL-4 | dự án đã có code, agent khác | R-7 (phần còn lại) | để sau vòng đầu |

Lượng tử: một bản build duy nhất (`acf`), không tách server. Không có đánh đổi đáng kể nên agent tự ghi vào Design (ô ②).

**Câu 3. Lát và thứ tự.**
- A: đồng ý SL-1 tới SL-4 theo thứ tự trên (agent khuyên)
- B: đổi thứ tự hay gộp lát

Khi giá trị và rủi ro kéo về hai hướng khác nhau, agent làm theo Cohn: giá trị cao, rủi ro cao làm trước (README, Gates and slices).
