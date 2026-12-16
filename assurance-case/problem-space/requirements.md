# Problem space: Requirements

Chỉ mô tả thế giới, không mô tả lời giải. Ở đây "phần mềm" là chính framework: thứ người dùng tải về để làm việc với agent. Thế giới gồm chủ dự án, người dùng, các agent và dự án của họ.

Viết ở bước 2, ngày 11/12/2026, từ:
- lời chủ dự án trong phiên ngày 11/12/2026;
- các dòng loại `Goal` và `Business Policy` trong `choices.md`;
- README, CLAUDE.md, `drafts/positioning-and-core.md`.

R ở mục Requirements được chủ dự án xác nhận ở bước 3, ngày 11/12/2026.

Nguồn viết tắt:
- **P** = phiên làm việc ngày 11/12/2026 với chủ dự án;
- **C-n** = dòng n trong `choices.md`;
- **N** = `drafts/positioning-and-core.md`;
- **4Ô** = tài liệu "Mô hình 4 ô quyết định khi làm việc với agent" của chủ dự án.

Problem space gồm hai tệp, tách theo người sửa (C-27):
- `requirements.md` (tệp này): Ends, Business Policies, Requirements, Scope, Glossary, Assessments (C-42). Chỉ chủ dự án đổi; CODEOWNERS khoá.
- `domain-knowledge.md`: Influencers, Domain knowledge, Phenomena, Motivating scenarios, Subdomains, Unknowns. Agent thêm, kèm evidence.

## 1. Ends

**Vision:** agent làm phần mềm mà chủ dự án không cần soát (CLAUDE.md). Tên sản phẩm: Assurance Case Framework (chủ dự án chốt ngày 11/12/2026; tên công khai, C-35).

| ID | Goal | Attributed to, date |
|---|---|---|
| G-1 | Chủ dự án tin được phần mềm agent làm ra đúng điều mình muốn mà không phải soát | chủ dự án, README mục Bài toán |
| G-2 | Người khác cũng dùng được: người lạ (lập trình viên làm một mình) tải về và tự dùng | chủ dự án, P (C-1); C-56 |
| G-3 | Dùng được cho cả dự án mới lẫn dự án đã có code | chủ dự án, P (C-2) |
| G-4 | Dùng được với nhiều loại agent, không riêng một hãng | chủ dự án, P (C-3) |
| G-5 | Chủ dự án hiểu Rust qua việc làm dự án này | chủ dự án, P (11/12/2026), lý do của C-28 |

Theo BMM, Objective phải có hạn và đo được. Dựng theo GQM, ưu tiên thước đo chủ dự án quan sát được (C-78).

| ID | Objective | Goal | Deadline | Measure | Target | Baseline |
|---|---|---|---|---|---|---|
| O-1 | Chủ dự án không còn phải tự soát | G-1 | 31/01/2027 | số lần trong tháng chủ dự án phải mở code hay hồ sơ để tự kiểm; chủ dự án tự ghi | 0 lần trong tháng 01/2027 | chưa đo |
| O-2 | Lỗi lọt qua check ít | G-1 | 31/01/2027 | số lỗi chủ dự án thấy sau merge mà check không bắt | ≤1 mỗi tháng | chưa đo |
| O-3 | Người lạ tự dùng được | G-2 | 31/03/2027 | số người lạ đi trọn `acf init` tới `acf check` xanh mà không hỏi chủ dự án | ≥1 người (≥3 ở vòng sau, hạn chưa đặt) | 0 |
| O-4 | Áp được lên dự án đã có code | G-3 | 31/03/2027 | số repo có sẵn code đã có hồ sơ và Proof 1 chạy được | ≥1 (ứng viên: bộ não) | 0 |
| O-5 | Chạy được với nhiều loại agent | G-4 | 31/03/2027 | số loại agent đã làm xong một lát mà check xanh | ≥2 | 1 (Claude Code) |
| O-6 | Chủ dự án hiểu code Rust của dự án | G-5 | 31/01/2027 | số module chủ dự án tự giải thích được mục đích mà khớp lời đoán của cold read (cũng là phép kiểm K-9) | ≥3 | 0 |

