# Cold read lần 3 (11/12/2026)

Chạy trên `master` sau PR #5. Lời giao liệt kê đúng 10 tệp và 4 endpoint `gh api`.

**Phạm vi đọc:** `checks/cold_read_scope.py` báo **xanh, 0 chỗ lố**. Đây là lần cold read đầu tiên tính được cho bước 6 theo C-27.

**Kết quả:** 21 điểm; agent kiểm lại tay các điểm 1, 2, 5, 20 trên tệp và thấy đúng. Lần 1: 21 điểm, lần 2: 18, lần 3: 21. Số điểm không giảm vì mỗi lần sửa thêm luật mới (SR-17, SR-18, TC), và luật mới lại có chỗ mơ hồ.

## A. Chủ dự án quyết

| # | Điểm | Mã |
|---|---|---|
| 1 | Định nghĩa "mục được bảo vệ" nằm trong `specification.md`, tệp agent tự sửa, không khoá. Agent thu hẹp định nghĩa thì các check đọc nó ngừng bảo vệ. R-2 "đạt" không còn đứng | R-2, C-25, C-41 |
| 2 | Tên sản phẩm (C-35) nằm ở `README.md`, không khoá | BP-1, C-35 |
| 3 | SR-4 đòi một dòng C cho mọi thay đổi mục được bảo vệ; nhưng TC-4, TC-6, TC-22, C-42 là "agent đề xuất, chủ dự án duyệt", không có lựa chọn. Duyệt ở merge có đủ không; chỗ trỏ dòng C đặt ở đâu | SR-4, BP-2 |
| 4 | "Chạm mục được bảo vệ" tính theo mục hay theo tệp. Ví dụ altLabel: TC-7 nói "Agent", CODEOWNERS khoá cả tệp | SR-2, SR-3, SR-4, TC-7 |
| 5 | Check đỏ của bước 7 (viết trước code) bị SR-1 chặn merge | SR-1, README bước 7 |
| 6 | SR-12: "có fitness function" là ô không trống, hay trỏ tới check có thật (khi đó chặn mọi merge tới bước 7) | SR-12, AC-1 tới AC-3 |
| 7 | "chưa đạt" ở cột Tình trạng (R-1, do KL-2) có làm Proof 1 đỏ không | SR-9, R-1, KL-2 |
| 8 | Crate Rust đặt ở gốc (`src/`, `Cargo.toml`) hay trong `checks/` | SR-17, C-35, C-39 |
| 9 | Danh sách miễn của SR-7: `CLAUDE.md`, `figures/`, `examples/bo-nao/` | SR-7, C-38 |
| 10 | SR-5: đầu vào có cấu trúc (đường dẫn, mã vi phạm) để check tất định, hay câu tự do qua agent (chỉ báo) | SR-5, TC-8, TC-9 |

## B. Agent sửa

| # | Điểm | Mã |
|---|---|---|
| B1 | SR-17 chưa có trong Argument của R-2 | R-2 |
| B2 | SR-16 chưa nói xét tệp, bảng, cột nào; "chưa tra" khớp Unknowns bằng gì; README mục Sources ghi "schema.org" không URL | SR-16 |
| B3 | SR-16 nhận URL đơn thuần, trái BP-4 ("link kèm trích nguyên văn") | SR-16, BP-4 |
| B4 | Bảng Unknowns khớp mã bằng câu tự do; thêm cột mã. Dòng "K-2: kiểm…" và "Tradeoffs C-1 tới C-28" đã cũ | C-37, Unknowns |
| B5 | Trace có hai nguồn lệch: cột Trace của SR và bảng Argument (SR-6, SR-17, SR-18, SR-1); C-38 chưa nhắc chuỗi truy đi qua SR | SR-7, SR-8 |
| B6 | CQ-1, CQ-2 miền đáp án thiếu giá trị (đề xuất và duyệt; được miễn); TC-14, TC-15 lệch Rationale | CQ-1 tới CQ-3 |
| B7 | R-6: vế "khớp từng chữ" chỉ báo, chưa có KL | R-6, C-40 |
| B8 | K-8 ghi "đúng (đo)" nhưng ca duyệt CODEOWNERS chưa đo; SR-9 không bắt | K-8, R-2 |
| B9 | SR-17: xoá hay đổi tên tên đang có không bao giờ đỏ | SR-17 |
| B10 | SR-14: nguồn ubiquitous language; phần nào chặn | SR-14 |
| B11 | C-34 chưa SR nào phủ cho mọi dòng | C-34, SR-6 |
| B12 | Thiếu PH cho nhật ký phiên; SR-11 thiếu ánh xạ SR → code | SR-11, SR-12 |

