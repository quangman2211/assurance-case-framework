# Bản nháp: định vị và lõi của framework

**Trạng thái: nháp, chưa chốt thiết kế.** Ghi lại phân tích ngày 11/12/2026 để chủ dự án chốt sau. Chỉ có tên là đã chốt. Khi chốt, phần nào giữ thì chuyển vào README hoặc các mẫu, rồi xoá khỏi tệp này.

## 1. Tên (đã chốt)

**Assurance Case Framework**, thư mục `assurance-case-framework`. Chủ dự án chốt ngày 11/12/2026.

Lý do chọn tên: bài toán của framework là để agent làm phần mềm mà chủ dự án không cần soát. Ngành gọi bài toán này là software assurance. Công cụ của ngành là assurance case, tức một chuỗi lập luận nối điều cần chứng minh với bằng chứng (Knight, *Fundamentals of Dependable Computing*, mục 12.4). Mỗi lát của framework làm ra đúng một assurance case.

Các tên đã cân nhắc, ghi lại để không phải tra lại:

| Tên | Nhấn vào | Lý do không chọn |
|---|---|---|
| software-assurance | Bài toán | Rộng; trong ngành hay gắn với bảo mật |
| satisfaction-argument | Lõi S, K ⊢ R | Hẹp, ít người biết |
| v-and-v | Hai phép kiểm | Chung chung, nghe như một quy trình test |
| problem-solution-space, wrspm, twin-peaks | Cấu trúc ba cột | Không nói framework giải bài toán gì; twin-peaks là tên mô hình riêng của Nuseibeh |
| spec-driven-development, specification-by-example, acceptance-test-driven | Cách làm với agent | Chỉ phủ một phần vòng đời |

Rủi ro chưa kiểm: có thể đã có công cụ hoặc bài báo trùng tên "Assurance Case Framework" (ngành an toàn có GSN, SACM). Cần tra trước khi công bố.

## 2. Framework là loại gì

Đã chốt (C-50), chuyển vào README mục Positioning and core.

## 3. Lõi

Đã chốt (C-51), chuyển vào README mục Positioning and core.

## 4. Chín bước điền vào ô nào

Hình bốn chủ đề (README) là bảng khi đã điền đủ. Hình vòng đời là thứ tự điền. Hai hình chung ba cột, khác hàng, giống cặp sơ đồ class và sơ đồ sequence.

| Bước | Ai | Điền ô nào |
|---|---|---|
| 1. Kể vấn đề | Chủ dự án | Nghiệp vụ × Problem space |
| 2. Viết problem space | Agent | Yêu cầu, Đặc tính KT, DDD × Problem space |
| 3. Xác nhận R, chốt rủi ro | Chủ dự án | Không điền; đánh dấu đã gật |
| 4. Viết Specification | Agent | Yêu cầu, Đặc tính KT, DDD × Specification |
| 5. Proof 1 | Máy | Không điền; đối chiếu Problem space với Specification |
| 6. Thử đoán | Agent mới | Không điền; sửa chỗ mơ hồ |
| 7. Viết phép kiểm | Agent | Gắn phép kiểm vào Đặc tính KT × Specification (đỏ) |
| 8. Thiết kế và code | Agent | Yêu cầu, Đặc tính KT, DDD × Design |
| 9. Proof 2 | Máy | Không điền; đối chiếu Specification với Design (xanh) |

## 5. Cách thiết kế có thể cắm vào

Liệt kê theo kiến thức sẵn có; riêng Problem Frames và ADD đã tra (xem dưới bảng).

| Cột | Cách thiết kế hợp |
|---|---|
| Problem space | DDD (subdomain), Event Storming, use case (Jacobson), Problem Frames (Michael Jackson) |
| Specification | Design by Contract (Meyer), quality attribute scenario của Attribute-Driven Design (SEI) |
| Design | DDD (bounded context, aggregate), OOAD, functional domain modeling, information hiding (Parnas), hexagonal hoặc clean architecture |

Đã tra trong bộ não (12/12/2026; mỗi câu trích đã qua `kiem_doan`, khớp từng chữ):

- **Problem Frames.** Kho không có sách gốc của Jackson (2001); chỉ có nguồn thứ cấp. Graham tóm Jackson: "He defines a problem frame as a structure consisting of principal parts and a solution task." (`isbn-9780470775639` mục 67, đoạn 1). Graham cũng nhận xét problem frame "describe not a solution but a suitable approach to finding a solution" (cùng sách, mục 69, đoạn 2). Hợp với cột Problem space: miền, hiện tượng chung giữa các miền, và yêu cầu, giống bảng PH và K của mẫu. Muốn đưa vào mẫu như nguồn chính thì cần sách gốc (tải về phải xin phép).
- **ADD.** Bass và cộng sự: "In architectural design, we turn decisions about architectural drivers into structures" (`isbn-9780136885979` mục 266, đoạn 1). Cùng mục: driver gồm ASR, chức năng, ràng buộc, mối quan tâm kiến trúc và mục đích thiết kế; ADD chạy theo vòng (round) gồm các bước 1–7, bước 2–7 lặp. Hợp với cột Design: architecture characteristics và decisions của mẫu là driver và quyết định của ADD.

Đưa hai cách này vào mẫu hay không vẫn chờ chủ dự án chốt mục 2 và 3.

## 6. Việc còn mở

