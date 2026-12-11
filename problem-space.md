# Problem space: Assurance Case Framework

Chỉ mô tả thế giới, không mô tả lời giải. Ở đây "phần mềm" là chính framework: thứ người dùng tải về để làm việc với agent. Thế giới gồm chủ dự án, người dùng, các agent và dự án của họ.

Viết ở bước 2, ngày 11/12/2026, từ:
- lời chủ dự án trong phiên ngày 11/12/2026;
- các dòng loại `Goal` và `Business Policy` trong `choices.md`;
- README, CLAUDE.md, `drafts/positioning-and-core.md`.

R ở mục 6 được chủ dự án xác nhận ở bước 3, ngày 11/12/2026.

Nguồn viết tắt:
- **P** = phiên làm việc ngày 11/12/2026 với chủ dự án;
- **C-n** = dòng n trong `choices.md`;
- **N** = `drafts/positioning-and-core.md`;
- **4Ô** = tài liệu "Mô hình 4 ô quyết định khi làm việc với agent" của chủ dự án.

## 1. Ends

**Vision:** agent làm phần mềm mà chủ dự án không cần soát (CLAUDE.md; tên framework chốt ngày 11/12/2026).

| ID | Goal | Attributed to, date |
|---|---|---|
| G-1 | Chủ dự án tin được phần mềm agent làm ra đúng điều mình muốn mà không phải soát | chủ dự án, README mục Bài toán |
| G-2 | Người khác cũng dùng được: người lạ tải về và tự dùng | chủ dự án, P (C-1) |
| G-3 | Dùng được cho cả dự án mới lẫn dự án đã có code | chủ dự án, P (C-2) |
| G-4 | Dùng được với nhiều loại agent, không riêng một hãng | chủ dự án, P (C-3) |

Chưa có Objective nào. Theo BMM, Objective phải có hạn và đo được. Đưa vào mục 11.

## 2. Influencers and Assessments

| ID | Influencer | Internal / External | Category (BMM) | Attributed to, date |
|---|---|---|---|---|
| IF-1 | Agent có thể quyết những điều lẽ ra chủ dự án quyết: tên, phạm vi, cách làm | external | Technology | chủ dự án, P; MS-1 |
| IF-2 | Khi phương án đổi, code, test và tài liệu cũ vẫn nằm lại | external | Issue | 4Ô (hiện tượng 2, 3); chủ dự án, P |
| IF-3 | Chủ dự án giữ phần phân tích nghiệp vụ (quan trọng nhất), phân tích nguồn lực, quyết định kiến trúc, và theo sát nhu cầu khách | internal | Management Prerogative | chủ dự án, P |
| IF-4 | Mô hình ngôn ngữ chọn câu trả lời có xác suất cao nhất, tức cách làm phổ biến | external | Technology | *Fundamentals of Software Architecture 2nd*, `isbn-9781098175504` mục 215 |
| IF-5 | Có nhiều loại agent viết code, mỗi loại có cách gắn thêm phép kiểm riêng | external | Technology | chủ dự án, P; `isbn-9781807782771` mục 64 |
| IF-6 | Hôm nay chủ dự án kiểm việc của agent bằng cách chạy thử sản phẩm, hỏi lại agent, hoặc nhờ một agent khác soát | internal | Habit | chủ dự án, P |
| IF-7 | Chủ dự án có một kho sách tra được nguyên văn (bộ não). Người dùng khác không có kho này | internal | Resource | CLAUDE.md; chủ dự án, P |
| IF-8 | Sách có bản quyền: không đưa nguyên văn sách vào repo công khai | external | Regulation | CLAUDE.md |

| ID | Influencer | Affects Ends | Judgment | Potential Impact | Attributed to, date |
|---|---|---|---|---|---|
| AS-1 | IF-1, IF-4 | G-1 | Agent lấy cách làm phổ biến lấp vào chỗ chủ dự án lẽ ra phải chọn; phần mềm đúng theo lời agent hiểu, sai ý chủ dự án | Risk | chủ dự án, P ("sợ agent tự quyết thay anh"); N mục 7.1 |
| AS-2 | IF-2 | G-1 | Rác tích tụ làm codebase khó hiểu, và chủ dự án không soát nên không ai dọn | Risk | chủ dự án, P ("sợ rác tích tụ") |
| AS-3 | IF-7 | G-2 | Nếu chỉ dùng được khi có bộ não thì người lạ không dùng được | Risk | agent, P; chủ dự án chọn hướng ở C-9 |

## 3. Business Policies

