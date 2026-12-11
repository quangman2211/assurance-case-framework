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

Trong ngành, chữ "framework" có nhiều nghĩa:

| Loại | Là gì | Ví dụ |
|---|---|---|
| Philosophy, approach | Cách nghĩ, nguyên tắc; không có bước cố định | DDD (Millett gọi là "development philosophy" và xếp "DDD is a framework" vào hiểu lầm phổ biến) |
| Methodology, method | Các bước theo thứ tự, mỗi bước có sản phẩm | RUP; Grüninger và Fox |
| Framework quy trình | Khung gồm vai trò, sản phẩm, quy tắc | Scrum, TOGAF |
| Framework phần mềm | Thư viện code để cắm code vào | Spring, Axon |
| Pattern language | Tập mẫu giải pháp có tên | Tactical pattern của DDD |

SDD (spec-driven development) là một cách làm, cùng tầng với TDD. Các SDD framework là Spec Kit, Kiro, BMAD, GSD Core và `sdd-ops`. Böckeler chia SDD làm ba kiểu (theo *Enterprise Agentic Engineering*, chương 2):
- spec-first: spec dùng xong thì bỏ;
- spec-anchored: giữ cả spec lẫn code;
- spec-as-source: chỉ giữ spec, code sinh lại.

DDD và SDD đều là cách làm, nhưng nằm trên hai trục khác nhau, nên ghép được với nhau. Giống DDD đi cùng TDD.

![Framework nằm trên trục nào](../figures/three-axes.svg)

**Định vị đề xuất:** Assurance Case Framework là framework quy trình và bảo đảm, **không phải một cách thiết kế**.
- Nó quy định thứ tự làm, quyết định ghi ở đâu và kiểm bằng gì.
- Nó **chứa** SDD: thứ tự viết spec trước code nằm ở các bước 4 đến 9.
- Cách thiết kế (DDD, ADD…) cắm vào bên trong.
- Phần SDD và DDD đều không có: problem space đứng trước spec, và hai phép chứng minh thay cho người soát.

Có đúng một quy tắc mang tính thiết kế: tách Specification khỏi Design. Quy tắc này cùng tinh thần information hiding của Parnas, nhưng áp ở biên của cả hệ thống.

Câu giới thiệu đề xuất: *"Assurance Case Framework: framework quy trình và bảo đảm, để agent làm phần mềm mà chủ dự án không cần soát; dùng SDD cho thứ tự spec trước code, và cắm DDD hay cách thiết kế khác vào bên trong."*

## 3. Lõi

Lõi là phần bỏ đi thì không còn là framework này nữa.

![Lõi của Assurance Case Framework](../figures/core-rings.svg)

| Vòng | Gồm | Bỏ hoặc thay thì sao |
|---|---|---|
| Lõi | Assurance case của mỗi lát, kèm quy tắc chỉ chủ dự án được đổi claim | Không còn là framework này |
| Khung | Ba cột, mũi tên "vì sao" một chiều, bảng ai được sửa gì, vòng đời 9 bước | Lõi vẫn đúng về ý, nhưng máy không kiểm được: lại cần người soát |
| Phần thay được | DDD/ADD, SDD, thuật ngữ BMM và SKOS, định dạng markdown, công cụ chạy kiểm | Thay bằng thứ cùng loại, vẫn là framework này |

Ba phần của lõi, ví dụ bộ não:

| Phần | Là gì | Ví dụ | Ai lo |
|---|---|---|---|
| Claim | R chủ dự án đã xác nhận | R-1: không còn phải chép sách | Chủ dự án, một lần |
| Lập luận | S, K ⊢ R | SR-1 (câu tìm vào, đoạn kèm chỗ trích ra) + K (agent luôn tra trước) ⇒ R-1 | Agent viết, máy kiểm |
| Bằng chứng | Phép kiểm xanh trên code thật | 50 câu, đúng đoạn ≥ 80%, trích khớp từng chữ | Máy |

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
| Chốt định vị ở mục 2 và lõi ở mục 3 | Chủ dự án |
| R-2 của bộ não: thu hẹp, hay thêm hook ép agent gửi kiểm trích dẫn | Chủ dự án |
| Giữ tên hay không (kết quả tra ở `drafts/name-check.md`) | Chủ dự án |
| Đưa Problem Frames, ADD vào mẫu (đã tra, mục 5) | Chủ dự án |
| Điền solution space cho ví dụ bộ não | Agent |
| Chốt các điểm ở mục 7.7 (ô ④, hồ sơ bối cảnh, hook) | Chủ dự án |
| Nếu chốt mục 7: thêm ba mẫu mới, cột Ô và Nguồn cho bảng K, các phép kiểm mới | Agent |

