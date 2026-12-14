# Cold read lần 1 (11/12/2026)

Bước 6 của vòng đời. Một agent mới, không biết cuộc trao đổi trước, chỉ đọc README, vocabulary, problem space, phần Specification, choices và architecture characteristics, rồi đối chiếu với repo và cấu hình GitHub thật. Nó chỉ báo điều làm đổi kết quả.

Kết luận: chưa SR nào viết check được trọn vẹn mà không cần hỏi thêm. 21 điểm, chia theo ai phải trả lời.

## A. Chủ dự án quyết (ô ④)

Đã trả lời ngày 11/12/2026: A1 thành C-29, A2 thành C-27, A3 thành C-30, A4 thành C-31, A5 thành C-32, A6 thành C-33, A7 thành C-34.

| # | Điểm | Mã |
|---|---|---|
| A1 | SR-3 chặn mọi lần agent ghi vào mục được bảo vệ, nhưng thực tế chủ dự án bảo agent ghi rồi duyệt PR (C-21 tới C-26 đều do bot ghi). Chủ dự án tự mở PR thì không tự duyệt được (GitHub không cho tác giả duyệt PR của mình, và `enforce_admins` bật). Cần chốt: đường hợp lệ để đổi mục được bảo vệ là gì | SR-3, R-2, C-7 |
| A2 | Mục được bảo vệ khoá theo mục (định nghĩa) hay cả tệp (CODEOWNERS). Theo tệp thì agent thêm K, PH, Unknowns cũng cần chủ dự án duyệt | SR-2, SR-3, SR-4 |
| A3 | Check nào chặn merge. Ngay khi có `checks/`, SR-9 (K-9 chưa kiểm) và SR-7 (tệp chưa có trace) sẽ đỏ, chỉ chủ dự án gỡ được; SR-15 không tất định. Nếu mọi check đều chặn thì không merge được gì | SR-1, C-6 |
| A4 | `checks/` không nằm trong CODEOWNERS: agent sửa hay xoá được chính check đang giữ R-2 mà không cần duyệt | R-2, SR-1 |
| A5 | "Agent khác" (SR-11, SR-12, SR-15) nhận ra bằng gì. Mọi commit đều mang một danh tính `quangman-agent` | SR-11, SR-12, SR-15 |
| A6 | Tên (thư mục, tệp) có thuộc quyền chủ dự án không. CQ-1 nói có, BP-1 không nhắc | BP-1, CQ-1, SR-5 |
| A7 | "Không khuyên" trong cột `Recommendation` có hợp lệ không; đánh đổi ghi ở đâu để máy kiểm R-3 | R-3, SR-4, C-5 |

## B. Agent sửa Specification (lỗi của agent viết)

Đã sửa ngày 11/12/2026: B1 ở AC-1, AC-3; B2 ở Argument R-8, SR-13, KL-11; B3 ở KL-10; B4 thêm câu định nghĩa cột Tình trạng; B5 ở SR-9; B6 ở SR-6; B7 định nghĩa mục được bảo vệ là chuẩn để so CODEOWNERS.

| # | Điểm | Mã |
|---|---|---|
| B1 | AC-3 đòi bộ kiểm chạy không cần agent, nhưng SR-14, SR-15, SR-16 cần agent hoặc bộ não. AC-1 đòi chặn 100% kể cả lúc ghi, trái KL-4, KL-8. Ngưỡng do agent đề xuất, phải sửa qua PR | AC-1, AC-3 |
| B2 | Argument R-8 đọc K-10 rộng hơn K-10 nói (sách chỉ nói "đã biết"). SR-13 không nhắc anti-pattern | R-8, K-10, SR-13 |
| B3 | R-6 đòi mọi kiến thức công khai có nguồn, SR-16 chỉ bắt dòng tự ghi "tra" | R-6, SR-16 |
| B4 | Cột Tình trạng của Argument trộn "đúng về logic" với "đã thực hiện" (R-2 ghi chưa đạt vì chưa có check, R-4 thì ghi đạt dù cũng dựa SR-1) | Argument |
| B5 | SR-9: tiêu chí "K đã kiểm" chưa rõ (ô nào cũng có chữ) | SR-9 |
| B6 | SR-6 với C-22: "chưa truy về dòng nào" là đỏ hay chỉ đánh dấu (C-14 nói đánh dấu) | SR-6, C-14 |
| B7 | C-25 ghi ba nhóm tệp, CODEOWNERS thật có bốn (thêm theo C-26) | C-25, C-26 |

## C. Agent chọn ở Design (ô ②), không cần hỏi

Cơ chế trace (mức tệp hay dòng, khai ở đâu, tệp nào miễn); SR-4 "trỏ về" bằng gì; nơi ghi kết quả kiểm lại K (SR-10); "có fitness function" nghĩa là gì (SR-12); phạm vi tên và cách phân loại comment (SR-14); đơn vị module và cách phán "khớp" (SR-15); nơi chạy SR-16 (bộ não chỉ có trên máy chủ dự án); định dạng đầu vào SR-5; token để check đọc cấu hình bảo vệ nhánh (token bot nhận 404).

## D. Phạm vi đọc (kiểm sau, bằng `checks/cold_read_scope.py`)

Lần cold read này chạy trước khi có C-27. Đọc nhật ký của agent:
- Đọc ngoài phần được giao: `cat .gitignore`, `ls templates`, `grep` trong `templates/problem-space.md`; xem diff các commit cũ.
- Đọc cả `solution-space.md`, gồm phần Design, dù lời giao nói chỉ đọc phần Specification.
- Không đọc `vocabulary.md`, dù được giao.

Không đọc `drafts/`. Kết luận: lời dặn không giữ được phạm vi đọc, đúng như K-1. Lần cold read sau chạy trên các tệp đã tách và phải qua check phạm vi.