## 2. Business Policies

| ID | Business Policy | Attributed to, date |
|---|---|---|
| BP-1 | Chỉ chủ dự án được đổi Goal, Requirement, Business Policy, đặc tính kiến trúc và đánh đổi giữa chúng, và tên công khai (tên sản phẩm, tệp, thư mục người dùng thấy) | chủ dự án, README mục Ai được sửa gì; P (C-4, C-33) |
| BP-2 | Khi một điều thuộc quyền chủ dự án cần quyết, agent đưa các phương án, đánh đổi, kèm lời khuyên; chủ dự án chọn | chủ dự án, P (C-5) |
| BP-3 | Agent tự sửa lỗi của mình. Chỉ khi muốn sửa mà phải đổi điều thuộc BP-1 thì agent dừng và hỏi | chủ dự án, P (C-6) |
| BP-4 | Agent chỉ tự quyết một điều khi đưa ra được nguồn kiểm được: địa chỉ trong kho, hoặc link kèm trích nguyên văn. Không có nguồn thì hỏi | chủ dự án, P (C-9) |
| BP-5 | Khái niệm dùng thuật ngữ tiếng Anh của bộ từ vựng chuẩn; chỉ đặt mới khi không bộ nào có | chủ dự án, P (C-12) |
| BP-6 | Ý giải pháp chủ dự án đưa ra lúc nào cũng được nhận. Agent hỏi "vì sao" tới khi chạm một dòng ở problem space | chủ dự án, P (C-14) |

## 3. Requirements

Nói bằng hiện tượng ở mục Phenomena (`domain-knowledge.md`). R-1 là claim trên cùng; các R còn lại là claim con chứng cho nó.

| ID | Requirement | Confirmed by, date |
|---|---|---|
| R-1 | Chủ dự án tin được phần mềm agent làm ra đúng điều mình muốn, mà không đọc lại tài liệu hay code | chủ dự án, 11/12/2026 |
| R-2 | Điều thuộc BP-1 chỉ đổi theo lời của chủ dự án, và mỗi lần đổi để lại dấu vết (lời gốc trong sổ lời, PR) để chủ dự án thấy và hoàn lại được. Bộ check giữ điều này và cấu hình của nó không bị đổi nếu chủ dự án không duyệt (PH-2, PH-5) | chủ dự án, 11/12/2026; viết lại 15/12/2026 (C-146) |
| R-3 | Agent không tự quyết điều thuộc BP-1. Khi cần quyết, chủ dự án được hỏi kèm phương án, đánh đổi, lời khuyên (PH-7) | chủ dự án, 11/12/2026 |
| R-4 | Code, test, tài liệu không còn truy được về một R còn hiệu lực thì không nằm lại | chủ dự án, 11/12/2026 |
| R-5 | Codebase tuân thủ các architecture characteristics đã chốt | chủ dự án, 11/12/2026 (tách từ R-5 cũ) |
| R-6 | Mỗi điều agent coi là kiến thức công khai đều có nguồn, và câu dẫn khớp từng chữ với nguồn (PH-6) | chủ dự án, 11/12/2026 |
| R-7 | Người lạ, với agent loại nào cũng được, áp dụng được cho dự án mới và dự án đã có code | chủ dự án, 11/12/2026; một phần vào vòng đầu: người lạ, dự án mới, Claude Code (C-73) |
| R-8 | Codebase không có nợ kỹ thuật và không có anti-pattern | chủ dự án, 11/12/2026 (tách từ R-5 cũ) |
| R-9 | Đọc code vào hiểu được mục đích mà không cần comment (PH-9) | chủ dự án, 11/12/2026 (tách từ R-5 cũ) |
| R-10 | Mỗi quyết định thiết kế của agent ghi được vì sao chọn và cách giữ | chủ dự án, 14/12/2026 (C-128) |
| R-11 | Thành phần bị thay không nằm lại quá hạn đã định | chủ dự án, 14/12/2026 (C-128) |