| ID | Business Policy | Attributed to, date |
|---|---|---|
| BP-1 | Chỉ chủ dự án được đổi Goal, Requirement, Business Policy, đặc tính kiến trúc và đánh đổi giữa chúng | chủ dự án, README mục Ai được sửa gì; P (C-4) |
| BP-2 | Khi một điều thuộc quyền chủ dự án cần quyết, agent đưa các phương án, đánh đổi, kèm lời khuyên; chủ dự án chọn | chủ dự án, P (C-5) |
| BP-3 | Agent tự sửa lỗi của mình. Chỉ khi muốn sửa mà phải đổi điều thuộc BP-1 thì agent dừng và hỏi | chủ dự án, P (C-6) |
| BP-4 | Agent chỉ tự quyết một điều khi đưa ra được nguồn kiểm được: địa chỉ trong kho, hoặc link kèm trích nguyên văn. Không có nguồn thì hỏi | chủ dự án, P (C-9) |
| BP-5 | Khái niệm dùng thuật ngữ tiếng Anh của bộ từ vựng chuẩn; chỉ đặt mới khi không bộ nào có | chủ dự án, P (C-12) |
| BP-6 | Ý giải pháp chủ dự án đưa ra lúc nào cũng được nhận. Agent hỏi "vì sao" tới khi chạm một dòng ở problem space | chủ dự án, P (C-14) |

## 4. Domain knowledge

**Actors:**
- Chủ dự án: một người, làm việc cùng agent.
- Người dùng: người lạ (G-2), chưa biết là ai (mục 11).

**As-is process** (chủ dự án, P):
1. Chủ dự án kể việc cần làm.
2. Agent viết tài liệu và code.
3. Chủ dự án kiểm bằng chạy thử, hỏi lại agent, hoặc nhờ agent khác soát (IF-6).
4. Không có bước nào máy kiểm xem phần mềm có đúng ý chủ dự án không.

| ID | Domain knowledge | Evidence | Verified by, date | Used by R | Re-verification |
|---|---|---|---|---|---|
| K-1 | Agent không tất định: cùng một yêu cầu, có lần agent bỏ qua bước kiểm được dặn | tra | *Building the Agentic Software Factory*, `isbn-9781807782771` mục 64, agent tra 11/12/2026 | R-2, R-3, R-4, R-9 | kiểm lại khi đổi model hay phiên bản agent; theo dõi nhật ký phiên (số lần bỏ bước kiểm) |
| K-2 | Agent chạy bằng tài khoản và khoá của người dùng thì làm được mọi việc người dùng làm được, kể cả việc dùng làm dấu duyệt | lộ ra khi hỏi vì sao cho C-8; đo | agent đo 11/12/2026: agent đang chạy bằng tài khoản `quangman2211` của chủ dự án, quyền admin trên repo, và đã commit, push bằng danh tính đó. Máy còn đăng nhập sẵn một tài khoản công ty, agent đổi sang được bằng một lệnh. **Đúng.** Cùng ngày agent chuyển sang bot `quangman-agent` (C-21): quyền push, không admin (đọc lời mời của repo bị từ chối 403); git push dùng tài khoản `gh` đang chọn; commit trong worktree mang tên bot. Hai tài khoản kia vẫn đăng nhập (C-22), nên K-2 vẫn đúng: xem KL-8 | R-2 | đo khi có tài khoản riêng cho agent; kiểm lại khi đổi quyền trên GitHub |
| K-3 | Chủ dự án thường có sẵn ý giải pháp từ sớm, trước khi problem space xong | MS-2; tra | *More About Software Requirements*, `oreilly-0735622671` mục 126, agent tra 11/12/2026 | R-1 | theo dõi `choices.md`: số design constraint đến trước bước 3 |
| K-4 | Không có bối cảnh riêng của chủ dự án thì mô hình ngôn ngữ không chọn đúng đánh đổi kiến trúc; nó liệt kê đánh đổi được | tra | `isbn-9781098175504` mục 215, agent tra 11/12/2026 | R-3 | kiểm lại khi đổi model |
| K-5 | Chủ dự án không đọc lại tài liệu hay code agent viết | chủ dự án, README mục Bài toán | chủ dự án nói | R-1 | chủ dự án báo khi thói quen đổi |
| K-6 | Người được đưa một đề xuất trông hợp lý thường gật mà không kiểm (automation bias) | 4Ô (hiện tượng 4); N mục 7.3 | **chưa tra** | R-3 | theo dõi `choices.md`: tỉ lệ lựa chọn trùng `Recommendation` |
| K-7 | Phép kiểm gắn vào git ở máy người làm thì bỏ qua được, và không chạy nếu chưa cài | tra | `isbn-9781807782771` mục 64, agent tra 11/12/2026 | R-2 | kiểm lại khi đổi công cụ hook hay CI |
| K-8 | Chỗ chung chỉ nhận thay đổi đi qua cổng merge; chỉ danh tính có quyền quản trị mới vượt được cổng | lộ ra khi viết Argument cho R-2; đo; tra | agent đo 11/12/2026: nhánh `master` không được bảo vệ; repo private trên gói miễn phí không bật được branch protection hay ruleset (GitHub trả 403).. Repo đổi public ngày 11/12/2026 (C-23). Cùng ngày bật bảo vệ `master` theo `.github/branch-protection.json` (áp cả cho admin, cấm force push, tệp trong `.github/CODEOWNERS` cần chủ dự án duyệt); agent thử đẩy thẳng bằng danh tính admin thì bị từ chối (GH006). **Đúng, trừ check bắt buộc:** chưa có check nào được bắt buộc vì `checks/` chưa có mã Kể cả khi có cổng, danh tính có quyền vượt vẫn đi được "cửa hông" (*Cybersecurity & AI Auditing*, `isbn-9781807603717` mục 147) | R-2 | kiểm lại khi đổi quyền hay cấu hình repo |
| K-9 | Một agent mới, không có comment, đoán đúng mục đích của code thì chủ dự án đọc code đó cũng hiểu | lộ ra khi viết Argument cho R-9 | **chưa kiểm, chưa tra** | R-9 | so lời đoán của cold read với nhận xét của chủ dự án trên vài module |
| K-10 | Nợ kỹ thuật gồm các loại code debt, design debt, test debt, documentation debt | tra | *Refactoring for Software Design Smells*, `isbn-9780128013977` mục 22, agent tra 11/12/2026. Sách gọi đây là các loại **đã biết**, không nói là đủ | R-8 | kiểm lại khi gặp một dạng nợ không thuộc bốn loại |
| K-11 | Chủ dự án có kho nguồn tra được nguyên văn và kiểm được câu trích | chủ dự án, P (IF-7) | agent dùng trong phiên 11/12/2026 | R-6 | kiểm lại khi bộ não đổi phiên bản |

