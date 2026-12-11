# Problem space: <tên dự án>

Chỉ mô tả thế giới, không mô tả phần mềm. Mọi câu ở đây là câu về môi trường: hoặc môi trường đang thế nào (indicative), hoặc khách muốn nó thành thế nào (optative). Thứ nào là lựa chọn của mình thì nằm ở solution space.

Mỗi dòng ghi ai nói và khi nào (BMM khuyên giữ dấu vết này cho Ends, Influencers, Assessments).

## 1. Ends

Thế giới muốn đạt tới, không kèm cách đạt. Thuật ngữ: OMG BMM 1.3, mục 8.2.

**Vision:** <hình ảnh dài hạn, có thể không đạt hẳn được>

| ID | Goal | Attributed to, date |
|---|---|---|
| G-1 | | |

Objective phải có hạn và đo được (BMM 8.2.5).

| ID | Objective | Goal | Deadline | Measure | Target | Baseline |
|---|---|---|---|---|---|---|
| O-1 | | G-… | | | | |

## 2. Influencers and Assessments

Thuật ngữ: OMG BMM 1.3, mục 7.3.5, 7.3.6, 8.5.

Influencer là thứ có thể làm thay đổi việc đạt Ends. Influencer luôn trung lập: chỉ ghi điều có thật, chưa phán tốt hay xấu. Câu nào suy thẳng ra được một quy tắc thì không phải Influencer mà là Business Policy (mục 3).

| ID | Influencer (mô tả, không chỉ đặt tên) | Internal / External | Category (BMM) | Attributed to, date |
|---|---|---|---|---|
| IF-1 | | | | |

Danh mục BMM: ngoài gồm Competitor, Customer, Environment, Partner, Regulation, Supplier, Technology; trong gồm Assumption, Corporate Value, Habit, Infrastructure, Issue, Management Prerogative, Resource.

Assessment là phán đoán về tác động của Influencer lên Ends. Potential Impact là Risk hoặc Potential Reward.

| ID | Influencer | Affects Ends | Judgment | Potential Impact | Attributed to, date |
|---|---|---|---|---|---|
| AS-1 | IF-… | G-…, O-… | | Risk / Reward | |

## 3. Business Policies

Quy định khách đặt, mình không được chọn khác. Thuật ngữ: OMG BMM (Directive, Business Policy).

| ID | Business Policy | Attributed to, date |
|---|---|---|
| BP-1 | | |

## 4. Domain knowledge

Môi trường hôm nay, khi chưa có phần mềm hoặc bất kể phần mềm làm gì. Thuật ngữ: Zave và Jackson 1997, câu indicative ("assumptions", "domain knowledge").

**Actors:** <vai, số người>

**As-is process:** <các bước, ai làm, dữ liệu gì đi qua>

**Ghi gì vào bảng K.** Quy luật của môi trường mà chuỗi S, K ⊢ R cần tới: điều luôn đúng, kể cả hành vi của người và của agent hay hệ thống khác. Viết dạng "luôn …" hoặc "khi … thì …". Zave và Jackson (mục 5) dùng đúng loại này: "assumptions about human behavior", như người bấm gọi thang thì đứng chờ tới khi thang tới.

**Không ghi vào bảng K:**
- Chuyện đã xảy ra ("ngày 02/12 agent ghi sai một câu"). Đó là bằng chứng: ghi ở Motivating scenarios (mục 7), rồi chỉ về từ cột Bằng chứng.
- Con số hiện trạng ("hôm nay có 71.015 tệp"). Ghi kèm ngày ở Quy trình hôm nay; chỉ thành K khi chuỗi chứng minh cần, dưới dạng quy luật ("số tệp lớn hơn sức đọc của một phiên agent").
- Quy luật chuỗi chứng minh cần nhưng đang sai. Không ghi như thể đúng. Ghi vào Unknowns (mục 11): hoặc thu hẹp R, hoặc thêm một máy khác làm cho nó đúng. Chủ dự án chọn.

| ID | Domain knowledge | Quadrant | Evidence | Verified by, date | Used by R | Re-verification |
|---|---|---|---|---|---|---|
| K-1 | Khi … thì … | ① | MS-…; đo; tra kèm địa chỉ đoạn trong bộ não | | R-… | theo dõi khi chạy thật / kiểm lại khi … đổi |
| K-2 | Khi … thì … | ③ | chủ dự án nói, ngày … | chủ dự án, ngày … | R-… | hỏi lại khi … đổi |