## 7. Ghép mô hình 4 ô và bộ não (phân tích 11/12/2026, chưa chốt)

Nguồn ý tưởng: tài liệu "Mô hình 4 ô quyết định khi làm việc với agent" của chủ dự án (11/12/2026). Mô hình chia khoảng trống theo hai trục: công khai hay riêng, sự thật hay lựa chọn. Agent tự lo nửa công khai (① sự thật, ② lựa chọn). Chủ dự án cung cấp sự thật riêng một lần (③) và quyết lựa chọn riêng (④). Ở ô ④ agent không đề xuất đáp án.

### 7.1 Hai mô hình lo hai nửa của bài toán

| Nửa | Câu hỏi | Mô hình lo |
|---|---|---|
| Đầu vào | Mỗi điều phải đúng thì ai biết, ai quyết? | 4 ô: bảo vệ claim |
| Đầu ra | Quyết rồi thì ghi ở đâu, máy kiểm bằng gì? | Framework: chứng minh claim được đáp ứng |

- **Chỉ có framework:** máy chứng minh code thoả R, nhưng không chứng minh R đúng ý chủ dự án. Agent lấy cách làm phổ biến (①) lấp vào lựa chọn riêng (④), ghi thành BP trông hợp lý, chủ dự án gật ở bước 3. Hai phép chứng minh vẫn xanh mà phần mềm sai ý, vì claim sai từ gốc.
- **Chỉ có 4 ô:** khoảng trống được phân loại đúng, nhưng không có chỗ ghi có mã, không có máy kiểm, và đổi phương án thì code cũ và test cũ vẫn nằm lại.

### 7.2 Ô nào ghi vào đâu

| Ô | Ghi vào | Ai sửa |
|---|---|---|
| ① Công khai, sự thật | K, nguồn là địa chỉ đoạn trong bộ não | Agent, kèm bằng chứng |
| ③ Riêng, sự thật | K hoặc PH, nguồn là "chủ dự án nói, ngày…" (hồ sơ bối cảnh) | Chủ dự án cung cấp |
| ② Công khai, lựa chọn | Design hoặc ADR | Agent |
| ④ Riêng, lựa chọn | R, BP, Objective, Risk; nguồn là "Lựa chọn của tôi #n" | Chỉ chủ dự án |

Trục sự thật/lựa chọn trùng với câu indicative (K) / optative (R) của Zave–Jackson. Bảng "Ai được sửa gì" trong README trở thành hệ quả của bảng này.

Hai phép thử để đặt một luật:
1. "Làm bằng sổ tay và bút bi thì luật còn đúng không?" Còn đúng thì thuộc problem space, không thì thuộc solution space.
2. "Khách có nhìn thấy nó không?" Thấy thì thuộc Specification, không thì thuộc Design.

Ranh giới ② và ④ mà máy kiểm được: **lựa chọn công khai làm đổi Specification, hoặc chạm một dòng ở problem space (ngân sách, rủi ro, kế hoạch, gu), thì chuyển xuống ô ④.** Câu này trả lời câu hỏi mở số 4 của tài liệu.

### 7.3 Bốn hiện tượng, ai giải

| Hiện tượng trong tài liệu | 4 ô | Framework |
|---|---|---|
| 1. Lẫn luật nghiệp vụ với luật phần mềm | Phép thử sổ tay | Ba cột |
| 2. Đổi phương án, code cũ còn lại | | Truy vết: không về được R còn hiệu lực thì đỏ |
| 3. Test phình | | Test không truy về SR còn hiệu lực thì xoá |
| 4. Người duyệt cho qua (automation bias) | Agent không đề xuất ở ô ④ | Chỉ chủ dự án đổi claim; phần còn lại máy chứng minh |

### 7.4 Vai trò của bộ não

Bộ não là IR system cho kiến thức công khai: trả đoạn nguyên văn kèm chỗ trích, không viết câu trả lời.

| Chỗ | Vai trò |
|---|---|
| Ô ① | Nguồn của mọi K "đã tra"; `kiem_doan` kiểm trích khớp từng chữ. Không có bộ não thì agent tra bằng trí nhớ của mô hình, tức đúng cơ chế lấy ① lấp ④ |
| Ô ④ | Phục vụ nghiên cứu: đưa đoạn nguồn các cách làm, không khuyên, nên không neo chủ dự án |
| Ô ② | Cấp lý do cho ADR |
| Câu "công khai hay riêng" | Có thể thay bằng câu máy trả lời được: "bộ não có đoạn nguồn không?" |
| Ô ③ | Không chứa; nguồn là chủ dự án |

Giới hạn:
- Không có đoạn chưa chắc là không công khai: có thể kho thiếu, ghi là "kho thiếu".
- Đoạn có thể đã cũ: cần ngày tra, ưu tiên bản gốc chính thức.
- `kiem_doan` kiểm chữ, không kiểm suy luận: phần đó do Proof 1 và bước thử đoán lo.

