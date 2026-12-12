# Vocabulary

Bảng thuật ngữ của framework. Mọi tiêu đề mục, tên cột, tên tệp và từ khoá trong framework dùng **prefLabel** ở đây. Câu chữ nội dung viết bằng tiếng của người dùng; `altLabel` ghi tên theo tiếng đó. Dùng thuật ngữ chuẩn để người ngoài đọc hiểu được framework (G-2); quy tắc chọn tên theo C-12.

## Quy tắc chọn thuật ngữ

1. **schema.org trước.** Có kiểu (type) hay thuộc tính (property) đúng nghĩa thì dùng, ghi ở cột `schema.org`.
2. **Không có thì lấy chuẩn của ngành**, theo thứ tự: OMG BMM, GSN và assurance case, Zave và Jackson, Grüninger và Fox, INCOSE, DDD, ADR, SKOS, PROV-O.
3. **Không bộ nào có thì đặt mới.** Ghi "coined" ở cột Nguồn.
4. schema.org có từ trùng chữ mà khác nghĩa thì ghi rõ "≠", không dùng. Ví dụ `schema:Claim` là một khẳng định sự thật đã được công bố, không phải điều cần chứng minh.
5. Mỗi thuật ngữ có đủ các trường SKOS: `prefLabel`, `altLabel`, `definition`, nguồn. Ví dụ (`example`) ghi ở mẫu.

Tên mã (G, R, K…) giữ nguyên trong mọi ngôn ngữ.

## Assurance case

| prefLabel | Mã | schema.org | altLabel (vi) | definition | Nguồn |
|---|---|---|---|---|---|
| assurance case | | không có | hồ sơ đảm bảo | Chuỗi lập luận nối điều cần chứng minh với bằng chứng, đủ để tin hệ thống làm đúng dự định | Knight, `isbn-9781439862551` mục 226, 229 |
| claim | | ≠ `schema:Claim` | điều cần chứng minh | Điều assurance case phải chứng minh. Ở framework: một R | Knight, như trên; GSN gọi là Goal |
| argument | | không có | lập luận | Cách suy ra claim từ các claim con và bằng chứng. Ở framework: bảng S, K ⊢ R | Knight, như trên; GSN gọi là Strategy |
| evidence | | không có | bằng chứng | Thứ chứng cho claim. Ở framework: phép kiểm chạy xanh | Knight, như trên; GSN gọi là Solution |
| confidence argument | | không có | lập luận về độ tin | Nhánh lập luận riêng, chứng rằng evidence đủ để tin claim. Ở framework: mutation score, cold read | Hawkins 2011, qua `isbn-9780133416169` mục 27 |
| assurance deficit | | không có | chỗ hở của bảo đảm | Chỗ không có evidence thuyết phục, khiến chưa tin trọn được lập luận | như trên |
| mutation testing | | không có | kiểm bằng đột biến | Cố tình cài lỗi nhỏ vào code; test không đỏ thì test yếu. Mutation score là tỉ lệ lỗi cài vào bị bắt | Aniche, `isbn-9781633439931` mục 98 |
| equivalent mutant | | không có | mutant tương đương | Mutant đổi code mà không đổi hành vi, nên không test nào giết được | `isbn-9780128151228` mục 112; Aniche, `isbn-9781633439931` mục 98 |
| re-verification | | không có | kiểm lại | Kiểm lại một K khi thế giới đổi, để assurance case còn hiệu lực | DEOS, `isbn-9781498736282` mục 30; tên là coined |
| testing in production | | không có | kiểm khi chạy thật | Kiểm qua ba giai đoạn deploy, release, post release | Sridharan, `isbn-9781492033431` mục 12 |
| vertical slice | | không có | lát | Một phần việc cắt dọc từ yêu cầu tới code, làm ra đúng một assurance case | *Being Agile*, `isbn-9780133375640` mục 115; *Agile Guide to Business Analysis*, `isbn-9780134191164` mục 96 |
| Proof 1 | | không có | chứng minh 1 | Kiểm S, K ⊢ R: lời hứa ở cửa cộng quy luật môi trường đủ để R đạt | coined; quan hệ "Env, Spec ⊨ Req" theo Jackson, `isbn-9780128019573` mục 40 |
| Proof 2 | | không có | chứng minh 2 | Kiểm code thoả S: các phép kiểm trong `checks/` chạy xanh | coined |
| check | | không có | phép kiểm | Một phép kiểm máy chạy được, cho kết quả đạt hay không | coined; tên thư mục `checks/` |

