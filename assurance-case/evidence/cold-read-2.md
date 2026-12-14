# Cold read lần 2 (11/12/2026)

Chạy trên các tệp đã tách (C-27), agent không thấy kết quả lần 1. 18 điểm. Phần lớn điểm nặng của lần 1 đã hết; điểm mới chủ yếu sinh ra từ chính các sửa đổi lần 1 (BP-1 thêm tên công khai, cột Tradeoffs, C-29 so với C-7).

## Phạm vi đọc

`checks/cold_read_scope.py` lần đầu báo nhầm: hàm bỏ dấu `./` ở đầu đường dẫn đã cắt luôn dấu chấm của `.github/`, nên tệp được phép bị báo là lố. Đã sửa.

Sau khi sửa, check bắt thêm đường đọc vòng: `gh api .../contents`, `.../pulls`, và `git log/show/diff/ls-files`. Kết quả:
- Lần 1: đỏ, 8 chỗ lố.
- Lần 2: đỏ, 2 chỗ lố. Agent liệt kê tệp trên `master` và tệp của PR #3 qua GitHub API, rồi dùng điều đó cho điểm 5 bên dưới. Lời giao chỉ cho phép `gh api` để đọc cấu hình; agent coi các endpoint khác cũng là "chỉ đọc".

Theo C-27, lần cold read 2 không được tính là đạt bước 6. Các điểm vẫn được ghi vì mỗi điểm kiểm lại được trên tài liệu. Lần sau, lời giao phải liệt kê endpoint được phép.

## A. Chủ dự án quyết (ô ④)

Đã trả lời ngày 11/12/2026: 1 thành C-35 (thêm SR-17), 2 thành C-36, 3 thành C-37, 4 thành C-38 (thêm KL-13), 5 thành C-39, 6 thành C-40, 7 thành C-41 (thêm SR-18, KL-14), 8 thành C-42, 9: agent soạn TC-1 tới TC-22 ở `domain-knowledge.md`, chủ dự án duyệt qua PR.

| # | Điểm | Mã |
|---|---|---|
| 1 | BP-1 có "tên công khai", nhưng CODEOWNERS khoá theo đường dẫn: thêm hay đổi tên một tệp công khai ngoài 4 đường dẫn đã khoá thì merge được mà không cần duyệt. Tên công khai là những đường dẫn nào? | BP-1, C-33, SR-2, SR-4 |
| 2 | SR-11, SR-12 lấy nhật ký phiên làm bằng chứng (C-32), nhưng nhật ký nằm trên máy, CI không thấy, repo lại public. Có đưa nhật ký vào repo không, và xác nhận của "phiên khác" có chặn merge không? | C-32, SR-11, SR-12, AC-3 |
| 3 | Proof 1 đỏ mà không do Unknowns (R thiếu Argument, K thiếu Re-verification) có chặn merge không; nhận ra "do Unknowns" bằng gì | C-30, SR-1, SR-9 |
| 4 | SR-7: R-7 (làm sau) có còn hiệu lực; chuỗi truy kết thúc ở Goal (G-5) hay đi qua K có tính là truy về R; `drafts/` có được miễn | SR-7, R-4, R-7 |
| 5 | C-28 (Rust) có áp cho `checks/` không; hiện đã có một check bằng Python | C-28 |
| 6 | Phần tất định của SR-16 (dòng ghi "tra" mà không có địa chỉ) có chặn merge không | SR-16, R-6, C-30 |
| 7 | Check nào nằm trong CODEOWNERS (C-31); agent xoá một check của Proof 2 có cần duyệt không | C-31, R-4, R-5, R-8 |
| 8 | Assessment có Potential Impact là Risk: README nói chủ dự án chốt, nhưng `domain-knowledge.md` không khoá | README, AS-1 tới AS-3 |
| 9 | Xác nhận đáp án đúng của CQ-1 tới CQ-5 để làm bộ test cho SR-5 | SR-5, CQ-1 tới CQ-5 |

## B. Agent sửa (lỗi hay lệch do agent viết)

Đã sửa ngày 11/12/2026:
- B1: cột "Used by R" lấy theo bảng Argument (K-1, K-3, K-6, K-12); SR-9 báo đỏ khi hai chỗ lệch, bảng Argument là chuẩn.
- B2: Argument R-2 nêu KL-8, KL-9, KL-12; R-6 nêu KL-10; Unknowns thêm ca PR thử cho K-8.
- B3: SR-10 đọc dòng "Sai:" trong cột "Verified by", đòi dòng Unknowns.
- B4: điền Tradeoffs cho C-1 tới C-28 (agent ghi lại, chờ duyệt).
- B5: Rationale của C-27, C-29 tới C-34 chỉ còn mã problem space; C-32 hết vòng trace.
- B6: thêm KL-12 (ghi qua shell).
- B7: C-7 ghi rõ phần được C-29 thay; C-25 trỏ về định nghĩa chuẩn.
- B8: SR-14 chỉ xét tên công khai.
- B9: SR-16 định nghĩa "tra" và địa chỉ kiểm được; Glossary dùng URL schema.org.
- B10: Type viết hoa thống nhất; bảng PH ghi bot đã có. "không khuyên" ở C-1 tới C-6, C-12 có lý do.

| # | Điểm | Mã |
|---|---|---|
| B1 | Cột "Used by R" của K lệch với cột Domain knowledge của Argument (K-1, K-3, K-6, K-12) | SR-9, SR-10 |
| B2 | Argument R-2 bỏ sót KL-9; R-6 bỏ sót KL-10. K-8 chưa đo ca PR chạm `choices.md` mà không có duyệt của chủ dự án | Argument, K-8 |
| B3 | SR-10: chưa quy định ghi kết quả kiểm lại K ở đâu; thiếu vế "ghi vào Unknowns" của C-19 | SR-10, C-19 |
| B4 | C-34 đòi kiểm Tradeoffs trên mọi dòng, SR-4 chỉ kiểm dòng được trỏ; "chưa ghi" phải tính là thiếu | C-34, SR-4, SR-6 |
| B5 | Rationale của C-27, C-29 tới C-34 có "cold read 1 (A…)", không phải mã; C-32 trỏ SR, tạo vòng trace | SR-6, choices.md |
| B6 | SR-3 không thấy ghi qua lệnh shell; thêm KL | SR-3, KL-4 |
| B7 | C-7 ghi "hook chặn lúc ghi", C-29 ghi "chỉ cảnh báo"; chưa có dấu C-29 thay một phần C-7 | C-7, C-29 |
| B8 | SR-14: "tên trong code" chỉ gồm tên công khai của kiểu, module, hàm (theo C-33 tên bên trong là việc agent) | SR-14 |
| B9 | SR-16, SR-9: "chưa tra" chứa chuỗi "tra"; "schema.org" không có URL | SR-16, SR-9 |
| B10 | Quy ước (thành check được): Type hoa thường, C-25 nhắc tên tệp cũ, K-12 Used by có AC-2, bảng PH ghi danh tính agent "chưa" dù bot đã có | nhiều |
