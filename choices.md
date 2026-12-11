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
- **Rationale:** dòng mà lựa chọn này truy về, gồm mã trong `problem-space/` (G, IF, AS, BP, K, R) hoặc một dòng C khác. `gốc` (root) nghĩa là bản thân nó là điều chủ dự án muốn, không có tầng trên. Một `Design Constraint` không có rationale thì máy báo.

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

## Measures for requirements

| ID | Choice | Type | Rationale | `actionOption` | `Recommendation` | `agent` | `endTime` |
|---|---|---|---|---|---|---|---|
| C-15 | Đo R-5: đặc tính đo được thì có fitness function chạy ở CI, có ngưỡng. Đặc tính chưa có cách đo thì một agent khác soát mỗi lần merge, và đặc tính đó được ghi vào Unknowns | design constraint | R-5; K-1 | fitness function ở CI; agent soát theo danh sách; kết hợp | fitness function ở CI | chủ dự án | 11/12/2026 |
| C-16 | Đo R-8 bằng danh mục 4 loại nợ: code debt (lint, static analysis), design debt (design smell, vi phạm luật thiết kế), test debt (thiếu test), documentation debt (tài liệu lỗi thời). Ngưỡng: không thêm vi phạm mới | design constraint | R-8 | danh mục 4 loại; chỉ nợ có "lãi" theo lịch sử git; kết hợp | danh mục 4 loại | chủ dự án | 11/12/2026 |
| C-17 | Đo R-9 bằng hai cách: luật tĩnh (tên lấy từ ubiquitous language, comment chỉ được nói "vì sao") và cold read (agent mới đọc code đã bỏ comment, đoán mục đích từng module, so với SR mà module truy về) | design constraint | R-9; K-1 | kết hợp; chỉ cold read; chỉ luật tĩnh | kết hợp | chủ dự án | 11/12/2026 |
| C-18 | Kiểm độ mạnh của evidence: mutation testing chạy ở CI cho code thực hiện SR, có ngưỡng mutation score. Mutation score và cold read (C-17) là evidence của confidence argument | design constraint | R-1; K-1 | mutation testing cho code thực hiện SR; cho toàn bộ code; không làm, chỉ coverage | cho code thực hiện SR | chủ dự án | 11/12/2026 |
| C-19 | Mỗi K có cột Re-verification: K đo được thì theo dõi khi chạy thật (vòng đầu: nhật ký phiên của chủ dự án); K tra từ nguồn thì kiểm lại khi thứ nó nói tới đổi. K kiểm lại mà sai thì Proof 1 đỏ, ghi vào Unknowns và hỏi chủ dự án | Business Policy | R-1; R-2 | mỗi K có cách và lúc kiểm lại; chỉ kiểm lại khi có sự cố; để sau vòng đầu | mỗi K có cách và lúc kiểm lại | chủ dự án | 11/12/2026 |
| C-20 | Ngưỡng của C-18: trên code mới hoặc vừa sửa có thực hiện SR, không còn mutant sống chưa giải thích. Mỗi mutant sống phải bị giết bằng test mới, hoặc được ghi là mutant tương đương kèm lý do và được một agent khác xác nhận | design constraint | C-18; K-1 | không mutant sống chưa giải thích; số cố định (ví dụ 80%); không giảm so với lần trước | không mutant sống chưa giải thích | chủ dự án | 11/12/2026 |

## Agent identity

