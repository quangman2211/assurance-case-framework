# Choices: Assurance Case Framework tự build chính nó

Các lựa chọn riêng của chủ dự án (ô ④). Mỗi dòng là một `schema:ChooseAction`:
- **Lựa chọn:** kết quả anh chọn.
- `actionOption`: các phương án agent đã đưa.
- `agent`: người chọn.
- `endTime`: ngày chốt.

Lời khuyên của agent, nếu có, ghi riêng ở cột `Recommendation` (`schema:Recommendation`). Lời khuyên không phải lựa chọn.

Hai cột phân loại (C-14):
- **Type:**
  - `Goal`: điều chủ dự án muốn đạt, thuộc problem space;
  - `Business Policy`: quy định chủ dự án đặt, thuộc problem space;
  - `Design Constraint`: ràng buộc lên lời giải, thuộc solution space;
  - `Suggestion`: gợi ý; agent được làm khác nếu có lý do.
- **Rationale:** dòng mà lựa chọn này truy về, gồm mã trong `problem-space.md` (G, IF, AS, BP, K, R) hoặc một dòng C khác. `gốc` (root) nghĩa là bản thân nó là điều chủ dự án muốn, không có tầng trên. Một `Design Constraint` không có rationale thì máy báo.

Chỉ chủ dự án được sửa tệp này. Agent không tự thêm, sửa hay xoá dòng nào.

## Product

| ID | Choice | Type | Rationale | `actionOption` | `Recommendation` | `agent` | `endTime` |
|---|---|---|---|---|---|---|---|
| C-1 | Sản phẩm công khai: người lạ tải về và tự dùng | Goal | gốc | chỉ anh; đội của anh; công khai | không khuyên | chủ dự án | 11/12/2026 |
| C-2 | Người dùng dùng cho cả dự án mới lẫn dự án đã có code | Goal | gốc | mở dự án mới; gắn vào dự án cũ; đọc rồi tự áp (chọn nhiều) | không khuyên | chủ dự án | 11/12/2026 |
| C-3 | Chạy được với nhiều loại agent, không riêng Claude Code | Goal | gốc | chỉ Claude Code; nhiều loại agent | không khuyên | chủ dự án | 11/12/2026 |

## Decision rights

| ID | Choice | Type | Rationale | `actionOption` | `Recommendation` | `agent` | `endTime` |
|---|---|---|---|---|---|---|---|
| C-4 | Chủ dự án quyết đặc tính kiến trúc nào quan trọng và đánh đổi giữa chúng (ô ④). Agent quyết cách đạt (ô ②). Máy kiểm bằng fitness function | Business Policy | AS-1; IF-3 | tách theo đặc tính; tách theo quyết định significant; agent đề xuất, chủ dự án duyệt; agent quyết, ghi ADR | không khuyên | chủ dự án | 11/12/2026 |
| C-5 | Ở ô ④, agent đưa các đánh đổi kèm lời khuyên | Business Policy | gốc | không đưa gì; đánh đổi kèm nguồn, không khuyên; đánh đổi kèm lời khuyên; chỉ khuyên khi được hỏi | không khuyên | chủ dự án | 11/12/2026 |
| C-6 | Máy phát hiện vi phạm thì agent tự sửa tới khi xanh. Muốn hết vi phạm mà phải đổi R, đặc tính hay đánh đổi thì agent dừng và hỏi | Business Policy | G-1; K-5; C-4 | agent tự sửa, chỉ hỏi khi chạm ô ④; luôn báo chủ dự án; dừng hẳn, chờ chủ dự án | không khuyên | chủ dự án | 11/12/2026 |
| C-7 | Quy tắc "chỉ chủ dự án đổi lựa chọn" do máy chặn: hook của agent chặn lúc ghi, CI chặn lúc merge | Design Constraint | AS-1; K-1; K-7 | máy chặn; máy báo, không chặn; agent tự giác | máy chặn | chủ dự án | 11/12/2026 |
| C-8 | Agent dùng tài khoản riêng, không cầm quyền của chủ dự án. CODEOWNERS cùng branch protection: tệp lựa chọn đổi thì phải có chủ dự án approve | Design Constraint | C-7; K-2 | agent dùng tài khoản riêng; ký commit bằng khoá cần chạm; chưa chốt | agent dùng tài khoản riêng | chủ dự án | 11/12/2026 |
| C-9 | Một điều là "công khai" (ô ①②) khi agent đưa được nguồn máy kiểm được: địa chỉ trong kho, hoặc link kèm trích nguyên văn. Không có nguồn thì coi là riêng và hỏi | Business Policy | AS-1; AS-3 | có nguồn kiểm được; bắt buộc có bộ não; phán đoán của agent | có nguồn kiểm được | chủ dự án | 11/12/2026 |

