# Cold read lần 5: lát SL-2 (12/12/2026)

Một agent mới, chỉ đọc README, hai tệp problem space, `specification.md`, CODEOWNERS và `branch-protection.json`, xét SR-29 tới SR-32. Có 12 điểm.

| # | Điểm | Tình trạng |
|---|---|---|
| 1 | Người lạ để agent chạy bằng tài khoản của chính họ thì cổng vô hiệu (K-2) | hỏi chủ dự án: C-83 (hướng dẫn, ghi KL-24) |
| 2 | Người lạ chưa chạy lệnh bật bảo vệ; repo private gói miễn phí không bật được (K-8) | ghi KL-24 |
| 3 | R-7 hứa gỡ cả KL-22, nhưng SL-2 không có Proof 2 trên repo người lạ | sửa dòng R-7: chỉ gỡ phần cổng của KL-22 |
| 4 | SL-2 nhận R-2 mà không SR nào truy R-2 | sửa: SR-30, SR-31 truy R-2; dòng R-2 thêm hai SR |
| 5 | `acf.toml` không được khoá, agent nới được bộ giữ | sửa: SR-30 khoá `acf.toml` và `.github/` |
| 6 | Tên công khai mới: `acf.toml`, `action.yml`, `guard install` | đã chốt ở C-70, C-74; `action.yml` do GitHub bắt buộc (K-16); khoá trong `acf.toml` là quy ước, ô ②, ghim bằng check |
| 7 | Phần cổng không kiểm được trong CI miễn phí | sửa SR-30 (liệt kê trường); ghi KL-25 |
| 8 | "Đỏ thật", mục được bảo vệ, SR-17 chưa rõ | sửa SR-29, SR-31: theo SR-1, theo `owner_files`, thêm SR-17 |
| 9 | Mặc định, SR-7, SR-12, SR-14 chưa xác định | sửa SR-29; SR-14 chỉ xét Rust đã có ở KL-20 |
| 10 | Mã thoát chưa nhất quán | sửa: 0 xanh, 1 đỏ hay đã có, 2 lỗi đầu vào |
| 11 | "Tệp đã có" là tệp nào | sửa SR-30: ba chỗ đặt CODEOWNERS, tên workflow |
| 12 | Nền tảng, cách kiểm, khớp phiên bản | hỏi chủ dự án: C-82 (ba nền tảng); sửa SR-31, SR-32 khớp số tag |
| phụ | Specification nêu tên công cụ | sửa câu mở đầu: ngoại lệ từ SL-1 |