| ID | Choice | Type | Rationale | `actionOption` | `Recommendation` | `agent` | `endTime` |
|---|---|---|---|---|---|---|---|
| C-21 | Agent dùng một machine user riêng: username `quangman-agent`, email riêng của bot (ghi ở cấu hình máy, không ghi vào repo), quyền Write trên repo. Không dùng tài khoản công ty làm bot. Chủ dự án cho sửa dòng này ngày 11/12/2026 để bỏ tên công ty trước khi công khai | design constraint | C-8; K-2; R-2 | machine user; GitHub App; token chia quyền của chủ dự án. Username: `quangman2211-bot`, `quangman-agent`, `acf-agent`. Email: Gmail riêng cho bot; alias email cá nhân | machine user; `quangman2211-bot`; Gmail riêng, không dùng email công ty | chủ dự án | 11/12/2026 |
| C-22 | Giữ nguyên đăng nhập `gh` của `quangman2211` trên máy chạy agent | design constraint | lựa chọn của chủ dự án; chưa truy về dòng nào ở problem space | gỡ token của chủ dự án khỏi môi trường agent; agent chạy dưới user Windows riêng; giữ nguyên | gỡ khỏi môi trường agent | chủ dự án | 11/12/2026 |
| C-23 | Bật cổng merge cho repo bằng cách để repo public | design constraint | K-8; R-2 | để repo public; nâng GitHub Pro | để repo public | chủ dự án | 11/12/2026 |
| C-24 | Commit trong repo dùng email noreply của GitHub, không dùng email cá nhân; lịch sử đã viết lại theo email này | design constraint | C-23 | đổi email rồi viết lại lịch sử; giữ email cá nhân | đổi trước khi công khai | chủ dự án | 11/12/2026 |
| C-25 | Chủ dự án chỉ phải duyệt PR chạm `choices.md`, `problem-space.md`, `.github/`. Bỏ `CLAUDE.md` và `vocabulary.md` khỏi CODEOWNERS | design constraint | BP-1; R-2; lý do của chủ dự án: duyệt mọi PR tốn thời gian | giữ 5 nhóm tệp; thu hẹp còn 3 nhóm; cho agent tự duyệt (phải đổi R-2) | giữ 5 nhóm tệp | chủ dự án | 11/12/2026 |
| C-26 | Architecture characteristics của vòng đầu: Security, Testability, Portability. Danh sách nằm trong `architecture-characteristics.md` | Business Policy | R-5; BP-1; C-4 | Security; Testability; Portability; Simplicity; Extensibility; Reliability (chọn ba) | Security, Testability, Portability | chủ dự án | 11/12/2026 |
| C-27 | Mỗi tệp là một khối đọc trọn vẹn, tách theo người sửa: `problem-space/requirements.md` (Ends, BP, R, Scope, Glossary; khoá), `problem-space/domain-knowledge.md` (phần agent sửa), `solution-space/specification.md`, `solution-space/design.md`. Agent cold read được ghi lại mọi tệp đã chạm; chạm ngoài danh sách được phép thì lần cold read đó không được tính | design constraint | K-1; R-1; cold read lần 1 (A2) | dán đoạn vào lời giao; bớt công cụ; môi trường riêng; tách tệp; ghi lại và kiểm | tách tệp cộng ghi lại và kiểm. Tên: `domain-knowledge.md`, `specification.md` + `design.md` (không thư mục), `requirements.md` | chủ dự án | 11/12/2026 |
| C-28 | Framework viết bằng Rust | design constraint | G-5; K-12; IF-9 | Rust; Python; TypeScript; Go | Rust, nếu chủ dự án thêm G-5. K-12 đúng với mọi ngôn ngữ có kiểm kiểu chặt, nên chỉ G-5 phân biệt Rust với các phương án khác | chủ dự án | 11/12/2026 |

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
| C-20 | *Advances in Computers*, `isbn-9780128151228` mục 112; *Effective Software Testing*, `isbn-9781633439931` mục 98; *Vibe Coding Architecture at Scale*, `isbn-9781808654916` mục 45; *AI-Native Software Engineering*, `oreilly-0642572352530` mục 190 |
| C-18, C-19 | *Effective Software Testing*, `isbn-9781633439931` mục 98; Hawkins 2011 qua *Cyber-Physical Systems*, `isbn-9780133416169` mục 27; DEOS, *Open Systems Dependability 2nd*, `isbn-9781498736282` mục 30; Sridharan, *Distributed Systems Observability*, `isbn-9781492033431` mục 12 |
| C-15, C-16, C-17 | *Building Evolutionary Architectures 2nd*, `isbn-9781492097532` mục 20; *Refactoring for Software Design Smells*, `isbn-9780128013977` mục 22; *Software Design in the Age of AI*, `isbn-9780138227814` mục 122; *Clean Code 2nd*, `isbn-9780135398586` mục 40; Evans, *Domain-Driven Design*, `oreilly-0321125215` mục 146 |
| C-14 | *More About Software Requirements*, `oreilly-0735622671` mục 126; *INCOSE Needs and Requirements Manual*, `isbn-9781394152742` mục 104 |
