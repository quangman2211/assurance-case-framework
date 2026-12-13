# Cold read lần 7: lát SL-2c (13/12/2026)

Một agent mới chỉ đọc README, hai tệp problem space, `specification.md`, `choices.md` (C-65, C-71, C-75, C-77, C-89, C-90) và code hiện có (`method.rs`, `config.rs`, `corpus.rs`, `sources.rs`), rồi xét SR-38 tới SR-41. Có 38 điểm. Sáu điểm thuộc ô ④: bốn điểm chủ dự án trả lời 13/12/2026 (C-91 tới C-94), hai điểm chốt trước cổng 3 (Unknowns).

| # | Điểm | Cách xử lý |
|---|---|---|
| 1 tới 8 | `search`: khớp, xếp hạng, trích 50 từ, không có từ; số mục, đoạn lạ; câu của `verify` là mấy tham số, câu rỗng; stdout hay stderr, giữ xuống dòng | sửa SR-38: chuỗi con không phân biệt hoa thường; xếp theo số từ khớp, số lần, địa chỉ; 50 từ đầu kèm ` …`; không có từ, số lạ, thừa tham số thì mã 2; câu một tham số, rỗng là `no match`; `read` in dòng như trong tệp |
| 7 | Chuẩn hoá Unicode | ô ④, để trước cổng 3 (Unknowns) |
| 9 | SR-38 gộp khoảng trắng, SR-23 so đúng ký tự | ghi rõ trong SR-38: cố ý, vì chữ chuyển từ sách |
| 10 tới 16 | CRLF, BOM, dòng trống; tiêu đề trong khối code, setext; mục 0, đoạn 0; hai tệp cùng mã; tên tệp lạ, không UTF-8, thư mục con; kho rỗng; đường dẫn kho | sửa SR-39: tiêu đề kiểu CommonMark ngoài khối code; cùng mã thì mã 2; mã chỉ gồm `A-Za-z0-9._-`; "có nguồn" khi có ít nhất một tài liệu; đường dẫn tương đối, không `..` |
| 17, 18 | `source_command` là chuỗi hay mảng, qua shell không; mã 2 trùng; signal | sửa SR-40: mảng, không qua shell, kiểm cách dùng trước, dừng không mã thì mã 2 |
| 19, 21, 22, 23 | SR-41 đọc kết quả thế nào, duyệt tệp nào, miễn bằng mã nào, chương trình hỏng | sửa SR-41: theo chữ trên stdout; cùng cách duyệt của SR-29 trừ kho; miễn bằng mã tài liệu hay mã dòng; lỗi thì mã 2, giới hạn 10 giây |
| 20 | Mẫu câu trích mơ hồ, nhiều địa chỉ | sửa SR-41: ngoặc thẳng hay cong, mã trong `` ` `` được, nhiều địa chỉ cách `; `; dạng khác không xét (KL-36) |
| 24 | SR-41 chặn trái C-30, C-40 | chủ dự án: C-92, chỉ chặn với kho trong repo; sửa SR-1 |
| 25 | SR-16 không nhận mã của kho cục bộ | sửa SR-16: nhận `<mã> section N paragraph M` khi mã có trong kho |
| 26, 27 | Sách trong kho bị SR-7, SR-13, SR-16, SR-23 xét; SR-41 chưa vào danh sách luật | sửa SR-29: loại thư mục kho khỏi luật duyệt tệp, chạy SR-41, SR-42 |
| 28 | SR-17, SR-37 với thư mục kho | không đổi: thư mục kho là tên ở gốc như mọi tên khác; bộ tên `reference` không đụng `sources.md` (C-94) |
| 29 | `acf ref` có tra hồ sơ dự án không | ghi ở đầu mục: không, hồ sơ vẫn ở CLI `checks` (SR-22) |
| 30 | Địa chỉ của gói DDD không cùng hệ với kho cục bộ | thêm KL-34 |
| 31 | R-6 với người lạ thiếu tiền đề | thêm Unknowns ③: người lạ có tài liệu dạng chữ được phép dùng |
| 32 | Câu không có dấu thì lọt | thêm KL-36 |
| 33 | Agent sửa sách cho khớp | chủ dự án: C-93, khoá kho, mở có hạn; thêm SR-42, KL-35 |
| 34 | `source_command` của PR chạy ở CI trước khi duyệt | sửa SR-41: với `--base`, chỉ chạy khi trùng nhánh đích |
| 35 | Gói trả phí không được trả toàn văn | ô ④, để trước cổng 3 (Unknowns) |
| 36 | Hình của giao kèo | chủ dự án: C-91, chỉ CLI |
| 37 | Tên công khai | chủ dự án: C-94, bộ `reference` |
| 38 | Cỡ kho, tốc độ | thêm KL-37 |