## 5. Phenomena

| ID | Phenomenon | Control |
|---|---|---|
| PH-1 | Chủ dự án nảy ra một mong muốn hay một lựa chọn | environment-controlled, hidden |
| PH-2 | Chủ dự án ghi lại lựa chọn | environment-controlled, shared |
| PH-3 | Agent ghi hoặc sửa một tệp | environment-controlled, shared |
| PH-4 | Agent đưa thay đổi vào chỗ chung (commit, merge) | environment-controlled, shared |
| PH-5 | Chủ dự án duyệt một thay đổi | environment-controlled, shared |
| PH-6 | Agent dẫn một nguồn để làm căn cứ | environment-controlled, shared |
| PH-7 | Agent hỏi chủ dự án một câu cần quyết | environment-controlled, shared |
| PH-8 | Kết quả kiểm được báo ra: đạt hay không, vì sao | machine-controlled |
| PH-9 | Chủ dự án hiểu, hay không hiểu, mục đích của một phần code khi đọc vào | environment-controlled, hidden |
| PH-10 | Một lần ghi tệp hay một lần merge bị từ chối | machine-controlled |

| Phenomenon | Needed from owner or user | Available |
|---|---|---|
| PH-4, PH-5 | Một danh tính riêng cho agent, khác danh tính người dùng (theo K-2) | chưa |
| PH-6 | Một kho nguồn tra được nguyên văn; với chủ dự án là bộ não | chủ dự án có; người dùng khác chưa |

## 6. Requirements

Nói bằng hiện tượng ở mục 5. R-1 là claim trên cùng; các R còn lại là claim con chứng cho nó.