## Trạng thái từng điểm (theo C-44, C-45)

Chủ dự án nhận xét: điểm nào cũng hỏi là không hợp lý. Xét lại theo BP-3 và C-45 thì cả 10 điểm phần A đều suy ra được từ dòng đã có, hoặc là cách làm bên trong. Không điểm nào phải hỏi.

| Điểm | Trạng thái | Căn cứ |
|---|---|---|
| A1 | Đã sửa: chuẩn ở mức tệp là CODEOWNERS (tệp khoá); định nghĩa trỏ về BP-1 | BP-1, C-27 |
| A2 | Đã sửa: tên sản phẩm ghi ở Vision trong `requirements.md` (tệp khoá) | C-35 |
| A3 | Đã sửa: SR-4 chỉ áp khi đổi một điều BP-1 liệt kê; thay đổi khác ở tệp khoá chỉ cần duyệt (SR-2) | BP-1, C-29 |
| A4 | Đã sửa: SR-2, SR-3 theo tệp; SR-4 theo mục; TC-7 sửa | K-8, C-27 |
| A5 | Agent quyết: D-2 (bước 7 và 8 chung nhánh) | SR-1 |
| A6 | Đã sửa: SR-12 đòi check có thật; AC-1 tới AC-3 vào Unknowns | C-37 |
| A7 | Đã sửa: R-1 có ở cột Codes của Unknowns | C-37, KL-2 |
| A8 | Agent quyết: D-1 (crate trong `checks/`) | C-35 |
| A9 | Agent quyết: D-4 (danh sách miễn) | C-38 |
| A10 | Đã sửa: SR-5 phần tất định nhận mã SR và đường dẫn; câu tự do chỉ báo | C-30 |
| B1, B5 | Đã sửa: cột Trace của SR là chuẩn; Argument khớp (kiểm bằng script) | SR-9 |
| B2, B3 | Đã sửa SR-16; trích schema.org vào Unknowns | BP-4 |
| B4 | Đã sửa: cột Codes; bỏ ba dòng cũ | C-37 |
| B6 | Đã sửa CQ-1, CQ-2, TC-14, TC-15, luật CQ-3 | C-14 |
| B7 | Ghi thành KL-15 | C-40 |
| B8 | Đã sửa: K-8 ghi phần chưa kiểm; nằm trong Unknowns | C-37 |
| B9 | Đã sửa SR-17 | C-35 |
| B10 | Đã sửa SR-14 | C-30 |
| B11 | Đã sửa SR-6 | C-34 |
| B12 | Đã sửa: PH-11; ánh xạ SR → check và code | C-36, C-41 |

## Soát riêng phần đổi (C-44)

Một phiên mới chỉ đọc diff. Có 15 điểm, 5 điểm nặng, đều do chính lần sửa này sinh ra. Đã sửa cả 15:
- Ghi "đã duyệt" cho các dòng CQ và TC vừa đổi sau PR #5: sửa lại thành "chờ duyệt". Thêm KL-16 (dấu xác nhận trong tệp không khoá tự ghi được).
- Chuẩn của mục được bảo vệ quay về BP-1; fitness function của AC-1 kiểm CODEOWNERS phủ đủ. Lời chú thích ở C-25 sửa theo.
- Lớp giữ của `checks/` có tên ngay (D-5) và được khoá trong CODEOWNERS.
- SR-4 xét mọi mục được bảo vệ, chỉ trừ Assessment (C-42) và lớp giữ (C-41).
- R-2 đổi thành **chưa đạt**, vì phần duyệt CODEOWNERS của K-8 chưa đo.
- C-45 ghi rõ thứ tự: phải đổi điều BP-1 liệt kê thì luôn hỏi. Bỏ câu "duyệt không phải quyết" (không có căn cứ).
- Thêm KL-17; SR-16 áp cho mọi bảng trừ `drafts/`; SR-14 chỉ dùng Glossary đã khoá; D-4 không miễn `CLAUDE.md`; C-43 ghi rõ plugin chỉ trái C-3 khi là hình thái duy nhất.

SR-17 giữ cách xét theo trạng thái: đã kiểm, gốc repo hiện khớp `.github/public-names.txt`.

Lần soát này tìm ra lỗi nặng mà ba lần cold read toàn bộ không thấy, vì nó chỉ nhìn phần vừa đổi. Cách C có tác dụng.