Cột Quadrant (README mục Choices: four quadrants, C-52): ① là sự thật công khai, Evidence phải có địa chỉ đoạn đã qua `kiem_doan` hoặc một phép đo; ③ là sự thật riêng, Evidence là "chủ dự án nói" kèm ngày. Bộ não không có nguồn cho một điều thì nó là riêng (C-54).

Một K không dùng cho R nào thì máy báo vàng: có thể là lịch sử ghi nhầm chỗ.

Thế giới đổi thì K có thể hết đúng. Cột Re-verification ghi cách và lúc kiểm lại: K đo được thì theo dõi khi chạy thật; K tra từ nguồn thì kiểm lại khi thứ nó nói tới đổi (phiên bản agent, công cụ, quy trình). K kiểm lại mà sai thì Proof 1 đỏ: ghi vào Unknowns, hỏi chủ dự án (DEOS, `isbn-9781498736282` mục 30).

## 5. Phenomena

Những hành động và trạng thái của môi trường liên quan tới bài toán, xếp theo ai điều khiển và phần mềm có thấy không. Thuật ngữ: Zave và Jackson 1997, mục 4.

| ID | Phenomenon | Control |
|---|---|---|
| PH-1 | | environment-controlled, hidden / environment-controlled, shared / machine-controlled |

Tài khoản, quyền, nguồn dữ liệu, việc tay của chủ dự án đều là hiện tượng: ghi ở đây, kèm cái cần từ chủ dự án.

| Phenomenon | Needed from owner | Available |
|---|---|---|
| PH-… | | |

## 6. Requirements

Môi trường mà khách muốn khi đã có phần mềm. Nói bằng hiện tượng ở mục 5, không nói phần mềm làm thế nào. Thuật ngữ: Zave và Jackson 1997, câu optative.

| ID | Requirement | Confirmed by, date |
|---|---|---|
| R-1 | | |

## 7. Motivating scenarios and competency questions

Thuật ngữ: Grüninger và Fox 1995, mục 2, 3.

Motivating scenario là chuyện có thật khách gặp, kèm lời giải khách mong.

| ID | Scenario (date, source) | Expected solution |
|---|---|---|
| MS-1 | | |

Competency question là câu phần mềm phải trả lời được, rút ra từ scenario. Nên xếp tầng: câu tầng trên dùng kết quả của câu tầng dưới, không chỉ toàn câu tra đơn giản.

| ID | Scenario | Question | Input | Expected answer | Tier | Confirmed by |
|---|---|---|---|---|---|---|
| CQ-1 | MS-… | | | | 1 | |

## 8. Scope

- **In scope:**
- **Out of scope:**

## 9. Glossary

Mỗi thuật ngữ cơ bản phải có một designation: lời giải thích bằng chữ thường, rõ, gắn vào thứ có thật trong môi trường (Zave và Jackson 1997, mục 2). Các trường theo SKOS.

| prefLabel | altLabel | definition (designation) | example | Source |
|---|---|---|---|---|
| | | | | lời khách / chuẩn / đặt mới |

## 10. Subdomains

Chia miền bài toán thành miền con và xếp loại. Đây vẫn là phân tích bài toán, chưa phải lời giải. Thuật ngữ: DDD (problem space).

| ID | Subdomain | Type (core, supporting, generic) | Rationale | Source |
|---|---|---|---|---|
| SD-1 | | | | |

## 11. Unknowns

Điều khách chưa nói. Mỗi dòng ghi ai sẽ trả lời. Đây cũng là bản đồ khoảng trống của mô hình 4 ô: mỗi dòng ghi thuộc ô nào và vì sao.

| Unknown (TBD/TBR) | Quadrant | Why this quadrant | Answered by |
|---|---|---|---|
| … | ④ | chạm R-…, BP-…, rủi ro, ngân sách, kế hoạch, gu; hoặc làm đổi Specification | chủ dự án |
| … | ③ | bộ não không có nguồn; chỉ chủ dự án biết | chủ dự án |
| … | ① | bộ não có nguồn, chưa tra | agent |

Dòng ô ④ không có cột đáp án hay lời khuyên: phương án và lời khuyên ghi ở `choices.md` khi hỏi (C-34).