| ID | Requirement | Confirmed by, date |
|---|---|---|
| R-1 | Chủ dự án tin được phần mềm agent làm ra đúng điều mình muốn, mà không đọc lại tài liệu hay code | chủ dự án, 11/12/2026 |
| R-2 | Điều thuộc BP-1 không bị đổi nếu chủ dự án không tự đổi hay không duyệt (PH-2, PH-5) | chủ dự án, 11/12/2026 |
| R-3 | Agent không tự quyết điều thuộc BP-1. Khi cần quyết, chủ dự án được hỏi kèm phương án, đánh đổi, lời khuyên (PH-7) | chủ dự án, 11/12/2026 |
| R-4 | Code, test, tài liệu không còn truy được về một R còn hiệu lực thì không nằm lại | chủ dự án, 11/12/2026 |
| R-5 | Codebase tuân thủ các architecture characteristics đã chốt | chủ dự án, 11/12/2026 (tách từ R-5 cũ) |
| R-6 | Mỗi điều agent coi là kiến thức công khai đều có nguồn, và câu dẫn khớp từng chữ với nguồn (PH-6) | chủ dự án, 11/12/2026 |
| R-7 | Người lạ, với agent loại nào cũng được, áp dụng được cho dự án mới và dự án đã có code | chủ dự án, 11/12/2026; làm sau vòng đầu (xem Scope) |
| R-8 | Codebase không có nợ kỹ thuật và không có anti-pattern | chủ dự án, 11/12/2026 (tách từ R-5 cũ) |
| R-9 | Đọc code vào hiểu được mục đích mà không cần comment (PH-9) | chủ dự án, 11/12/2026 (tách từ R-5 cũ) |

## 7. Motivating scenarios and competency questions

| ID | Scenario (date, source) | Expected solution |
|---|---|---|
| MS-1 | Agent tự đặt tên thư mục, chủ dự án nhắc "Anh chưa chốt tên mà" (CLAUDE.md, chưa có ngày) | Tên là lựa chọn của chủ dự án; agent chỉ đưa phương án |
| MS-2 | 11/12/2026, P: trước khi có problem space, chủ dự án đã chọn máy chặn, tài khoản bot, kho lai | Ý giải pháp được ghi lại, phân loại, và truy về problem space; không bị gạt đi |
| MS-3 | 11/12/2026, P: chủ dự án kiểm việc của agent bằng cách nhờ một agent khác soát | Không phải nhờ ai soát mà vẫn tin được |
| MS-4 | 4Ô: đổi phương án, code cũ còn lại; test phình ra (chưa có ngày cụ thể) | Thứ không còn gốc thì bị chỉ ra |

| ID | Scenario | Question | Input | Expected answer | Tier | Confirmed by |
|---|---|---|---|---|---|---|
| CQ-1 | MS-1 | Điều này ai được quyết? | Một điều cần quyết, ví dụ tên thư mục | Chủ dự án | 1 | chưa có |
| CQ-2 | MS-4 | Dòng này truy về R nào còn hiệu lực? | Một tệp, test hay dòng tài liệu | Mã R, hoặc "không có gốc" | 1 | chưa có |
| CQ-3 | MS-2 | Lựa chọn này thuộc loại nào, và vì sao? | Một dòng trong `choices.md` | Loại, cùng dòng problem space mà nó truy về | 2 (dùng CQ-2) | chưa có |
| CQ-4 | MS-3 | R nào chưa có lập luận, hoặc lập luận dựa vào K chưa kiểm? | Toàn bộ hồ sơ của một lát | Danh sách R thiếu lập luận; danh sách K chưa kiểm | 2 | chưa có |
| CQ-5 | MS-1 | Vi phạm này agent tự sửa được, hay phải hỏi chủ dự án? | Một vi phạm | "Tự sửa" hoặc "hỏi", kèm dòng BP-1 bị chạm | 2 (dùng CQ-1) | chưa có |

## 8. Scope

- **In scope (vòng đầu):** chủ dự án dùng, với Claude Code, cho chính dự án này. Giữ quyền quyết của chủ dự án; chỉ ra R chưa có lập luận và thứ không có gốc; kiến thức công khai phải có nguồn.
- **Out of scope (vòng đầu, làm sau):** người lạ dùng, các loại agent khác, dự án đã có code (R-7). Chủ dự án chốt ngày 11/12/2026.

## 9. Glossary

Nhãn chính theo BP-5. "chưa tra" nghĩa là chưa tìm được bộ từ vựng chuẩn nào có từ này.