## Problem space

| prefLabel | Mã | schema.org | altLabel (vi) | definition | Nguồn |
|---|---|---|---|---|---|
| problem space | | không có | không gian bài toán | Thế giới cần gì, không nhắc tới phần mềm | Dorst và Cross 2001; Millett, `isbn-9781118714706` mục 27 |
| Ends | | không có | điều muốn đạt | Thế giới muốn đạt tới, không kèm cách đạt | OMG BMM 1.3 mục 8.2 |
| Vision | | không có | tầm nhìn | Hình ảnh dài hạn, có thể không đạt hẳn | BMM 8.2 |
| Goal | G | không có | mục tiêu | Trạng thái cần đạt, nói định tính | BMM 8.2 |
| Objective | O | không có | chỉ tiêu | Mục tiêu đo được, có hạn | BMM 8.2.5 |
| Influencer | IF | không có | yếu tố ảnh hưởng | Điều có thật có thể làm thay đổi việc đạt Ends; trung lập, chưa phán tốt xấu | BMM 7.3.5, 8.5 |
| Assessment | AS | không có | đánh giá | Phán đoán về tác động của một Influencer lên Ends | BMM 7.3.6 |
| Potential Impact | | không có | tác động | Risk hoặc Potential Reward của một Assessment | BMM |
| Business Policy | BP | không có | quy định | Quy định chủ dự án đặt; agent không được chọn khác | BMM (Directive) |
| domain knowledge | K | không có | quy luật môi trường | Điều luôn đúng về môi trường, kể cả hành vi người và agent (câu indicative) | Zave và Jackson 1997, `isbn-9781000593815` mục 45 |
| phenomenon | PH | không có | hiện tượng | Hành động hay trạng thái của môi trường, xếp theo ai điều khiển và phần mềm có thấy không | Zave và Jackson 1997 mục 4 |
| environment-controlled, hidden | | không có | môi trường điều khiển, phần mềm không thấy | Loại phenomenon | Zave và Jackson 1997 mục 4 |
| environment-controlled, shared | | không có | môi trường điều khiển, phần mềm thấy | Loại phenomenon | như trên |
| machine-controlled | | không có | phần mềm điều khiển | Loại phenomenon | như trên |
| requirement | R | không có | yêu cầu | Môi trường chủ dự án muốn khi đã có phần mềm (câu optative) | Zave và Jackson 1997 |
| designation | | ≈ `schema:description` | lời giải thích | Lời giải thích bằng chữ thường, gắn thuật ngữ vào thứ có thật | Zave và Jackson 1997 mục 2 |
| motivating scenario | MS | không có | chuyện thật | Chuyện có thật khách gặp, kèm lời giải khách mong | Grüninger và Fox 1995 |
| competency question | CQ | ≈ `schema:Question` | câu hỏi năng lực | Câu phần mềm phải trả lời được, rút ra từ scenario, có thể xếp tầng | Grüninger và Fox 1995 |
| as-is process | | không có | quy trình hôm nay | Các bước, ai làm, dữ liệu gì đi qua, khi chưa có phần mềm | Harmon, *Business Process Change 4th*, `isbn-9780128158487` mục 149 ("As-Is process diagram"), tra 12/12/2026 |
| actor | | `schema:Person`, `schema:Organization` | ai làm | Vai và số người trong quy trình | Larman, *Applying UML and Patterns 3rd*, `oreilly-0131489062` mục 120; Wiegers, `oreilly-0735622671` mục 92, tra 12/12/2026. Ở sách, actor gồm cả tổ chức, phần mềm, máy; framework dùng hẹp hơn |
| scope | | không có | phạm vi | In scope và out of scope | Grüninger và Fox; `oreilly-0642572308322` mục 58 |
| glossary | | `schema:DefinedTermSet` | bảng thuật ngữ | Tập thuật ngữ của khách | schema.org |
| term | | `schema:DefinedTerm` | thuật ngữ | Một mục trong glossary | schema.org; SKOS Concept |
| prefLabel | | `schema:name` | nhãn chính | Tên chính, tối đa một mỗi ngôn ngữ | SKOS |
| altLabel | | `schema:alternateName` | tên khác | Tên khác, từ đồng nghĩa | SKOS |
| definition | | `schema:description` | định nghĩa | Ở glossary chính là designation | SKOS |
| subdomain | SD | không có | miền con | Một phần của miền bài toán, xếp core, supporting hay generic | DDD |
| Unknowns | | không có | chưa biết | Điều chưa có giá trị hay chưa trả lời, đánh dấu TBD (To Be Determined) hoặc TBR (To Be Resolved), ghi ai trả lời | INCOSE, `isbn-9781394152742` mục 104 đoạn 65, mục 209 |