## Knowledge base, file location, terminology

| ID | Choice | Type | Rationale | `actionOption` | `Recommendation` | `agent` | `endTime` |
|---|---|---|---|---|---|---|---|
| C-10 | Sản phẩm đi kèm một kho kiểu lai: các tệp .md là bản chính (đọc bằng Obsidian, grep được), tệp sqlite là chỉ mục dựng lại từ .md, không commit | Design Constraint | C-1; C-3; C-9 | chủ dự án đưa ra .md + grep, hoặc sqlite trên máy khách; agent thêm phương án lai | lai | chủ dự án | 11/12/2026 |
| C-11 | Sự thật riêng (ô ③) và lựa chọn riêng (ô ④) nằm trong repo dự án, như spec | Design Constraint | C-7 (CI phải thấy tệp lựa chọn) | trong repo; trong repo, tách phần nhạy cảm; ngoài repo | trong repo | chủ dự án | 11/12/2026 |
| C-12 | Từ khoá và khái niệm dùng thuật ngữ tiếng Anh của các bộ từ vựng chuẩn (GSN, BMM, schema.org, FOAF, SKOS, PROV-O, Dublin Core); chỉ đặt mới khi không bộ nào có | Business Policy | gốc | do chủ dự án nêu | không khuyên | chủ dự án | 11/12/2026 |
| C-13 | Tệp ghi lựa chọn của chủ dự án tên là `choices.md`, theo `schema:ChooseAction` | Design Constraint | C-12 | `choices.md`; `decisions.md` | `choices.md` | chủ dự án | 11/12/2026 |

## Early solution ideas

| ID | Choice | Type | Rationale | `actionOption` | `Recommendation` | `agent` | `endTime` |
|---|---|---|---|---|---|---|---|
| C-14 | `choices.md` nhận lựa chọn của chủ dự án ở bất kỳ bước nào. Mỗi lựa chọn có cột Type và Rationale. Lựa chọn thuộc phía giải pháp thì agent hỏi "vì sao" tới khi chạm một dòng ở problem space; điều mới lộ ra thì thêm vào problem space; không chạm được dòng nào thì ghi "lựa chọn của chủ dự án" và máy đánh dấu | Business Policy | K-3 | áp dụng; bàn thêm | áp dụng | chủ dự án | 11/12/2026 |

## Not yet chosen

- Hình thức sản phẩm: CLI, app, MCP server, hay kết hợp.
- Bộ não của chủ dự án cắm vào kho lai như thế nào.
- Ô ③ của chính dự án này: chủ dự án chưa nêu sự thật riêng nào về nguồn lực hay hạ tầng.

## Sources for options

| Choice | Sources for options |
|---|---|
| C-4, C-5 | *Fundamentals of Software Architecture 2nd*, `isbn-9781098175504` mục 43, 215; *Facilitating Software Architecture*, `isbn-9781098151850` mục 32, 33 |
| C-6, C-7 | *Building the Agentic Software Factory*, `isbn-9781807782771` mục 64; *PAIR PROGRAMMING with Modern LLMs and Agents*, `isbn-9781811048771` mục 160; *AI-Native Software Engineering*, `oreilly-0642572352530` mục 185 |
| C-4 (fitness function) | *Building Evolutionary Architectures 2nd*, `isbn-9781492097532` mục 20; *Software Architecture Metrics*, `isbn-9781098112226` mục 26; *Architecture as Code*, `isbn-9798341640368` mục 11, 52, 55 |
| C-10 | ADR-3, ADR-6 của `bo-nao-phan-mem` |
| C-12, C-13 | schema.org (`ChooseAction`, `Recommendation`, `Claim`), đặc tả FOAF, tra ngày 11/12/2026; *Designing Semantic Knowledge Graphs*, `isbn-9798868818233` mục 84, 124, 171 |
| C-14 | *More About Software Requirements*, `oreilly-0735622671` mục 126; *INCOSE Needs and Requirements Manual*, `isbn-9781394152742` mục 104 |