### 7.5 Framework đổi những gì

![Vòng đời khi ghép mô hình 4 ô và bộ não](../figures/lifecycle-four-quadrants.svg)

**Vòng đời:**
- Thêm cổng 4 ô ở các bước 1, 2, 4, 6, 8.
- Thêm bước 2b: chủ dự án nghiên cứu bằng bộ não rồi viết "Lựa chọn của tôi". Bước này không chặn các lát khác.
- Bước 3 đổi từ "duyệt R agent viết" sang "R lấy từ lựa chọn chủ dự án đã viết". Như vậy bỏ được điểm duyệt cuối cùng, cũng là chỗ dễ mắc automation bias nhất.

**Mẫu tài liệu:**

| Mẫu | Thay đổi |
|---|---|
| `templates/problem-space.md`, bảng K | Thêm cột "Ô" (① hoặc ③) và "Nguồn" (địa chỉ đoạn, hoặc người nói kèm ngày) |
| `templates/ban-do-khoang-trong.md` (mới) | Mỗi dòng: mã, câu hỏi, vì sao là ô ④ (chạm dòng nào), trạng thái. Không có cột đề xuất |
| `templates/ho-so-boi-canh.md` (mới) | Sự thật riêng (ô ③), mỗi dòng có ngày |
| `templates/lua-chon-cua-toi.md` (mới) | Chủ dự án viết; mỗi lựa chọn một dòng có mã để R, BP trỏ về |
| `templates/solution-space.md`, ADR | Thêm cột nguồn |

**Phép kiểm mới trong `checks/`:**
- K ô ① có địa chỉ đoạn và `kiem_doan` khớp.
- K ô ③ có người nói và ngày; quá hạn thì vàng.
- Mỗi R và BP có gốc trỏ vào "Lựa chọn của tôi".
- Bản đồ khoảng trống không chứa đáp án hay lời khuyên.
- SR đổi mà không có R hoặc BP mới thì báo (cổng ②/④).
- Code và test không truy về R còn hiệu lực thì đỏ.
- Có thể thêm hook chặn agent ghi vào `lua-chon-cua-toi.md`, để quy tắc "chỉ chủ dự án đổi claim" do máy giữ chứ không do agent tự giác.

**Chỗ chủ dự án chạm vào:** chỉ còn viết hồ sơ bối cảnh một lần, và viết "Lựa chọn của tôi". Không còn bước duyệt.

### 7.6 Chỗ hở của mô hình 4 ô

1. Nguồn công khai có thể cho phép nhiều cách làm. Khi đó áp dụng cách nào là việc của ô ④; phép thử nhanh nên hỏi thêm câu này.
2. Kiến thức công khai có thể sai hoặc cũ: ô ① cần ngày tra và nguồn chính thức.
3. Ô ③ không phải cung cấp một lần là xong: mỗi dòng cần ngày, và khi gặp bất ngờ thì hỏi lại.
4. Hiện tượng 2 và 3 cần truy vết của framework, phân loại không tự giải được.
5. Decision fatigue đang bị tranh cãi (các thí nghiệm ego depletion không lặp lại được; điều này viết từ trí nhớ, chưa tra). Lập luận vẫn đứng được chỉ với automation bias.

### 7.7 Chủ dự án cần quyết (liệt kê, không khuyên)

- Ở ô ④ agent được làm gì: không đưa gì; đưa phương án kèm nguồn, không khuyên; hay đưa kèm lời khuyên.
- Hồ sơ bối cảnh có nạp vào bộ não thành một kho riêng không.
- Câu "công khai hay riêng" dựa vào việc bộ não có đoạn nguồn, hay dựa vào phán đoán của agent.
- Có dùng hook để chặn agent ghi vào "Lựa chọn của tôi" không.

## Nguồn đã đọc hôm nay

| Nội dung | Địa chỉ trong bộ não |
|---|---|
| DDD là development philosophy; "DDD is a framework" là hiểu lầm | `isbn-9781118714706` mục 35–37 |
| Assurance case, safety case: claim, argument, evidence | `isbn-9781439862551` mục 226, 229; `isbn-9780128038383` mục 125, 133 |
| Ba mức yêu cầu của Sommerville | `isbn-9781000593815` mục 23 |
| SDD, ba kiểu của Böckeler, Kiro, Spec Kit | `oreilly-0642572344306` mục 20–23 (mới đọc đoạn trích) |
| Spec framework, GSD Core | `isbn-9781809202611` mục 102, 553 (mới đọc đoạn trích) |
| Mô hình 4 ô | Tài liệu của chủ dự án, Desktop, 11/12/2026 |