## Solution space

| prefLabel | Mã | schema.org | altLabel (vi) | definition | Nguồn |
|---|---|---|---|---|---|
| solution space | | không có | không gian lời giải | Điều mình chọn để đạt problem space. Gồm Specification và Design | Millett, như trên |
| Specification | S | không có | lời hứa ở cửa | Phần mềm nhận gì, trả gì; chỉ dùng hiện tượng phần mềm thấy | Zave và Jackson 1997 |
| system requirement | SR | không có | yêu cầu hệ thống | Một dòng của Specification | Sommerville, qua Laplante `isbn-9781000593815` mục 23 |
| known limitation | KL | không có | giới hạn đã biết | Điều lời giải không hứa, biết trước | coined |
| Design | | không có | thiết kế, bên trong máy | Cách làm bên trong máy | Sommerville (design specification) |
| architecture characteristic | AC | không có | đặc tính kiến trúc | Điều phần mềm phải có ngoài chức năng nghiệp vụ, có ngưỡng | *Fundamentals of Software Architecture 2nd*, `isbn-9781098175504` mục 37, 43 |
| fitness function | | không có | phép đo đặc tính | Phép kiểm cho biết thiết kế gần mục tiêu kiến trúc tới đâu | `isbn-9781492097532` mục 20; `isbn-9781098112226` mục 26 |
| bounded context | BC | không có | ngữ cảnh ràng buộc | Ranh giới trong đó một mô hình và ngôn ngữ chung có nghĩa nhất quán | DDD |
| ubiquitous language | | `schema:DefinedTermSet` | ngôn ngữ chung | Thuật ngữ trong một bounded context | DDD |
| decision | D | không có | quyết định | Một quyết định kiến trúc hay công nghệ, ghi các phương án | ADR |
| design constraint | CO | không có | ràng buộc thiết kế | Chỗ bắt buộc phải nói cách làm; kèm rationale | INCOSE `isbn-9781394152742` mục 104; Wiegers `oreilly-0735622671` mục 126 |
| rationale | | không có | vì sao, lý do | Câu nói vì sao một yêu cầu hay ràng buộc tồn tại | như trên |
| trace | | `schema:isBasedOn` | gốc | Dòng ở solution space chỉ về một dòng ở problem space | schema.org (`isBasedOn`) |

## Choices (mô hình 4 ô)

| prefLabel | Mã | schema.org | altLabel (vi) | definition | Nguồn |
|---|---|---|---|---|---|
| choice | C | `schema:ChooseAction` | lựa chọn | Một lần chủ dự án chọn giữa các phương án | schema.org |
| option | | `schema:actionOption` | phương án | Một phương án agent đưa ra | schema.org |
| recommendation | | `schema:Recommendation` | lời khuyên | Đề xuất của agent về phương án nên chọn; không phải lựa chọn | schema.org |
| choice type | | không có | loại | Goal, Business Policy, design constraint, hoặc suggestion | Wiegers, như trên |
| suggestion | | không có | gợi ý | Ý chủ dự án đưa ra mà agent được làm khác nếu có lý do | Wiegers, như trên |
| public fact | ① | không có | công khai, sự thật | Điều có nguồn kiểm được; agent tra rồi ghi thành K | coined, tài liệu "Mô hình 4 ô" của chủ dự án |
| public choice | ② | không có | công khai, lựa chọn | Điều agent tự quyết khi có nguồn; ghi vào Design hoặc ADR | coined, như trên |
| private fact | ③ | không có | riêng, sự thật | Điều chỉ chủ dự án biết; cung cấp một lần | coined, như trên; BMM gọi các loại nội bộ là internal Influencer |
| private choice | ④ | `schema:ChooseAction` | riêng, lựa chọn | Điều chỉ chủ dự án quyết; agent đưa phương án | coined, như trên |
| reference corpus | | không có | bộ não sách | Tập văn bản công khai (sách) agent tra nguyên văn để làm nguồn cho ô ① và ② | corpus: *Natural Language Annotation for Machine Learning*, `isbn-9781449332693` mục 12 ("a collection of machine-readable texts"), tra 12/12/2026; tên ghép coined (C-66) |
| project corpus | | không có | bộ não dự án | Hồ sơ của chủ dự án trong repo (ô ③ và ④), tra và kiểm trích bằng CLI `checks` (C-65) | như trên; tên ghép coined (C-66) |