| Việc | Ai |
|---|---|
| Đổi mẫu và thêm check theo mục 7.5 | Agent |
| Dựng bộ não hồ sơ và nạp hồ sơ bối cảnh (C-53, C-64) | Agent, ở repo bộ não |
| Đưa Problem Frames, ADD vào mẫu (đã tra, mục 5) | Chủ dự án |
| Chốt các điểm ở mục 7.7 (ô ④, hồ sơ bối cảnh, hook) | Chủ dự án |
| Nếu chốt mục 7: thêm ba mẫu mới, cột Ô và Nguồn cho bảng K, các phép kiểm mới | Agent |

## 7. Ghép mô hình 4 ô và bộ não

Đã chốt (C-52 tới C-54). Mục 7.1 tới 7.4 chuyển vào README mục Choices: four quadrants. Bốn điểm của mục 7.7: ô ④ theo C-34; nạp hồ sơ vào bộ não (C-53); công khai khi bộ não có nguồn (C-54); hook lúc ghi chỉ cảnh báo, không chặn (C-29). Còn lại dưới đây là việc agent làm.

### 7.5 Framework đổi những gì

![Vòng đời khi ghép mô hình 4 ô và bộ não](../figures/lifecycle-four-quadrants.svg)

**Vòng đời:**
- ~~Thêm cổng 4 ô ở các bước 1, 2, 4, 6, 8~~: xong, README mục Lifecycle.
- ~~Thêm bước 2b; đổi bước 3 thành "R lấy từ lựa chọn chủ dự án đã viết"~~: không làm. Chủ dự án giữ bước 3 duyệt R, không thêm 2b (C-60).

**Mẫu tài liệu:**

| Mẫu | Thay đổi |
|---|---|
| ~~`templates/problem-space.md`, bảng K~~ | Xong: cột Quadrant, Evidence, Verified by (PR #21) |
| ~~`templates/ban-do-khoang-trong.md` (mới)~~ | Không cần tệp mới: bảng Unknowns có cột Quadrant, Why this quadrant, Answered by (PR #21, SR-20) |
| ~~`templates/ho-so-boi-canh.md` (mới)~~ | Không cần tệp mới: sự thật riêng là K ô ③ trong bảng K, có người nói và ngày (SR-19, C-63) |
| ~~`templates/lua-chon-cua-toi.md` (mới)~~ | Không cần tệp mới: `choices.md` là chỗ ghi lựa chọn; C-60 giữ bước 3 duyệt R |
| ~~`templates/solution-space.md`, ADR~~ | Xong: cột Sources for options |

**Phép kiểm mới trong `checks/`:**
- ~~K ô ① có nguồn; K ô ③ có người nói và ngày~~: xong, SR-19. Còn: `kiem_doan` không chạy được ở CI (cần bộ não); K ô ③ không có hạn (C-59), nên không có check quá hạn.
- ~~Mỗi R và BP có gốc trỏ vào "Lựa chọn của tôi"~~: không làm. C-60 giữ bước 3, R có gốc là chủ dự án duyệt kèm ngày.
- ~~Bản đồ khoảng trống~~: xong, SR-20 (bảng Unknowns có ô, lý do, người trả lời đúng ô).
- ~~SR đổi mà không có lựa chọn~~: xong, SR-21 (báo, không chặn).
- ~~Code và test không truy về R còn hiệu lực thì đỏ~~: đã có, SR-7.
- ~~Hook chặn agent ghi vào tệp lựa chọn~~: đã có dạng khác. `choices.md` khoá bằng CODEOWNERS (máy giữ ở merge); hook SR-3 chỉ cảnh báo lúc ghi (C-29, C-48).

**Chỗ chủ dự án chạm vào** (theo C-60): kể ở bước 1, trả lời ô ③ một lần và ô ④, duyệt R ở bước 3.

### 7.6 Chỗ hở của mô hình 4 ô

1. Nguồn công khai có thể cho phép nhiều cách làm. Khi đó áp dụng cách nào là việc của ô ④; phép thử nhanh nên hỏi thêm câu này.
2. Kiến thức công khai có thể sai hoặc cũ: ô ① cần ngày tra và nguồn chính thức.
3. Ô ③ không phải cung cấp một lần là xong: mỗi dòng cần ngày, và khi gặp bất ngờ thì hỏi lại.
4. Hiện tượng 2 và 3 cần truy vết của framework, phân loại không tự giải được.
5. Decision fatigue đang bị tranh cãi (các thí nghiệm ego depletion không lặp lại được; điều này viết từ trí nhớ, chưa tra). Lập luận vẫn đứng được chỉ với automation bias.

## Nguồn đã đọc hôm nay

| Nội dung | Địa chỉ trong bộ não |
|---|---|
| DDD là development philosophy; "DDD is a framework" là hiểu lầm | `isbn-9781118714706` mục 35–37 |
| Assurance case, safety case: claim, argument, evidence | `isbn-9781439862551` mục 226, 229; `isbn-9780128038383` mục 125, 133 |
| Ba mức yêu cầu của Sommerville | `isbn-9781000593815` mục 23 |
| SDD, ba kiểu của Böckeler, Kiro, Spec Kit | `oreilly-0642572344306` mục 20–23 (mới đọc đoạn trích) |
| Spec framework, GSD Core | `isbn-9781809202611` mục 102, 553 (mới đọc đoạn trích) |
| Mô hình 4 ô | Tài liệu của chủ dự án, Desktop, 11/12/2026 |
