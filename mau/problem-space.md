# Problem space: <tên dự án>

Chỉ mô tả thế giới, không mô tả phần mềm. Mọi câu ở đây là câu về môi trường: hoặc môi trường đang thế nào (indicative), hoặc khách muốn nó thành thế nào (optative). Thứ nào là lựa chọn của mình thì nằm ở solution space.

Mỗi dòng ghi ai nói và khi nào (BMM khuyên giữ dấu vết này cho Ends, Influencers, Assessments).

## 1. Ends

Thế giới muốn đạt tới, không kèm cách đạt. Thuật ngữ: OMG BMM 1.3, mục 8.2.

**Vision:** <hình ảnh dài hạn, có thể không đạt hẳn được>

| Mã | Goal | Ai nói, khi nào |
|---|---|---|
| G-1 | | |

Objective phải có hạn và đo được (BMM 8.2.5).

| Mã | Objective | Phục vụ Goal | Hạn | Tiêu chí đo | Mức khách đã gật | Hôm nay |
|---|---|---|---|---|---|---|
| O-1 | | G-… | | | | |

## 2. Influencers và Assessments

Thuật ngữ: OMG BMM 1.3, mục 7.3.5, 7.3.6, 8.5.

Influencer là thứ có thể làm thay đổi việc đạt Ends. Influencer luôn trung lập: chỉ ghi điều có thật, chưa phán tốt hay xấu. Câu nào suy thẳng ra được một quy tắc thì không phải Influencer mà là Business Policy (mục 3).

| Mã | Influencer (mô tả, không chỉ đặt tên) | Trong / ngoài | Loại (theo danh mục BMM) | Ai nhận ra, khi nào |
|---|---|---|---|---|
| IF-1 | | | | |

Danh mục BMM: ngoài gồm Competitor, Customer, Environment, Partner, Regulation, Supplier, Technology; trong gồm Assumption, Corporate Value, Habit, Infrastructure, Issue, Management Prerogative, Resource.

Assessment là phán đoán về tác động của Influencer lên Ends. Potential Impact là Risk hoặc Potential Reward.

| Mã | Đánh giá Influencer | Lên Ends nào | Phán đoán | Potential Impact | Ai đánh giá, khi nào |
|---|---|---|---|---|---|
| AS-1 | IF-… | G-…, O-… | | Risk / Reward | |

## 3. Business Policies

Quy định khách đặt, mình không được chọn khác. Thuật ngữ: OMG BMM (Directive, Business Policy).

| Mã | Business Policy | Ai đặt, khi nào |
|---|---|---|
| BP-1 | | |

## 4. Domain knowledge

Môi trường hôm nay, khi chưa có phần mềm hoặc bất kể phần mềm làm gì. Thuật ngữ: Zave và Jackson 1997, câu indicative ("assumptions", "domain knowledge").

**Ai làm:** <vai, số người>

**Quy trình hôm nay:** <các bước, ai làm, dữ liệu gì đi qua>

**Ghi gì vào bảng K.** Quy luật của môi trường mà chuỗi S, K ⊢ R cần tới: điều luôn đúng, kể cả hành vi của người và của agent hay hệ thống khác. Viết dạng "luôn …" hoặc "khi … thì …". Zave và Jackson (mục 5) dùng đúng loại này: "assumptions about human behavior", như người bấm gọi thang thì đứng chờ tới khi thang tới.

**Không ghi vào bảng K:**
- Chuyện đã xảy ra ("ngày 02/12 agent ghi sai một câu"). Đó là bằng chứng: ghi ở Motivating scenarios (mục 7), rồi chỉ về từ cột Bằng chứng.
- Con số hiện trạng ("hôm nay có 71.015 tệp"). Ghi kèm ngày ở Quy trình hôm nay; chỉ thành K khi chuỗi chứng minh cần, dưới dạng quy luật ("số tệp lớn hơn sức đọc của một phiên agent").
- Quy luật chuỗi chứng minh cần nhưng đang sai. Không ghi như thể đúng. Ghi vào Chưa biết (mục 11): hoặc thu hẹp R, hoặc thêm một máy khác làm cho nó đúng. Chủ dự án chọn.

| Mã | Quy luật của môi trường | Bằng chứng | Đã kiểm là đúng bởi, khi nào | Dùng cho R |
|---|---|---|---|---|
| K-1 | Khi … thì … | MS-…, đo, tra | | R-… |

Một K không dùng cho R nào thì máy báo vàng: có thể là lịch sử ghi nhầm chỗ.

## 5. Phenomena

Những hành động và trạng thái của môi trường liên quan tới bài toán, xếp theo ai điều khiển và phần mềm có thấy không. Thuật ngữ: Zave và Jackson 1997, mục 4.

| Mã | Hiện tượng | Loại |
|---|---|---|
| PH-1 | | môi trường điều khiển, phần mềm không thấy / môi trường điều khiển, phần mềm thấy / phần mềm điều khiển |

Tài khoản, quyền, nguồn dữ liệu, việc tay của chủ dự án đều là hiện tượng: ghi ở đây, kèm cái cần từ chủ dự án.

| Hiện tượng | Cần gì từ chủ dự án | Đã có chưa |
|---|---|---|
| PH-… | | |

## 6. Requirements

Môi trường mà khách muốn khi đã có phần mềm. Nói bằng hiện tượng ở mục 5, không nói phần mềm làm thế nào. Thuật ngữ: Zave và Jackson 1997, câu optative.

| Mã | Khi có phần mềm thì | Khách đã xác nhận, khi nào |
|---|---|---|
| R-1 | | |

## 7. Motivating scenarios và competency questions

Thuật ngữ: Grüninger và Fox 1995, mục 2, 3.

Motivating scenario là chuyện có thật khách gặp, kèm lời giải khách mong.

| Mã | Chuyện thật (ngày, nguồn) | Lời giải khách mong |
|---|---|---|
| MS-1 | | |

Competency question là câu phần mềm phải trả lời được, rút ra từ scenario. Nên xếp tầng: câu tầng trên dùng kết quả của câu tầng dưới, không chỉ toàn câu tra đơn giản.

| Mã | Từ scenario | Câu hỏi | Đầu vào | Kết quả đúng | Tầng | Ai xác nhận |
|---|---|---|---|---|---|---|
| CQ-1 | MS-… | | | | 1 | |

## 8. Scope

- **In scope:**
- **Out of scope:**

## 9. Glossary

Mỗi thuật ngữ cơ bản phải có một designation: lời giải thích bằng chữ thường, rõ, gắn vào thứ có thật trong môi trường (Zave và Jackson 1997, mục 2). Các trường theo SKOS.

| Nhãn chính (prefLabel) | Tên khác (altLabel) | Designation (definition) | Ví dụ (example) | Nguồn |
|---|---|---|---|---|
| | | | | lời khách / chuẩn / đặt mới |

## 10. Subdomains

Chia miền bài toán thành miền con và xếp loại. Đây vẫn là phân tích bài toán, chưa phải lời giải. Thuật ngữ: DDD (problem space).

| Mã | Miền con | Loại (core, supporting, generic) | Vì sao xếp loại này | Nguồn |
|---|---|---|---|---|
| SD-1 | | | | |

## 11. Chưa biết

Điều khách chưa nói. Mỗi dòng ghi ai sẽ trả lời.
