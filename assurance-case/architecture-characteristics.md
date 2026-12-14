# Architecture characteristics: Assurance Case Framework

Danh sách đặc tính kiến trúc chủ dự án đã chốt (C-26), ngày 11/12/2026. Thuộc BP-1: chỉ chủ dự án đổi danh sách và đánh đổi giữa các đặc tính; tệp nằm trong CODEOWNERS.

Cách chọn: giữ danh sách ngắn, chọn ba đặc tính ưu tiên nhất (*Fundamentals of Software Architecture*, 2nd ed., `isbn-9781098175504` mục 46). Cách đo: fitness function chạy ở CI; đặc tính chưa đo được thì ghi vào Unknowns và một agent khác soát (C-15).

Ngưỡng và fitness function dưới đây là đề xuất của agent, chủ dự án duyệt qua PR.

| ID | Architecture characteristic | Nghĩa với framework này | Threshold | Trace | Fitness function |
|---|---|---|---|---|---|
| AC-1 | Security | Mục được bảo vệ không bị đổi khi chủ dự án chưa duyệt | Mọi lần thử merge trái phép vào mục được bảo vệ đều bị chặn (100%). Lúc ghi chỉ cảnh báo (C-29), không tính vào ngưỡng | R-2; BP-1; SR-1, SR-2, SR-3 | `checks/` thử merge không có duyệt của chủ dự án; chờ bước 7 |
| AC-2 | Testability | Mọi lời hứa ở phần Specification kiểm được bằng máy | Mỗi SR có ít nhất một check; trên code mới hay vừa sửa không còn mutant sống chưa giải thích | R-1; C-18, C-20; SR-11 | `checks/` đếm SR thiếu check, chạy mutation testing; chờ bước 7 |
| AC-3 | Portability | Lõi không gắn với một loại agent | Các check tất định chạy được và cho cùng kết quả khi không có agent nào (ở CI); mã gắn với một agent chỉ nằm trong phần adapter. Check cần agent hay bộ não (SR-11 và SR-12 phần xác nhận của phiên khác, SR-14 phần comment, SR-15, SR-16 phần so trích dẫn) chạy qua adapter và không chặn merge (C-30, C-36, C-40) | G-4; C-3 | CI chạy bộ kiểm không qua agent; luật phụ thuộc cấm lõi gọi API riêng của agent; chờ bước 7 |

## Đánh đổi

Thứ tự ưu tiên khi hai đặc tính kéo ngược nhau: AC-1, rồi AC-2, rồi AC-3. Thứ tự này là đề xuất của agent theo mức ảnh hưởng tới R-1 và R-2; chủ dự án duyệt qua PR.

## Không chọn trong vòng đầu

| Đặc tính | Vì sao để sau |
|---|---|
| Simplicity | Gắn với G-2 và R-7, ngoài vòng đầu |
| Extensibility | Gắn với phần định vị (cắm cách thiết kế), chưa chốt |
| Reliability | SR-15 (cold read) vốn không tất định (KL-7); khó đặt ngưỡng |
