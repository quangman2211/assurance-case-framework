# Cold read lần 4: lát SL-1 (12/12/2026)

Một agent mới, chỉ đọc README, hai tệp problem space, `specification.md` và hai mẫu, xét SR-25 tới SR-27, R-7, K-15, KL-1, KL-21. Có 11 điểm; mỗi điểm có tình trạng theo README bước 6.

| # | Điểm | Tình trạng |
|---|---|---|
| 1 | Hồ sơ chép nguyên mẫu có dòng giữ chỗ, nên SR-27 "xanh, 0 R" mơ hồ | sửa: SR-26 nói bảng sinh ra không có dòng giữ chỗ |
| 2 | SL-1 không đóng được vì R-7 còn phần ngoài vòng đầu | sửa: Argument R-7 ghi trước tình trạng khi xong ("đạt trong vòng đầu, với giới hạn…"), như R-6 |
| 3 | Ba SR chưa đủ suy ra "áp dụng được" | ghi KL-22 (cổng merge, Proof 2 tới ở SL-2 trở đi, theo C-74) |
| 4 | Check của SR-25 cài từ `master` thì tự khoá | sửa: SR-25 nêu "địa chỉ repo và tên gói"; D-21 ghi cách cài; check ở bước 7 không cài từ `master` |
| 5 | SR-26 không nói tên tệp bên trong thư mục; không có mẫu `choices.md` | sửa: theo README mục Project layout (tên đã có); nội dung `choices.md` suy từ cột SR-6 đòi, viết ở bước 8 |
| 6 | "Cùng luật như `checks proof1`" mơ hồ, nhắc tên lệnh | sửa: SR-27 liệt kê mã SR; luật cần cấu hình repo ghi KL-23 |
| 7 | K-15 ghi "tra; đo" khi chưa đo, SR-9 không bắt "chưa đo" | sửa: K-15 bỏ "đo", ghi "chưa kiểm" phần `--git` nên SR-9 bắt được (chỉ báo, vì có trong Unknowns) |
| 8 | KL-1 sau C-73 lệch với R-6: người lạ không có reference corpus | sửa câu KL-1; chấp nhận rủi ro ghi Unknowns ④ cho chủ dự án |
| 9 | Crate `acf` mới chạm tệp khoá | sửa: D-21, `acf` là tệp chạy trong crate có sẵn |
| 10 | SR-26 không rõ "dừng", thư mục rỗng, mã lỗi, "không tải" | sửa: không ghi gì, thư mục rỗng cũng tính, mã 1, mẫu nhúng lúc biên dịch |
| 11 | Dạng của `--version` và câu "0 R" | sửa: `acf <phiên bản>`, `no requirements yet` |
