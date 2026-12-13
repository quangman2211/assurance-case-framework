# Cold read lần 6: lát SL-2b (13/12/2026)

Một agent mới chỉ đọc README, hai tệp problem space, `specification.md`, `choices.md` (C-71, C-74, C-85) và mục 10 của mẫu problem space, rồi xét SR-34 tới SR-37. Có 15 điểm. Bốn điểm thuộc ô ④, chủ dự án trả lời 13/12/2026.

| # | Điểm | Cách xử lý |
|---|---|---|
| 1 | SR-29 chưa có khoá `methods`: `init --method` xong thì `check` thoát mã 2 | sửa SR-29: thêm `methods`, `dossier` mặc định `"."` |
| 2 | SR-37 chặn ô Type trống, ép agent tự xếp loại (ô ④) | chủ dự án: C-86, chỉ báo |
| 3 | Luật tên mơ hồ, bắt nhầm khi code mang tên nghiệp vụ | chủ dự án: C-87, chỉ báo; định nghĩa gốc, từ, tên |
| 4 | "Truy về" chưa rõ; MS rộng hơn R-4 | sửa SR-37: cùng đồ thị SR-7, chỉ R hay Goal |
| 5 | `kiem_doan` khớp với gì khi gói không chép câu | sửa SR-36: địa chỉ phải nằm trong K đã `kiem_doan`; thêm KL-30 |
| 6 | K-18 không đỡ hết các bước; bước xếp loại để agent tự quyết | thêm K-19, K-20; bước xếp loại thành đề xuất, chủ dự án chốt |
| 7 | Lời dặn chưa rõ dạng, chỗ, câu chữ | sửa SR-34: nguyên văn tiếng Anh, dòng ngay trên tiêu đề bảng |
| 8 | Thứ tự kiểm, `acf.toml` đã có, nhiều gói | sửa SR-34: kiểm tên gói trước; `acf.toml` vào danh sách tên; một gói |
| 9 | `method add`: biên; ai được bật gói | sửa SR-35; chủ dự án: C-88, `methods` đổi thì cần `Choice:` |
| 10 | Định dạng `acf method` | sửa SR-35: một dòng mỗi bước, tiếng Anh, mã 0 |
| 11 | Đọc cột thế nào, ô giữ chỗ, nhóm đỏ | sửa SR-37: theo tên trước ngoặc; `…`, `-` là trống; nhóm Proof 1 |
| 12 | Tên công khai mới | chủ dự án: C-89; thêm use case, entity, method pack vào `vocabulary.md` |
| 13 | Argument R-3, R-6 | SR-34, SR-35 thành phụ; R-6 dẫn K-18 tới K-20, KL-28 tới KL-30 |
| 14 | Repo này có bật gói không | ghi ở SR-37: chưa bật (C-88) |
| 15 | Cột Phenomena | sửa SR-34, SR-35 thành PH-12, PH-3, PH-8; SR-36 thêm PH-8 |