| prefLabel | altLabel | definition (designation) | example | Source |
|---|---|---|---|---|
| assurance case | hồ sơ đảm bảo | Chuỗi lập luận nối điều cần chứng minh với bằng chứng | một lát | Knight, `isbn-9781439862551` mục 226, 229 |
| Goal (GSN) | claim; R ở tầng trên cùng | Điều cần chứng minh, viết thành mệnh đề đúng hoặc sai | R-1 | GSN, `isbn-9781439862551` mục 229 |
| Strategy (GSN) | lập luận; S, K ⊢ R | Cách suy ra một Goal từ các Goal con và bằng chứng | | GSN, như trên |
| Solution (GSN) | bằng chứng; evidence | Bằng chứng, ví dụ kết quả kiểm | phép kiểm xanh | GSN, như trên |
| domain knowledge | K; quy luật môi trường; Context, Assumption (GSN) | Điều luôn đúng về môi trường, kể cả hành vi người và agent | K-1 | Zave và Jackson 1997 (`isbn-9781000593815` mục 45) |
| owner | chủ dự án | Người duy nhất được đổi những điều ở BP-1 | | chưa tra |
| choice | lựa chọn; `schema:ChooseAction` | Một lần chủ dự án chọn giữa các phương án | C-1 | schema.org, tra 11/12/2026 |
| recommendation | lời khuyên; `schema:Recommendation` | Đề xuất của agent về phương án nên chọn; không phải lựa chọn | | schema.org, tra 11/12/2026 |
| design constraint | ràng buộc thiết kế | Ý giải pháp đưa vào như một yêu cầu; nên kèm lý do | C-7 | Wiegers, `oreilly-0735622671` mục 126; INCOSE `isbn-9781394152742` mục 104 |
| rationale | vì sao; lý do | Câu nói vì sao một yêu cầu hay ràng buộc tồn tại | cột Rationale của `choices.md` | như trên |
| architecture characteristic | đặc tính kiến trúc | Điều phần mềm phải có mà không trực tiếp thuộc chức năng nghiệp vụ, như dễ bảo trì, dễ kiểm | | FoSA 2nd, `isbn-9781098175504` mục 37, 43 |
| fitness function | | Phép kiểm cho biết thiết kế gần mục tiêu kiến trúc tới đâu | | `isbn-9781098112226` mục 26; `isbn-9781492097532` mục 20 |
| vertical slice | lát | Một phần việc cắt dọc từ yêu cầu tới code, làm ra đúng một assurance case | | `isbn-9780133375640` mục 115; `isbn-9780134191164` mục 96 |
| public / private, fact / choice | ô ①②③④ | Hai trục chia khoảng trống thông tin: công khai hay riêng, sự thật hay lựa chọn | | 4Ô; đặt mới |

## 10. Subdomains

Chưa làm. Làm sau khi R được xác nhận ở bước 3.

## 11. Unknowns

| Unknown (TBD/TBR) | Answered by |
|---|---|
| Objective: đo G-1 tới G-4 bằng gì, mức nào, hạn nào | chủ dự án |
| Người dùng ngoài (G-2) là ai: lập trình viên một mình, đội, người không biết code | chủ dự án |
| Out of scope ngoài R-7 còn gồm gì | chủ dự án |
| R-5: những architecture characteristics nào được chốt, và đánh đổi giữa chúng (cách đo đã chọn ở C-15) | chủ dự án chọn; agent đưa phương án kèm nguồn |
| R-8: luật cụ thể cho từng loại nợ trong C-16 (công cụ lint, danh sách design smell) | agent đề xuất kèm nguồn; chủ dự án duyệt nếu chạm đánh đổi |
| Các quy tắc làm việc trong CLAUDE.md (tiếng Việt, sơ đồ là SVG, dẫn nguồn bộ não, commit khi được yêu cầu) có là Business Policy của sản phẩm, hay chỉ của repo này | chủ dự án |
| Sự thật riêng của chính dự án này (ô ③): nguồn lực, thời gian, hạ tầng | chủ dự án |
| K-2: kiểm xem agent chạy bằng tài khoản của người dùng có tự duyệt được thay đổi hay không | agent, đo |
| K-6: tra nguồn cho automation bias | agent, tra |
| K-8: thêm check bắt buộc vào bảo vệ nhánh khi `checks/` có mã (SR-1) | agent, bước 7 |
| C-22 chưa truy về dòng nào ở problem space: vì sao giữ token `gh` của chủ dự án trên máy chạy agent | chủ dự án |
| K-9: agent mới đoán đúng mục đích có nghĩa là chủ dự án hiểu không | chủ dự án nhận xét vài module; agent tra |
| "owner" có trong bộ từ vựng chuẩn nào không | agent, tra |
| Kết quả đúng của CQ-1 tới CQ-5 chưa có lời chủ dự án xác nhận | chủ dự án |
| Bản nháp mục 2 (định vị), mục 3 (lõi) và mục 7 (ghép 4 ô) chưa chốt; problem space này đã dùng một phần mục 7 | chủ dự án |
