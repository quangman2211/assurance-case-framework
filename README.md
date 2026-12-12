# Assurance Case Framework

Framework để agent làm phần mềm mà chủ dự án (owner) không cần soát. Mỗi vertical slice làm ra một assurance case gồm claim, argument và evidence, để máy kiểm thay cho người.

Đây không phải một cách thiết kế như DDD. Framework quy định thứ tự làm, quyết định ghi ở đâu và kiểm bằng gì. Cách mô hình hoá (DDD, ADD…) cắm vào bên trong. Xem [Positioning and core](#positioning-and-core).

Thuật ngữ theo [vocabulary.md](vocabulary.md): ưu tiên schema.org, không có thì lấy chuẩn của ngành. Câu chữ nội dung viết bằng tiếng của người dùng.

## Problem

Agent viết phần mềm. Chủ dự án không đọc lại tài liệu hay code. Vậy dựa vào đâu để tin phần mềm làm đúng điều chủ dự án muốn?

Ngành gọi bài toán này là software assurance: có đủ căn cứ để tin phần mềm làm đúng như dự định, mà không phải tin người làm. Cách làm quen thuộc là assurance case: một chuỗi lập luận nối claim với evidence (Knight, *Fundamentals of Dependable Computing for Software Engineers*, mục 12.4). Framework này dựng một assurance case cho mỗi vertical slice, và để máy kiểm chuỗi đó:

| Assurance case | Ở framework |
|---|---|
| claim | requirement (R), chủ dự án xác nhận |
| context, assumption | domain knowledge (K), agent kiểm là đúng |
| argument | bảng S, K ⊢ R (Proof 1) |
| evidence | các check trong `checks/` chạy xanh (Proof 2) |

Chủ dự án chỉ chạm vào claim. Phần còn lại máy kiểm.

**Status:** đã có template cho hai tầng và ví dụ problem space của bộ não. Bộ check mới được mô tả, chưa có mã.

Bản nháp chưa chốt: [drafts/positioning-and-core.md](drafts/positioning-and-core.md). Nội dung: framework là loại gì, lõi, chín bước điền vào ô nào, việc còn mở.

## Overview

Hai tầng mang tên chuẩn của DDD. Tài liệu viết như code: bắt đầu bằng một tệp, chỉ tách khi có lý do. Thuật ngữ lấy từ chuẩn có sẵn, không tự đặt.

| Tầng | Là gì | Ai quyết | Nguồn thuật ngữ |
|---|---|---|---|
| Problem space | Thế giới, không nói tới phần mềm. Gồm: Ends, Influencers, Business Policies, domain knowledge, phenomena, requirements, motivating scenarios và competency questions, subdomains | Khách (chủ dự án) nói, agent ghi lại | Zave và Jackson; OMG BMM; Grüninger và Fox; SKOS, schema.org; DDD |
| Solution space | Điều mình chọn để đạt problem space. Phần Specification là lời hứa ở cửa (system requirements, known limitations). Phần Design là bên trong máy (architecture characteristics, bounded contexts, decisions, design constraints) | Agent chọn. Chủ dự án chỉ trả lời câu A/B về ý định | Zave và Jackson; INCOSE; DDD; ADR |
| Checks (`checks/`) | Ca thật, đặc tính, quy ước, viết thành phép kiểm máy chạy | Máy | |

Quan hệ giữa hai tầng (Zave và Jackson 1997) gồm hai phép chứng minh:
- **Proof 1: S, K ⊢ R.** Lời hứa ở cửa (S, phần Specification của solution space) cộng quy luật môi trường (K) phải đủ để requirements (R) đạt. Proof 1 không cần biết bên trong máy.
- **Proof 2: phần mềm thoả S.** Đây là các check trong `checks/`. Proof 2 không cần biết khách muốn gì.

Lời hứa ở cửa là đường nối. Nó đứng yên thì thiết kế đổi thoải mái mà Proof 1 vẫn còn nguyên.

## Positioning and core

Chủ dự án chốt ngày 12/12/2026 (C-50, C-51).

**Positioning.** Assurance Case Framework là framework quy trình và bảo đảm, không phải một cách thiết kế.
- Nó quy định thứ tự làm, quyết định ghi ở đâu và kiểm bằng gì.
- Nó chứa SDD: Specification viết trước code (bước 4 đến 9).
- Cách thiết kế (DDD, ADD…) cắm vào bên trong. Millett xếp "DDD is a framework" vào hiểu lầm phổ biến; DDD là development philosophy (`isbn-9781118714706` mục 35–37).
- Phần SDD và DDD đều không có: problem space đứng trước Specification, và hai phép chứng minh thay cho người soát.

![Framework nằm trên trục nào](figures/three-axes.svg)

**Core.** Phần bỏ đi thì không còn là framework này.

![Lõi của Assurance Case Framework](figures/core-rings.svg)

| Vòng | Gồm | Bỏ hoặc thay thì sao |
|---|---|---|
| Core (lõi) | Assurance case của mỗi lát, kèm quy tắc chỉ chủ dự án được đổi claim | Không còn là framework này |
| Frame (khung) | Ba cột, trace một chiều, bảng ai sửa gì, vòng đời 9 bước | Lõi vẫn đúng về ý, nhưng máy không kiểm được: lại cần người soát |
| Pluggable (phần thay được) | DDD/ADD, SDD, thuật ngữ BMM và SKOS, markdown, công cụ chạy kiểm | Thay bằng thứ cùng loại, vẫn là framework này |

## Definition of done

Zave và Jackson (mục 6.3) nêu năm điều kiện để kỹ thuật yêu cầu được coi là xong: specification giao cho đội xây được mà không cần thêm thông tin nào. Áp vào framework:

| Điều kiện của Zave và Jackson | Ở framework | Ai làm |
|---|---|---|
| 1. Mọi R được khách xác nhận | Cột "Confirmed by" ở mục Requirements | chủ dự án, một lần |
| 2. Mọi K được kiểm là đúng với môi trường | Cột "Verified by" ở mục Domain knowledge | agent tra hoặc đo |
| 3. S chỉ dùng hiện tượng phần mềm thấy, không ép môi trường, không nói về tương lai | Cột "Phenomena" ở System requirements | máy |
| 4. Chứng minh được S, K ⊢ R | Bảng S, K ⊢ R và các check trong `checks/` | máy |
| 5. S và K không mâu thuẫn | Check chạy trên dữ liệu thật | máy |

Chỉ điều kiện 1 cần chủ dự án. Bốn điều kiện còn lại là việc của agent và máy. Bước Cold read là cách kiểm vế "không cần thêm thông tin".

## Who edits what

Theo Dorst và Cross, làm lời giải sẽ lộ ra điều bất ngờ về bài toán. Bảng này quyết định điều bất ngờ đi đâu, để chủ dự án chỉ phải trả lời câu hỏi chứ không phải soát tài liệu.

| Phần | Ai được sửa | Sửa xong thì |
|---|---|---|
| Ends, Requirements, Business Policies, prefLabel trong Glossary | Chỉ chủ dự án | Chạy lại Proof 1 |
| Assessment (`requirements.md`) | Agent đề xuất qua PR, chủ dự án duyệt (C-42) | Kiểm có AC hoặc KL |
| Domain knowledge, Phenomena, Influencers | Agent thêm, kèm evidence và người kiểm | Chạy lại Proof 1 |
| altLabel trong Glossary | Agent thêm, kèm nguồn | Không phải chạy gì |
| Specification (lời hứa ở cửa) | Agent | Chạy lại Proof 1 và Proof 2 |
| Design (bên trong máy) | Agent tự do | Chạy lại Proof 2 |
| `choices.md` | Chỉ chủ dự án | Kiểm mọi design constraint có rationale |

Khi agent gặp điều bất ngờ:

1. Hỏi: điều này thuộc vùng nào?
2. **Nếu nó đổi điều chủ dự án muốn** (R, Ends, BP, rủi ro cần nhận, hoặc một K mà chuỗi chứng minh cần nhưng đang sai): agent không tự sửa. Agent ghi vào Unknowns, kèm câu hỏi A/B, rồi hỏi.
3. **Nếu là sự thật về thế giới:** agent tự kiểm hoặc đo, thêm vào K hay PH kèm evidence, rồi chạy lại Proof 1.
4. **Nếu chỉ là cách làm bên trong:** agent tự sửa phần Design, rồi chạy lại Proof 2.

Chủ dự án chỉ chạm ở bước 2.

## Choices: four quadrants

Chủ dự án chốt ngày 12/12/2026 (C-52, C-54). Nguồn ý tưởng: tài liệu riêng của chủ dự án, *Mô hình 4 ô quyết định khi làm việc với agent*. Hai trục: công khai hay riêng, sự thật hay lựa chọn. Framework chứng minh claim được đáp ứng; bốn ô bảo vệ chính claim, để agent không lấy cách làm phổ biến (①) lấp vào lựa chọn riêng (④).

| Ô | Ghi vào | Nguồn | Ai sửa |
|---|---|---|---|
| ① public fact | K | Địa chỉ đoạn trong bộ não, đã qua `kiem_doan` | Agent, kèm bằng chứng |
| ② public choice | Design hoặc ADR | Đoạn nguồn trong bộ não | Agent |
| ③ private fact | K hoặc PH | "Chủ dự án nói, ngày…" (hồ sơ bối cảnh) | Chủ dự án cung cấp |
| ④ private choice | R, BP, Objective, Risk, `choices.md` | Dòng C | Chỉ chủ dự án; agent đưa phương án kèm được mất (C-34) |

Trục sự thật và lựa chọn trùng câu indicative (K) và optative (R) của Zave và Jackson.

**Công khai hay riêng (C-54, C-64).** Một điều chưa biết là công khai khi reference corpus (bộ não sách) có đoạn nguồn cho nó. Không có thì coi là riêng và hỏi chủ dự án; nếu biết là kho thiếu sách thì ghi "kho thiếu".

**Ranh giới ② và ④.** Lựa chọn công khai mà làm đổi Specification, hoặc chạm một dòng ở problem space (ngân sách, rủi ro, kế hoạch, gu), thì chuyển xuống ô ④.

Hai phép thử để đặt một luật:
1. "Làm bằng sổ tay và bút bi thì luật còn đúng không?" Còn đúng thì thuộc problem space.
2. "Khách có nhìn thấy nó không?" Thấy thì thuộc Specification, không thì thuộc Design.

Hồ sơ bối cảnh (③, `problem-space/`, `choices.md`) là project corpus (bộ não dự án): CLI `checks` đọc thẳng hồ sơ của repo, tra và kiểm câu trích được ở CI, tách khỏi reference corpus (C-53, C-64, C-65, C-66). Agent tra hồ sơ và sách cùng một cách; tra ở corpus nào thì biết ngay là riêng hay công khai. Lệnh: `checks corpus doc <mã>`, `checks corpus search "<từ>"`, `checks corpus verify <tệp#mã> "<câu>"` (SR-22). Dẫn lời chủ dự án thì viết câu trong ngoặc kép kèm địa chỉ, ví dụ "K ô ③ không có hạn" (choices.md#C-59); CI kiểm câu đó khớp từng chữ (SR-23).

## Early solution ideas

Chủ dự án thường có sẵn ý giải pháp từ sớm, trước khi problem space xong (Wiegers, *More About Software Requirements*, `oreilly-0735622671` mục 126). Framework không gạt những ý đó đi:

1. `choices.md` nhận lựa chọn của chủ dự án ở bất kỳ bước nào. Mỗi dòng là một `schema:ChooseAction`.
2. Mỗi lựa chọn có hai cột:
   - **Type:** Goal, Business Policy, design constraint, hoặc suggestion.
   - **Rationale:** dòng mà lựa chọn đó truy về.
3. Nếu lựa chọn thuộc phía giải pháp, agent hỏi "vì sao" tới khi chạm một dòng ở problem space. Điều mới lộ ra trong lúc hỏi thì thêm vào problem space (INCOSE, `isbn-9781394152742` mục 104).
4. Máy báo mọi design constraint không có rationale.

## Four topics across three columns

![Bốn chủ đề trên ba cột, kèm bước điền](figures/four-topics-three-columns.svg)

Hình là bảng khi đã điền đủ, lấy bộ não làm ví dụ. Mỗi ô ghi bước nào của vòng đời điền nó:
- hình này nói ngăn nào chứa gì;
- hình ở mục Lifecycle nói thứ tự điền.

Hai hình chung ba cột, khác hàng, giống cặp sơ đồ class và sơ đồ sequence của cùng một hệ thống.

Nghiệp vụ, yêu cầu, đặc tính kiến trúc và DDD không phải bốn bước. Ba trong bốn chủ đề có một nửa ở mỗi tầng.

| Chủ đề | Problem space | Specification | Design |
|---|---|---|---|
| Nghiệp vụ khách hàng | Domain knowledge, Requirements | không có | không có |
| Yêu cầu | Requirements, Competency questions | System requirements | code thực hiện |
| Đặc tính kiến trúc | Objective, Assessment (rủi ro), Business Policy | Đặc tính khách thấy được, có ngưỡng | Architecture characteristics bên trong, Design constraints |
| DDD | Subdomains | Thuật ngữ đi qua cửa | Bounded contexts, ubiquitous language |

Sách DDD gộp Specification và Design thành một "solution space". Cách chia ba mức như trên đã có sẵn: Sommerville chia yêu cầu thành user requirements, system requirements và design specifications, ứng với kiểm thử chấp nhận, kiểm thử tích hợp và unit test (Laplante, *Requirements Engineering for Software and Systems*, chương 1).

Có hai loại thứ tự:
- **Thời gian:** quay vòng. Làm lời giải có thể lộ ra sự thật mới của bài toán; khi đó sửa problem space là bình thường (Rozanski và Woods, mô hình Three Peaks).
- **Trace (vì sao):** một chiều. Mỗi dòng ở solution space chỉ về một dòng ở problem space, không bao giờ ngược lại. Máy kiểm điều này.

Cặp tên problem space và solution space có gốc từ nghiên cứu thiết kế: mô hình co-evolution của Maher và cộng sự (1996), được Dorst và Cross (2001) kiểm bằng quan sát chín nhà thiết kế. Hai không gian cùng tiến hoá và trao đổi thông tin qua lại; đích là một cặp bài toán và lời giải khớp nhau. Dorst và Cross coi điều bất ngờ là thứ đẩy việc đóng khung lại bài toán. DDD mượn cặp tên này sau.

Bảng bốn chủ đề và cách tách hai loại thứ tự là suy luận ghép từ các nguồn dưới. Chưa có sách nào nói đúng như vậy.

## Project layout

```
du-an/
  problem-space.md     một tệp cho tới khi phải tách; tách thì thành thư mục:
    requirements.md      phần chủ dự án đổi (Ends, BP, R, Scope, Glossary, Assessments)
    domain-knowledge.md  phần agent thêm (K, PH, scenario, Unknowns)
  solution-space.md    một tệp cho tới khi phải tách; tách thì thành thư mục:
    specification.md
    design.md
  choices.md           lựa chọn của chủ dự án; chỉ chủ dự án sửa
  checks/              check: ca thật, đặc tính, quy ước
  src/
```

Lịch sử (ai hỏi gì, vòng nào, vì sao đổi) nằm ở git, không nằm trong tài liệu.

## Splitting files

Giống tách module trong code.

1. Một tệp cho tới khi có lý do tách.
2. Ở solution space: tách khi một thuật ngữ mang hai nghĩa. Mỗi nghĩa là một bounded context, mỗi context một tệp có ubiquitous language riêng: `solution-space/<context>.md`.
3. Ở cả hai tầng: tách khi một mục phức tạp tới mức có thuật ngữ con riêng. Tệp chính giữ một dòng tóm tắt và đường dẫn.
4. Không tách theo loại tài liệu (thuật ngữ riêng, quyết định riêng, tính năng riêng), vì một khái niệm sẽ bị rải ra nhiều nơi.
5. Tách khi hai phần của một tệp có người sửa khác nhau, hoặc được giao đọc riêng. CODEOWNERS khoá theo tệp, và agent đọc theo tệp: lời giao "chỉ đọc mục X" thì agent vẫn đọc được phần còn lại. Ranh giới tệp phải trùng ranh giới quyền sửa và ranh giới đọc.

## Terminology rules

1. Từ khoá, tiêu đề mục và tên cột dùng prefLabel trong [vocabulary.md](vocabulary.md). Thứ tự ưu tiên: schema.org → chuẩn của ngành (BMM, GSN, Zave và Jackson, INCOSE, DDD, IEEE 29148…) → đặt mới. Từ đặt mới phải khai "coined".
2. Câu chữ nội dung viết bằng tiếng của người dùng. Tên theo tiếng đó ghi ở altLabel.
3. Mỗi thuật ngữ ghi theo SKOS (prefLabel, altLabel, definition, example, nguồn), tương ứng `schema:DefinedTerm`.
4. Glossary ở problem space là từ của khách. Ubiquitous language ở solution space là nghĩa trong mô hình: mỗi bounded context một bảng, mỗi thuật ngữ chỉ về từ gốc ở problem space.

## Lifecycle

![Chín bước của vòng đời đặt lên hai phần](figures/lifecycle-two-spaces.svg)

Hình đặt chín bước lên ba cột: problem space, Specification (lời hứa ở cửa) và Design (bên trong máy). Cột cho biết bước đó ghi vào đâu. Thứ tự từ trên xuống cho biết làm lúc nào.

| Bước | Ai | Làm gì | Ghi vào |
|---|---|---|---|
| 1. Tell | Chủ dự án | Kể vấn đề; trả lời một lần về nguồn dữ liệu, phạm vi và các hiện tượng cần quyền, tài khoản, việc tay | |
| 2. Problem space | Agent | Viết theo `templates/problem-space.md`: scenario, competency questions, R, K, phenomena, thuật ngữ | `problem-space.md` |
| 3. Confirm | Chủ dự án | Xác nhận R, chốt rủi ro, trả lời câu A/B trong Unknowns | `problem-space.md`, `choices.md` |
| 4. Specification | Agent | Viết phần Specification của `templates/solution-space.md`: system requirements, bảng S, K ⊢ R, known limitations | `solution-space.md` phần Specification |
| 5. Proof 1 | Máy | Kiểm mỗi R có đủ lời hứa cộng K không | |
| 6. Cold read | Agent mới | Đọc hai tầng, chạm dữ liệu thật, rồi chỉ nêu điều làm đổi kết quả ở problem space. Quy ước không vào tài liệu mà thành check. **Xong khi** mỗi điểm có một trạng thái: đã sửa; đã ghi vào Unknowns (có mã và người giữ); hoặc đã ghi thành KL. Điểm làm sai một dòng "đạt" hay đổi điều chặn merge thì phải sửa. **Khi sửa:** sửa ít nhất, không thêm SR hay luật mới trừ khi chủ dự án vừa chọn; một phiên mới chỉ đọc lại phần vừa đổi (C-44) | `drafts/` |
| 7. Red checks | Agent | Viết bộ kiểm Proof 1 trước (C-44). Rồi viết competency questions, lời hứa và đặc tính thành check trước khi có mã. Check đỏ thì dừng, không chỉnh đề. Check đỏ nằm trên nhánh và merge cùng code khi xanh (SR-1) | `checks/` |
| 8. Design and code | Agent | Viết phần Design (architecture characteristics, bounded contexts, decisions, design constraints), rồi viết mã | `solution-space.md` phần Design, `src/` |
| 9. Proof 2 | Máy | Các check trong `checks/` chạy xanh | |

Ba vòng quay lại, cả ba đều về problem space:
- **Từ bước 5, chuỗi đứt:** một R thiếu mắt xích, hoặc cần một K đang sai. Agent ghi vào Unknowns rồi hỏi chủ dự án (xem mục Who edits what).
- **Từ bước 6, còn mơ hồ:** agent sửa problem space cho rõ.

**Khi nào hỏi chủ dự án (C-45, theo BP-3, BP-4):** trước khi hỏi, agent xét từng điểm. Phải đổi một điều BP-1 liệt kê thì luôn hỏi, dù suy ra được. Ghi lại đúng chữ một điều chủ dự án đã chọn (có dòng C) không tính là đổi. Ngoài hai trường hợp đó: suy ra được từ R, BP, K hay dòng C đã có thì agent tự sửa, ghi mã làm căn cứ; là cách làm bên trong (ô ②) thì agent tự quyết, ghi vào Design. Hai dòng đã có mâu thuẫn mà không suy ra được dòng nào thắng thì hỏi.
- **Từ bước 8, bất ngờ về thế giới:** agent thêm K kèm evidence rồi chạy lại Proof 1. Nếu điều bất ngờ chỉ là cách làm bên trong thì sửa phần Design, không quay lại.

Lựa chọn của chủ dự án có thể đến ở bất kỳ bước nào. Khi đó xử lý theo mục Early solution ideas.

**Cổng 4 ô ở các bước 1, 2, 4, 6, 8 (C-52, C-54).** Gặp một điều chưa biết, agent tra project corpus trước (chủ dự án đã nói hay đã chốt thì dùng, không hỏi lại), rồi tới reference corpus:
- reference corpus có đoạn nguồn: điều đó là công khai. Sự thật thì agent tra rồi ghi thành K ô ① (SR-19); lựa chọn thì agent tự quyết, ghi vào Design (ô ②);
- reference corpus không có: điều đó là riêng. Agent ghi một dòng Unknowns có ô ③ hoặc ④ và lý do (SR-20), rồi hỏi chủ dự án. Ô ④ thì agent đưa phương án kèm được mất, lời khuyên ghi riêng (C-34);
- lựa chọn công khai mà làm đổi Specification thì chuyển xuống ô ④ (SR-21 báo khi SR đổi mà không có dòng C).

![Vòng đời khi ghép mô hình 4 ô và bộ não](figures/lifecycle-four-quadrants.svg)

Thời gian thì đi zíc zắc và quay vòng giữa hai phần, nhưng trace chỉ đi một chiều: mỗi dòng bên phải chỉ về một dòng bên trái. Nhờ vậy, khi problem space đổi, máy chỉ ra được các dòng solution space bị ảnh hưởng.

## Sources

Các nguồn dưới đây đọc nguyên văn qua bộ não ngày 11/12/2026, từ sách trích lại:

| Khái niệm | Địa chỉ |
|---|---|
| Zave và Jackson, Four dark corners | `isbn-9781000593815` mục 45 |
| OMG Business Motivation Model | `isbn-9781567262988` mục 59 |
| Competency questions, scope (sách trích lại; bản gốc Grüninger và Fox: xem `sources.md`) | `oreilly-0642572308322` mục 57, 58 |
| SKOS, tái dùng từ vựng | `isbn-9798868818233` mục 84 |
| Problem space, solution space | `isbn-9781118714706` mục 27 |
| Design input, design output, "the line" | `isbn-9781394152742` mục 104 |
| Three Peaks | `isbn-9780132906135` mục 81 |
| Problem–solution co-evolution trong thiết kế phần mềm | `isbn-9781466501096` mục 40, 42, 43 |
| Ba mức yêu cầu của Sommerville | `isbn-9781000593815` mục 23 |
| Assurance case: claim, argument, evidence | `isbn-9781439862551` mục 226, 229 |
| Early solution ideas, rationale | `oreilly-0735622671` mục 126; `isbn-9781394152742` mục 104 |
| schema.org (`ChooseAction`, `Recommendation`, `DefinedTerm`, `isBasedOn`) | https://schema.org/ChooseAction: "The act of expressing a preference from a set of options or a large or unbounded set of choices/options."; https://schema.org/Recommendation: "Recommendation is a type of Review that suggests or proposes something as the best option or best course of action."; https://schema.org/DefinedTerm: "A word, name, acronym, phrase, etc. with a formal definition."; https://schema.org/isBasedOn: "A resource from which this work is derived or from which it is a modification or adaptation."; tra ngày 11/12/2026 |

Bản gốc đã tải và đọc ngày 11/12/2026: xem `sources.md`.

## Examples

`examples/bo-nao/problem-space.md` là problem space của bộ não phần mềm, viết lại từ lần thử ngày 11/12/2026 theo template. Bảng K của ví dụ này vẫn ghi lịch sử, chưa theo hướng dẫn mới của mục Domain knowledge.