## Người và thời điểm

| prefLabel | Mã | schema.org | altLabel (vi) | definition | Nguồn |
|---|---|---|---|---|---|
| owner | | `schema:Person` | chủ dự án | Người duy nhất được đổi Ends, R, BP, đặc tính kiến trúc và đánh đổi | coined; ≠ product owner (Scrum): product owner xếp ưu tiên backlog, không đặt mục tiêu (Robertson, *Mastering the Requirements Process 4th*, `isbn-9780137969647` mục 70, tra 12/12/2026) |
| agent | | `schema:agent` (thuộc tính); PROV-O `SoftwareAgent` | agent | Chương trình AI làm việc thay người | schema.org; PROV-O |
| user | | không có | người dùng | Người tải framework về dùng cho dự án của mình | Wiegers, *More About Software Requirements*, `oreilly-0735622671` mục 92 (user là stakeholder dùng hệ thống, trực tiếp hay gián tiếp), tra 12/12/2026 |
| attributed to | | `schema:agent`; PROV-O `wasAttributedTo` | ai nói | Ai nói hay ai đặt một dòng | PROV-O |
| date | | `schema:endTime`; PROV-O `generatedAtTime` | khi nào | Ngày một dòng được nói, chốt hay kiểm | schema.org; PROV-O |
| verified by | | không có | đã kiểm là đúng bởi | Ai kiểm một K là đúng, bằng cách nào, khi nào | Zave và Jackson 1997 |
| confirmed by | | không có | khách đã xác nhận | Chủ dự án xác nhận một R, khi nào | coined |

## Vòng đời

| Bước | prefLabel | altLabel (vi) |
|---|---|---|
| 1 | Tell | Chủ dự án kể vấn đề |
| 2 | Problem space | Agent viết problem space |
| 3 | Confirm | Chủ dự án xác nhận R |
| 4 | Specification | Agent viết lời hứa ở cửa |
| 5 | Proof 1 | Máy kiểm S, K ⊢ R |
| 6 | Cold read | Một agent mới thử đoán |
| 7 | Red checks | Viết phép kiểm, chạy đỏ |
| 8 | Design and code | Thiết kế và code |
| 9 | Proof 2 | Phép kiểm chạy xanh |

Tên các bước đều là coined, trừ "Specification". "Cold read" và "Red checks" chưa tra.

## Draft terms

Core, Frame, Pluggable chốt ngày 12/12/2026 (C-51), dùng trong README mục Positioning and core. Các dòng còn lại vẫn là thuật ngữ nháp.

| prefLabel | altLabel (vi) | definition | Nguồn |
|---|---|---|---|
| Core | lõi | Assurance case của mỗi vertical slice, cùng quy tắc chỉ owner được đổi claim | coined |
| Frame | khung | Phần giữ cho Core kiểm được: ba cột, trace một chiều, who edits what, lifecycle | coined |
| Pluggable | phần thay được | Phần thay được mà vẫn là framework này: DDD/ADD, SDD, BMM, SKOS, markdown, công cụ kiểm | coined |
| Plug-in point | ổ cắm | Chỗ cắm một cách thiết kế vào framework | coined |
| Business | nghiệp vụ | Hàng nghiệp vụ khách hàng trong hình bốn chủ đề | chưa tra |