## 4. Scope

- **In scope (vòng đầu):** chủ dự án dùng, với Claude Code, cho chính dự án này. Giữ quyền quyết của chủ dự án; chỉ ra R chưa có lập luận và thứ không có gốc; kiến thức công khai phải có nguồn.
- **In scope thêm (C-73, 12/12/2026):** người lạ dùng cho dự án mới, với Claude Code (một phần R-7).
- **Out of scope (vòng đầu, làm sau):** các loại agent khác, dự án đã có code (phần còn lại của R-7). Chủ dự án chốt ngày 11/12/2026; ngày 12/12/2026 chốt không thêm gì (C-62).

## 5. Glossary

Nhãn chính theo BP-5. "chưa tra" nghĩa là chưa tìm được bộ từ vựng chuẩn nào có từ này.

| prefLabel | altLabel | definition (designation) | example | Source |
|---|---|---|---|---|
| assurance case | hồ sơ đảm bảo | Chuỗi lập luận nối điều cần chứng minh với bằng chứng | một lát | Knight, `isbn-9781439862551` mục 226, 229 |
| Goal (GSN) | claim; R ở tầng trên cùng | Điều cần chứng minh, viết thành mệnh đề đúng hoặc sai | R-1 | GSN, `isbn-9781439862551` mục 229 |
| Strategy (GSN) | lập luận; S, K ⊢ R | Cách suy ra một Goal từ các Goal con và bằng chứng | | GSN, như trên |
| Solution (GSN) | bằng chứng; evidence | Bằng chứng, ví dụ kết quả kiểm | phép kiểm xanh | GSN, như trên |
| domain knowledge | K; quy luật môi trường; Context, Assumption (GSN) | Điều luôn đúng về môi trường, kể cả hành vi người và agent | K-1 | Zave và Jackson 1997 (`isbn-9781000593815` mục 45) |
| owner | chủ dự án | Người duy nhất được đổi những điều ở BP-1 | | coined; ≠ product owner (Scrum): product owner xếp ưu tiên backlog, không đặt mục tiêu (Robertson, *Mastering the Requirements Process 4th*, `isbn-9780137969647` mục 70, tra 12/12/2026) |
| choice | lựa chọn; `schema:ChooseAction` | Một lần chủ dự án chọn giữa các phương án | C-1 | https://schema.org/ChooseAction: "The act of expressing a preference from a set of options or a large or unbounded set of choices/options."; tra 11/12/2026 |
| recommendation | lời khuyên; `schema:Recommendation` | Đề xuất của agent về phương án nên chọn; không phải lựa chọn | | https://schema.org/Recommendation: "Recommendation is a type of Review that suggests or proposes something as the best option or best course of action."; tra 11/12/2026 |
| design constraint | ràng buộc thiết kế | Ý giải pháp đưa vào như một yêu cầu; nên kèm lý do | C-7 | Wiegers, `oreilly-0735622671` mục 126; INCOSE `isbn-9781394152742` mục 104 |
| rationale | vì sao; lý do | Câu nói vì sao một yêu cầu hay ràng buộc tồn tại | cột Rationale của `choices.md` | như trên |
| architecture characteristic | đặc tính kiến trúc | Điều phần mềm phải có mà không trực tiếp thuộc chức năng nghiệp vụ, như dễ bảo trì, dễ kiểm | | FoSA 2nd, `isbn-9781098175504` mục 37, 43 |
| fitness function | | Phép kiểm cho biết thiết kế gần mục tiêu kiến trúc tới đâu | | `isbn-9781098112226` mục 26; `isbn-9781492097532` mục 20 |
| vertical slice | lát | Một phần việc cắt dọc từ yêu cầu tới code, làm ra đúng một assurance case | | `isbn-9780133375640` mục 115; `isbn-9780134191164` mục 96 |
| trace | gốc; truy gốc | Liên kết từ một dòng phía sau (code, SR, quyết định) về dòng nó dựa vào, nối tới một R hay một Goal | cột Trace của SR | `schema:isBasedOn` (https://schema.org/isBasedOn), như `vocabulary.md` |
| reference corpus | bộ não sách; kho nguồn | Các văn bản công khai agent đọc nguyên văn làm nguồn cho ô ① và ② | bộ não | corpus: *Natural Language Annotation for Machine Learning*, `isbn-9781449332693` mục 12; tên ghép đặt mới (C-66) |
| installation | cài đặt | Đưa `acf` tới máy người dùng và dựng hồ sơ ban đầu để dùng được | `cargo install`, `acf init` | `oreilly-0672321823` mục 21 đoạn 1, mục 26 đoạn 1 (installation of software), agent `kiem_doan` khớp 14/12/2026 |
| public / private, fact / choice | ô ①②③④ | Hai trục chia khoảng trống thông tin: công khai hay riêng, sự thật hay lựa chọn | | 4Ô; đặt mới |
| change proposal | đề xuất thay đổi; pull request (GitHub); merge request (GitLab) | Một thay đổi đưa vào nhánh chính để duyệt trước khi gộp | một PR trên GitHub | coined (C-158): sách dùng "pull request" làm từ chung và coi "merge request" là tên của GitLab cho cùng việc, `isbn-9781633438125` mục 37 đoạn 3 |
| owner approval | lượt chốt của chủ dự án | Lượt duyệt của chủ dự án trên đúng một phiên bản (commit) của một change proposal; phiên bản mới thì lượt cũ không còn tính | lượt APPROVED của chủ dự án trên head của PR | coined (C-158); gần với lượt duyệt bị gỡ khi có commit mới, `isbn-9781801813358` mục 573 đoạn 1 |
| direct push | đẩy thẳng | Thay đổi vào nhánh chính không qua change proposal | push lên `master` | `isbn-9781836206057` mục 164 đoạn 1 |
| trust root | gốc tin cậy | Nghĩa riêng của ACF: nhóm tệp mà bước kiểm dựa vào (cấu hình `acf`, bước CI, danh sách code owner); sửa cần owner approval. Khác "root of trust" trong bảo mật (điểm neo của chuỗi bảo mật): trust root của ACF là một nhóm tệp trong repo, không phải thành phần hay khoá neo một chuỗi mật mã | `acf.toml`, `.github/`, `acf/guard/` | nghĩa riêng (C-158); "root of trust": `isbn-9781394254699` mục 332 đoạn 1 |
| code owner | người giữ tệp | Người phải duyệt thay đổi chạm vào một nhóm tệp | dòng `/acf.toml @chủ-dự-án` trong CODEOWNERS | `isbn-9781633438781` mục 191 đoạn 2; `isbn-9781801813358` mục 470 |
| code hosting | lưu trữ mã | Nơi giữ nhánh chính, nhận change proposal, ghi lượt duyệt, chạy bước kiểm (SD-8) | GitHub, GitLab | `isbn-9781491911204` mục 199 đoạn 1; `isbn-9781484258507` mục 39 đoạn 1 |

## 6. Assessments

Đánh giá một Influencer (ở `domain-knowledge.md`) ảnh hưởng tới Ends ra sao. Agent đề xuất qua PR, chủ dự án duyệt (C-42).

| ID | Influencer | Affects Ends | Judgment | Potential Impact | Attributed to, date |
|---|---|---|---|---|---|
| AS-1 | IF-1, IF-4 | G-1 | Agent lấy cách làm phổ biến lấp vào chỗ chủ dự án lẽ ra phải chọn; phần mềm đúng theo lời agent hiểu, sai ý chủ dự án | Risk | chủ dự án, P ("sợ agent tự quyết thay anh"); N mục 7.1 |
| AS-2 | IF-2 | G-1 | Rác tích tụ làm codebase khó hiểu, và chủ dự án không soát nên không ai dọn | Risk | chủ dự án, P ("sợ rác tích tụ") |
| AS-3 | IF-7 | G-2 | Nếu chỉ dùng được khi có bộ não thì người lạ không dùng được | Risk | agent, P; chủ dự án chọn hướng ở C-9 |
