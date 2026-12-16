# Problem space: Domain knowledge

Phần agent thêm và sửa của problem space, kèm evidence. Phần của chủ dự án (Ends, Assessments, Business Policies, Requirements, Scope, Glossary) ở `requirements.md` (C-27, C-42). Nguồn viết tắt như ở `requirements.md`.

## 1. Influencers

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
| IF-9 | Ngành phần mềm đang dịch chuyển dần sang Rust | external | Technology | chủ dự án, P (11/12/2026); tra: *Rust for C++ Developers*, `isbn-9781836206514` mục 17 (Rust vào nhân Linux cuối 2022, nhân Windows 2023, sau Android), mục 19 (Microsoft, Google, Mozilla đầu tư vì khoảng 70% lỗi nặng do an toàn bộ nhớ); *Rust Web Programming 3rd*, `isbn-9781835887769` mục 9 (Nhà Trắng năm 2024 khuyên Rust thay C, C++), agent tra 12/12/2026. Nguồn cho thấy các hãng lớn đang đưa Rust vào, không có số đo tỉ lệ toàn ngành |

## 2. Domain knowledge

**Actors:**
- Chủ dự án: một người, làm việc cùng agent.
- Người dùng: người lạ (G-2), chưa biết là ai (mục Unknowns).

**As-is process** (chủ dự án, P):
1. Chủ dự án kể việc cần làm.
2. Agent viết tài liệu và code.
3. Chủ dự án kiểm bằng chạy thử, hỏi lại agent, hoặc nhờ agent khác soát (IF-6).
4. Không có bước nào máy kiểm xem phần mềm có đúng ý chủ dự án không.

**Thời gian và ngân sách** (ô ③; chủ dự án, 12/12/2026): chủ dự án dành trên 15 giờ mỗi tuần; ngân sách cho agent không giới hạn riêng (trong gói đang có).

| ID | Domain knowledge | Quadrant | Evidence | Verified by, date | Used by R | Re-verification |
|---|---|---|---|---|---|---|
| K-1 | Agent không tất định: cùng một yêu cầu, có lần agent bỏ qua bước kiểm được dặn | ① | tra | *Building the Agentic Software Factory*, `isbn-9781807782771` mục 64, agent tra 11/12/2026 | R-2, R-4, R-5, R-10 | kiểm lại khi đổi model hay phiên bản agent; theo dõi nhật ký phiên (số lần bỏ bước kiểm) |
| K-2 | Agent chạy bằng tài khoản và khoá của người dùng thì làm được mọi việc người dùng làm được, kể cả việc dùng làm dấu duyệt | ① | lộ ra khi hỏi vì sao cho C-8; đo | agent đo 11/12/2026: agent đang chạy bằng tài khoản `quangman2211` của chủ dự án, quyền admin trên repo, và đã commit, push bằng danh tính đó. Máy còn đăng nhập sẵn một tài khoản công ty, agent đổi sang được bằng một lệnh. **Đúng.** Cùng ngày agent chuyển sang bot `quangman-agent` (C-21): quyền push, không admin (đọc lời mời của repo bị từ chối 403); git push dùng tài khoản `gh` đang chọn; commit trong worktree mang tên bot. Hai tài khoản kia vẫn đăng nhập (C-22), nên K-2 vẫn đúng: xem KL-8 | R-2 | đo khi có tài khoản riêng cho agent; kiểm lại khi đổi quyền trên GitHub |
| K-3 | Chủ dự án thường có sẵn ý giải pháp từ sớm, trước khi problem space xong | ① | MS-2; tra | *More About Software Requirements*, `oreilly-0735622671` mục 126, agent tra 11/12/2026 | không có (căn cứ của C-14) | theo dõi `choices.md`: số design constraint đến trước bước 3 |
| K-4 | Không có bối cảnh riêng của chủ dự án thì mô hình ngôn ngữ không chọn đúng đánh đổi kiến trúc; nó liệt kê đánh đổi được | ① | tra | `isbn-9781098175504` mục 215, agent tra 11/12/2026 | R-3 | kiểm lại khi đổi model |
| K-5 | Chủ dự án không đọc lại tài liệu hay code agent viết | ③ | chủ dự án, README mục Bài toán | chủ dự án nói, ghi vào repo ngày 11/12/2026 (commit 592682d) | R-1 | chủ dự án báo khi thói quen đổi |
| K-6 | Người được đưa một đề xuất trông hợp lý thường gật mà không kiểm (automation bias) | ① | 4Ô (hiện tượng 4); N mục 7.3; tra | *The Persuasive Agent*, `isbn-9798868833175` mục 144 (định nghĩa; đoạn 2 dẫn Klingbeil et al. 2024: người dùng dựa vào lời khuyên của AI cả khi nó hết đáng tin); *Human Factors in Cybersecurity*, `isbn-9781806118335` mục 69, agent tra 12/12/2026 | không có (căn cứ của KL-5) | theo dõi `choices.md`: tỉ lệ lựa chọn trùng `Recommendation` |
| K-7 | Phép kiểm gắn vào git ở máy người làm thì bỏ qua được, và không chạy nếu chưa cài | ① | tra | `isbn-9781807782771` mục 64, agent tra 11/12/2026 | R-2 | kiểm lại khi đổi công cụ hook hay CI |
| K-8 | Chỗ chung chỉ nhận thay đổi đi qua cổng merge; chỉ danh tính có quyền quản trị mới vượt được cổng | ① | lộ ra khi viết Argument cho R-2; đo; tra | agent đo 11/12/2026: nhánh `master` không được bảo vệ; repo private trên gói miễn phí không bật được branch protection hay ruleset (GitHub trả 403).. Repo đổi public ngày 11/12/2026 (C-23). Cùng ngày bật bảo vệ `master` theo `.github/branch-protection.json` (áp cả cho admin, cấm force push, tệp trong `.github/CODEOWNERS` cần chủ dự án duyệt); agent thử đẩy thẳng bằng danh tính admin thì bị từ chối (GH006). **Đúng, trừ check bắt buộc:** chưa có check nào được bắt buộc vì `checks/` chưa có mã Kể cả khi có cổng, danh tính có quyền vượt vẫn đi được "cửa hông" (*Cybersecurity & AI Auditing*, `isbn-9781807603717` mục 147) Ngày 11/12/2026, sau khi bật ba check bắt buộc (PR #7): PR #8 chạm `choices.md`, ba check xanh, không có duyệt của chủ dự án; bot `gh pr merge` bị từ chối ("base branch policy prohibits the merge"). **Đúng** | R-2, R-7 | kiểm lại khi đổi quyền hay cấu hình repo |
| K-9 | Một agent mới, không có comment, đoán đúng mục đích của code thì chủ dự án đọc code đó cũng hiểu | ③ | lộ ra khi viết Argument cho R-9 | **chưa kiểm**: kiểm bằng O-6 (C-78), hạn 31/01/2027 | R-9 | so lời đoán của cold read với nhận xét của chủ dự án trên vài module |
| K-10 | Nợ kỹ thuật gồm các loại code debt, design debt, test debt, documentation debt | ① | tra | *Refactoring for Software Design Smells*, `isbn-9780128013977` mục 22, agent tra 11/12/2026. Sách gọi đây là các loại **đã biết**, không nói là đủ | R-8 | kiểm lại khi gặp một dạng nợ không thuộc bốn loại |
| K-11 | Chủ dự án có kho nguồn tra được nguyên văn và kiểm được câu trích | ③ | chủ dự án, P (IF-7) | agent dùng trong phiên 11/12/2026 | R-6 | kiểm lại khi bộ não đổi phiên bản |
| K-12 | Với code do AI viết, biên dịch sạch hoặc kiểm kiểu chặt là cổng rẻ mà cho tín hiệu cao nhất | ① | tra | *AI-Native Software Engineering*, `oreilly-0642572352530` mục 188, agent tra 11/12/2026. Sách nói chung cho ngôn ngữ có trình biên dịch hoặc kiểm kiểu chặt, không riêng Rust | không có (căn cứ của C-28) | kiểm lại khi đổi model hay đổi ngôn ngữ |
| K-13 | Chủ dự án làm một mình: không có người thứ hai duyệt hay soát | ③ | lộ ra từ CODEOWNERS, lịch sử PR; C-63 | agent ghi, chủ dự án nhận ở C-63 ngày 12/12/2026 | không có (căn cứ của C-56, C-63) | chủ dự án báo khi có thêm người |
| K-14 | Hạ tầng của dự án: repo public trên GitHub gói miễn phí, CI chạy GitHub Actions, máy chạy agent là Windows | ③ | lộ ra khi làm (K-8, C-23); C-63 | agent ghi, chủ dự án nhận ở C-63 ngày 12/12/2026 | không có (căn cứ của C-63) | chủ dự án báo khi đổi hạ tầng |
| K-15 | Lệnh `cargo install` cài một crate có binary target thành chương trình chạy được, đặt ở thư mục bin của nơi cài (mặc định `$HOME/.cargo/bin` khi cài Rust bằng rustup). Cài thẳng từ một repo git (`--git <repo>`, kèm tên gói và `--bin`) cũng được, và bản build thấy các tệp khác của repo | ① | tra; đo | *The Rust Programming Language, 3rd Edition*, `oreilly-0642572230241` mục 260 đoạn 1, agent tra 12/12/2026. Phần `--git` agent đo 12/12/2026: `cargo install --git <repo> --branch sl1-acf checks --bin acf` vào một thư mục trống, `acf --version`, `acf init`, `acf check` chạy, mẫu nằm sẵn trong bản build | R-7 | kiểm lại khi đổi cách phát hành (SL-2) |
| K-16 | GitHub tìm một Action qua tệp `action.yml` (tên không đổi được), nằm ở gốc repo hay trong một thư mục; workflow ở repo khác gọi được Action đó bằng cú pháp trỏ tới repo trên github.com | ① | tra | *GitHub Actions in Action*, `isbn-9781633437302` mục 68 đoạn 1; *Learning GitHub Actions*, `isbn-9781098131067` mục 106 đoạn 12, agent tra 12/12/2026 | R-7 | kiểm lại khi GitHub đổi cách gọi Action |
| K-17 | Tệp chạy Rust gói sẵn mọi phụ thuộc Rust, trừ thư viện C runtime; trên Windows và macOS, phát hành tệp chạy dựng sẵn liên kết với C runtime của hệ điều hành là cách thông thường. Trên Linux, liên kết tĩnh với C runtime làm được nhưng không phải mặc định | ① | tra | *Code Like a Pro in Rust*, `isbn-9781617299643` mục 46 đoạn 1, mục 44 đoạn 1, agent tra 12/12/2026. Bản Linux liên kết tĩnh chạy trên runner khác runner dựng: job `verify` của `.github/workflows/release.yml` đo mỗi lần chạy | R-7 | kiểm lại khi đổi máy dựng hay đích dựng |
| K-18 | Một subdomain là một tập use case liên quan, thường cùng actor, cùng thực thể nghiệp vụ, cùng dữ liệu. Core subdomain là việc của nghiệp vụ, không phải hệ thống phần mềm phục vụ việc đó: phần mềm chỉ hiển thị, lưu vết cho người làm việc đó thì không phải core | ① | tra | *Learning Domain-Driven Design*, `isbn-9781098100124` mục 21 đoạn 1, mục 11 đoạn 3, agent tra và `kiem_doan` khớp 13/12/2026 | R-6, R-3 | kiểm lại khi đổi gói DDD |
| K-19 | Chia subdomain bắt đầu từ phòng ban, đơn vị của tổ chức, rồi đi xuống chi tiết; dừng ở tập use case liên quan. Core thì chia tới cùng; supporting và generic dừng khi phần con cùng loại. Việc không dính tới phần mềm thì ghi nhận rồi bỏ qua. Ranh giới cần dùng được, không cần hoàn hảo | ① | tra | *Learning Domain-Driven Design*, `isbn-9781098100124` mục 19 đoạn 2, mục 21 đoạn 3, mục 22 đoạn 1, mục 151 đoạn 1, agent tra và `kiem_doan` khớp 13/12/2026 | R-6 | kiểm lại khi đổi gói DDD |
| K-20 | Ba loại subdomain: core là chỗ công ty làm khác đối thủ; generic là việc mọi công ty làm như nhau; supporting không tạo lợi thế cạnh tranh nào | ① | tra | *Learning Domain-Driven Design*, `isbn-9781098100124` mục 11 đoạn 1, mục 12 đoạn 1, mục 13 đoạn 1, agent tra và `kiem_doan` khớp 13/12/2026 | R-6 | kiểm lại khi đổi gói DDD |
| K-21 | Ba luật của kiến trúc phần mềm: mọi thứ trong kiến trúc phần mềm là trade-off; why quan trọng hơn how; phần lớn quyết định kiến trúc không nhị phân mà nằm trên một phổ. Hệ quả của luật một: thấy thứ không có trade-off là chưa tìm ra nó; phân tích trade-off phải làm lại nhiều lần | ① | tra | *Fundamentals of Software Architecture* 2nd, `isbn-9781098175504` mục 275 đoạn 1, mục 278 đoạn 1, mục 279 đoạn 1, agent tra và `kiem_doan` khớp 13/12/2026 | R-3, R-10 | kiểm lại khi sách ra bản mới |
| K-22 | Quyết định kiến trúc là quyết định mà mỗi phương án đều có trade-off đáng kể. Phân tích trade-off chung chung ít giá trị; nó chỉ có giá trị khi đặt vào một bối cảnh cụ thể | ① | tra | *Fundamentals of Software Architecture* 2nd, `isbn-9781098175504` mục 280 đoạn 3, mục 280 đoạn 1, agent tra và `kiem_doan` khớp 13/12/2026 | R-3, R-10 | kiểm lại khi sách ra bản mới |
| K-23 | Bản ghi quyết định kiến trúc (ADR) gồm Title, Status, Context, Decision, Consequences; nên thêm Compliance: quyết định được giữ bằng tay hay bằng fitness function tự động. Consequences là chỗ ghi phân tích trade-off. Status có Superseded: quyết định cũ không xoá, ghi số quyết định thay nó | ① | tra | *Fundamentals of Software Architecture* 2nd, `isbn-9781098175504` mục 202 đoạn 1, mục 204 đoạn 1, mục 207 đoạn 1, agent tra và `kiem_doan` khớp 13/12/2026 | R-5, R-10 | kiểm lại khi sách ra bản mới |
| K-24 | Chia cấp cao nhất (top-level partitioning) có hai kiểu, theo kỹ thuật và theo nghiệp vụ; không kiểu nào đúng hơn kiểu nào. Thành phần nghiệp vụ có thể chứa lớp kỹ thuật bên trong. Chia theo kỹ thuật thì một luồng nghiệp vụ nằm rải qua mọi lớp | ① | tra | *Fundamentals of Software Architecture* 2nd, `isbn-9781098175504` mục 79 đoạn 12, mục 79 đoạn 10, agent tra và `kiem_doan` khớp 13/12/2026 | R-3 | kiểm lại khi sách ra bản mới |
| K-25 | Kỳ vọng, nhu cầu và yêu cầu của bên liên quan là ba thứ khác nhau; gộp chúng vào một tài liệu như thể là một thì gây lẫn, và sản phẩm có thể không phải cái khách mong. Bên liên quan là nguồn chính của nhu cầu và yêu cầu; khi họ nói khác nhau thì phải xét thứ bậc của từng người | ① | tra | *INCOSE Needs and Requirements Manual*, `isbn-9781394152742` mục 25 đoạn 1, mục 61 đoạn 1, mục 62 đoạn 10, agent tra và `kiem_doan` khớp 13/12/2026 | R-3 | kiểm lại khi sách ra bản mới |
| K-26 | Mục Decision của một bản ghi quyết định phải nói rõ quyết định; viết kiểu nêu ý kiến thì người đọc không biết đã quyết chưa | ① | tra | *Fundamentals of Software Architecture* 2nd, `isbn-9781098175504` mục 206 đoạn 1, agent tra và `kiem_doan` khớp 13/12/2026 | R-3 | kiểm lại khi sách ra bản mới |
| K-27 | Ngoài chia theo kỹ thuật và theo nghiệp vụ, sách còn tả: chia theo việc người dùng làm (vertical slice, by feature); chia theo phần tử của kiến trúc lục giác (ports and adapters); chia theo thành phần, trong đó cùng một cấp có tên kỹ thuật (`web`) lẫn tên nghiệp vụ (package by component); chia theo tính năng ở front end, tên nghiệp vụ nằm dưới một thư mục kỹ thuật. Một hệ thống gồm nhiều container (chương trình, ứng dụng, cơ sở dữ liệu) theo mô hình C4. Thư mục không tự giữ ranh giới: không dùng cơ chế che giấu của ngôn ngữ thì gói chỉ là cách gom như thư mục | ① | tra | *Architecting ASP.NET Core Applications* 3e, `isbn-9781805123385` mục 311 đoạn 1; *Get Your Hands Dirty on Clean Architecture* 2e, `isbn-9781805128373` mục 127 đoạn 5, 8, 13; *Clean Architecture*, `isbn-9780134494272` mục 254 đoạn 8, mục 256 đoạn 1; *Crafting Clean Code with JavaScript and React*, `isbn-9798868810046` mục 100 đoạn 1; agent tra và `kiem_doan` khớp 13/12/2026 | R-3 | kiểm lại khi sách ra bản mới |
| K-28 | Tài liệu nên nằm trong source control, cạnh code nó tả. Bản ghi quyết định chỉ nên tách sang repo riêng khi có bối cảnh nằm ngoài ứng dụng (quyết định tích hợp, quyết định cấp doanh nghiệp) | ① | tra | *Seeking SRE*, `isbn-9781491978856` mục 226 đoạn 1; *Fundamentals of Software Architecture* 2nd, `isbn-9781098175504` mục 211 đoạn 1, agent tra và `kiem_doan` khớp 13/12/2026 | R-7 | kiểm lại khi sách ra bản mới |
| K-29 | Lava Flow: code chết hay đã lỗi thời nằm lại vì sợ sửa thì vỡ thứ khác, càng lâu càng khó gỡ. Cách thay an toàn là parallel change (expand and contract): dựng nhánh mới song song nhánh cũ, chuyển từng chỗ gọi sang, khi nhánh cũ không còn ai gọi thì xoá nó; code giữ xanh trong suốt quá trình | ① | tra | *Learning Python Design Patterns* 2nd, `isbn-9781785888038` mục 139 đoạn 1; *Continuous Deployment*, `isbn-9781098146719` mục 37 đoạn 1, 3, agent tra và `kiem_doan` khớp 14/12/2026 | R-11 | kiểm lại khi sách ra bản mới |
| K-30 | Cây tệp và thư mục của một dự án là implementation view: nó chứa mọi thứ làm ra khi phát triển (chương trình, script, test, tài liệu), để tìm cho ra, đặt cái mới đúng chỗ và áp chính sách quản lý phiên bản. Cách chia code thành module (theo kỹ thuật, theo nghiệp vụ) là cấu trúc khác, chỉ có nghĩa bên trong thư mục mã nguồn; gốc repo thường tách theo loại (mã nguồn, chỗ build, test), còn code tổ chức theo component | ① | tra | *Documenting Software Architectures* 2nd, `isbn-9780132488617` mục 170 đoạn 1; *Patterns in the Machine*, `isbn-9781484264409` mục 119 đoạn 1, mục 149 đoạn 1, agent tra và `kiem_doan` khớp 14/12/2026 | R-3 | kiểm lại khi sách ra bản mới |
| K-31 | Ranh giới của một bounded context là ranh giới ngôn ngữ: tách khi một từ mang hai nghĩa trong cùng mô hình. Bounded context cũng là ranh giới vật lý (dịch vụ hay dự án riêng, đánh phiên bản độc lập); khi nó chứa nhiều subdomain thì mỗi subdomain là một ranh giới logic (namespace, module, package). Bounded context không thay cho module; kích thước không phải lý do để tách. Tên module là một phần của ubiquitous language | ① | tra | Millett, `isbn-9781118714706` mục 134 đoạn 2; *Learning Domain-Driven Design*, `isbn-9781098100124` mục 47 đoạn 1; Evans, `oreilly-0321125215` mục 185 đoạn 6, mục 66 đoạn 8; Vernon, `isbn-9780133039900` mục 199 đoạn 1, mục 70 đoạn 6, agent tra và `kiem_doan` khớp 14/12/2026 | R-3 | kiểm lại khi sách ra bản mới |
| K-32 | GitHub tìm tệp CODEOWNERS theo thứ tự `.github/`, gốc repo, `docs/` và dùng tệp đầu tiên thấy. Trong tệp, khi nhiều mẫu cùng khớp một tệp thì mẫu khớp cuối cùng thắng, nên một dòng thêm ở cuối có thể gỡ người giữ khỏi một tệp đã khoá | ① | tra | GitHub Docs, *About code owners* (https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-code-owners), mục "CODEOWNERS file location" và "CODEOWNERS syntax", agent tra 14/12/2026 (C-142) | R-2 | kiểm lại khi GitHub đổi tài liệu; test `acf/guard/codeowners.rs#luat_cuoi_cung_thang` và hằng `acf/src/installation/install.rs#OWNERS_PLACES` |
| K-33 | Git trên Windows với `core.autocrlf = true` đổi LF thành CRLF khi checkout, nên tệp trên đĩa khác bản trong git dù nội dung không đổi | ① | đo | agent đo 14/12/2026: `git config core.autocrlf` là `true` trên máy Windows của repo này; SR-4 báo đổi nhầm trước khi sửa ở #137 (C-142) | R-2 | kiểm lại khi đổi máy hay cấu hình git; test `acf/src/choice/ownerguard.rs#crlf_tren_dia_khong_tinh_la_doi` |
| K-34 | GitHub tạo neo cho tiêu đề Markdown: chữ thường, dấu cách thành `-`, bỏ khoảng trắng và dấu câu khác, bỏ định dạng; neo trùng thì thêm `-` và số tăng dần. Tài liệu không nói riêng về `-` và `_`; code giữ hai ký tự này (chưa đo) | ① | tra | GitHub Docs, *Basic writing and formatting syntax* (https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax), mục "Section links", agent tra 14/12/2026 (C-142) | R-8 | kiểm lại khi GitHub đổi tài liệu; test `acf/src/trace/links.rs#slug_kieu_github` |

## 3. Phenomena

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
| PH-11 | Một phiên agent để lại nhật ký công cụ trên máy chạy nó | environment-controlled, shared trên máy; CI không thấy (C-36) |
| PH-12 | Người lạ chạy một lệnh của framework trên máy mình (cài, `init`, `check`) và đọc kết quả | environment-controlled, shared |

| Phenomenon | Needed from owner or user | Available |
|---|---|---|
| PH-4, PH-5 | Một danh tính riêng cho agent, khác danh tính người dùng (theo K-2) | có: bot `quangman-agent` (C-21) |
| PH-6 | Một kho nguồn tra được nguyên văn; với chủ dự án là bộ não | chủ dự án có; người dùng khác chưa |

## 4. Motivating scenarios and competency questions

| ID | Scenario (date, source) | Expected solution |
|---|---|---|
| MS-1 | Agent tự đặt tên thư mục, chủ dự án nhắc "Anh chưa chốt tên mà" (CLAUDE.md, chưa có ngày) | Tên là lựa chọn của chủ dự án; agent chỉ đưa phương án |
| MS-2 | 11/12/2026, P: trước khi có problem space, chủ dự án đã chọn máy chặn, tài khoản bot, kho lai | Ý giải pháp được ghi lại, phân loại, và truy về problem space; không bị gạt đi |
| MS-3 | 11/12/2026, P: chủ dự án kiểm việc của agent bằng cách nhờ một agent khác soát | Không phải nhờ ai soát mà vẫn tin được |
| MS-4 | 4Ô: đổi phương án, code cũ còn lại; test phình ra (chưa có ngày cụ thể) | Thứ không còn gốc thì bị chỉ ra |
| MS-5 | 14/12/2026, P: C-70 chốt sản phẩm là CLI `acf`, nhưng chương trình `checks` có trước vẫn nằm lại; CI của repo vẫn chạy `checks` thay cho `acf check`, và 7 luật chỉ có trong `checks`. Không check nào đỏ vì các tệp vẫn truy được về R | Thành phần bị thay có hồi kết, máy báo khi nó nằm lại |

| ID | Scenario | Question | Input | Expected answer | Tier | Confirmed by |
|---|---|---|---|---|---|---|
| CQ-1 | MS-1 | Điều này ai được quyết? | Một điều cần quyết, ví dụ tên thư mục | Chủ dự án; agent; hoặc agent đề xuất, chủ dự án duyệt ở merge. Xem TC-1 tới TC-9 | 1 | chủ dự án, PR #6 |
| CQ-2 | MS-4 | Dòng này truy về R nào còn hiệu lực? | Một tệp, test hay dòng tài liệu | Mã R hay Goal; "được miễn"; hoặc "không có gốc" | 1 | chủ dự án, PR #6 |
| CQ-3 | MS-2 | Lựa chọn này thuộc loại nào, và vì sao? | Một dòng trong `choices.md` | Loại, cùng dòng problem space mà nó truy về | 2 (dùng CQ-2) | chủ dự án, PR #5 |
| CQ-4 | MS-3 | R nào chưa có lập luận, hoặc lập luận dựa vào K chưa kiểm? | Toàn bộ hồ sơ của một lát | Danh sách R thiếu lập luận; danh sách K chưa kiểm | 2 | chủ dự án, PR #5 |
| CQ-5 | MS-1 | Vi phạm này agent tự sửa được, hay phải hỏi chủ dự án? | Một vi phạm | "Tự sửa" (kể cả khi PR phải qua duyệt vì chạm tệp khoá) hoặc "hỏi", kèm dòng BP-1 bị chạm | 2 (dùng CQ-1) | chủ dự án, PR #6 |

CQ-3 trả mọi mã problem space trong Rationale, và các dòng C mà nó đi qua. Ví dụ làm test cho SR-5 (agent soạn 11/12/2026, chủ dự án duyệt qua PR):

| ID | CQ | Input | Expected answer | Căn cứ |
|---|---|---|---|---|
| TC-1 | CQ-1 | Tên một thư mục mới ở gốc repo | Chủ dự án | BP-1; C-35 |
| TC-2 | CQ-1 | Tên một module bên trong `checks/` | Agent | C-33; C-35 |
| TC-3 | CQ-1 | Thêm một architecture characteristic | Chủ dự án | BP-1; C-26 |
| TC-4 | CQ-1 | Ngưỡng mutation hay một dòng bảng ánh xạ SR → check | Chủ dự án duyệt ở merge; agent đề xuất | C-20; C-41 |
| TC-5 | CQ-1 | Thêm một K có nguồn | Agent | README mục Ai được sửa gì |
| TC-6 | CQ-1 | Thêm một Assessment loại Risk | Agent đề xuất, chủ dự án duyệt | C-42 |
| TC-7 | CQ-1 | Thêm một altLabel tiếng Việt vào Glossary | Agent đề xuất, chủ dự án duyệt ở merge (tệp khoá) | README mục Ai được sửa gì (đổi sau PR #5, duyệt ở PR #6) |
| TC-8 | CQ-1 | Chọn thư viện đọc Markdown cho Rust | Agent (Design, ô ②) | C-28; README |
| TC-9 | CQ-1 | Đổi R-4 cho phủ cả Goal | Chủ dự án | BP-1; KL-13 |
| TC-10 | CQ-2 | `checks/src/coldread.rs` | R-9 (qua SR-15, C-27) | SR-15 |
| TC-11 | CQ-2 | `drafts/cold-read-2.md` | Được miễn | C-38 |
| TC-12 | CQ-2 | Một test của một SR đã bị bỏ | Không có gốc | SR-7; SR-8 |
| TC-13 | CQ-2 | Một tệp Rust thực hiện SR-17 | R-2 (qua SR-17) | SR-17 |
| TC-14 | CQ-3 | C-28 | Design Constraint; truy về G-5, K-12, IF-9 | C-14 (đổi sau PR #5, duyệt ở PR #6) |
| TC-15 | CQ-3 | C-35 | Business Policy; truy về BP-1, R-2; qua C-33 | C-14 (đổi sau PR #5, duyệt ở PR #6) |
| TC-16 | CQ-3 | C-22 | Design Constraint; chưa truy về problem space, chỉ đánh dấu | C-14; SR-6 |
| TC-17 | CQ-4 | Hồ sơ hiện tại (11/12/2026) | R thiếu lập luận: không có. K chưa kiểm mà Argument dùng: K-9 (R-9), có trong Unknowns nên chỉ báo | SR-9; C-37 |
| TC-18 | CQ-5 | Một tệp không truy về R hay Goal (SR-7 đỏ) | Tự sửa: thêm trace hoặc xoá tệp | C-6 |
| TC-19 | CQ-5 | Một tệp mới ở gốc repo, chưa có trong `.github/public-names.txt` (SR-17 đỏ) | Hỏi; chạm BP-1 (tên công khai) | C-35 |
| TC-20 | CQ-5 | Dòng ghi "tra" thiếu địa chỉ nguồn (SR-16 đỏ) | Tự sửa: thêm địa chỉ, hoặc đổi thành "chưa tra" và ghi Unknowns | C-40 |
| TC-21 | CQ-5 | Mutant sống, muốn hết thì phải hạ ngưỡng của C-20 | Hỏi; chạm BP-1 (đánh đổi giữa đặc tính) | C-6; C-20 |
| TC-22 | CQ-5 | Một SR không có check (SR-18 đỏ) | Tự sửa: viết check; PR chạm bảng ánh xạ nên chủ dự án duyệt ở merge, không phải quyết | C-41 |

## 5. Subdomains

Business domain: bảo đảm phần mềm do agent làm (software assurance): chủ dự án tin được phần mềm agent làm ra mà không phải soát (G-1). Chủ dự án chốt ở cổng 1 ngày 12/12/2026 (C-72); thêm SD-8 ngày 16/12/2026 (C-156). Cách chia: nhóm use case cùng người làm, đặt tên theo việc gì (Khononov, `isbn-9781098100124` mục 21, 194).

| ID | Subdomain | Type (core, supporting, generic) | Rationale | Source |
|---|---|---|---|---|
| SD-1 | Xác lập ý chủ dự án: kể vấn đề, chốt yêu cầu, chọn giữa các phương án | core | chỉ chủ dự án quyết, agent chỉ đưa phương án; MS-1, MS-2; R-2, R-3 | C-72 |
| SD-2 | Lập luận bảo đảm: mỗi yêu cầu đạt nhờ lời hứa nào, quy luật nào, có bằng chứng | core | tin mà không cần soát; MS-3; R-1 | C-72 |
| SD-3 | Truy gốc: mỗi thứ có vì yêu cầu nào; mất gốc thì bỏ | supporting | cần cho SD-2; MS-4; R-4 | C-72 |
| SD-4 | Tra và dẫn nguồn: kiến thức công khai có nguồn, câu trích khớp từng chữ | supporting | R-6 | C-72 |
| SD-5 | Lập kế hoạch giao: chia lát, xếp thứ tự | supporting | C-69 | C-72 |
| SD-6 | Đánh giá mã: tìm nợ, thử test bằng đột biến | generic | R-8 | C-72 |
| SD-7 | Đưa tới người dùng: cài đặt, hướng dẫn | generic | G-2; R-7 | C-72 |
| SD-8 | Lưu trữ mã và duyệt thay đổi: nơi giữ nhánh chính, nhận đề xuất thay đổi, ghi lượt duyệt, chạy bước kiểm | generic | ACF dùng mà không làm: mỗi khách một nền tảng, và lõi không được phụ thuộc bên thứ ba; R-2 | C-156 |

## 6. Unknowns

| Codes | Unknown (TBD/TBR) | Quadrant | Why this quadrant | Answered by |
|---|---|---|---|---|
| SR-44 tới SR-53 | Cold read 8: các điểm ô ② còn lại (xem `assurance-case/evidence/cold-read-8.md`; đã sửa điểm 1, 2, 4 tới 6, 9, 10 (phần Specification), 11, 13 tới 16, 18, 19, 26 tới 45, 47, 48, 53; 23 xong không cần PR khoá (luật đã chạy qua `checks proof1`, `checks sr4`); 50, 51 đã sửa ở SL-2e; 25 chốt ở C-141 (SR-53 cho mọi dự án, D-28, D-29); 52 chốt ở C-143; điểm 8 không cần sau C-123; mười câu ④ đã chốt ở C-122 tới C-134) | ② | còn việc sửa | agent |
| SR-48, SR-49 | Sổ lời (C-100 tới C-103): tệp `problem-space/stakeholder-statements.md` đã có (#115; C-1 tới C-121 trỏ về ST-1 "(chưa chép)"), check phần đọc hồ sơ đã có. `acf init` sinh sổ và ba cột mới của `choices.md`, `acf guard install` khoá sổ (14/12/2026). Lời gốc của C-100 tới C-121 đã chép (ST-19 tới ST-45), trừ C-112: câu trả lời "doi vào acf" rơi vào câu hỏi về `examples/` nên chưa rõ thuộc dòng nào; chủ dự án xác nhận thì thêm một dòng ST | ② | việc của agent; chủ dự án duyệt PR khoá | agent, sau cold read |
| SR-50, D-29, C-127 | Hồ sơ trong thư mục (C-107), làm ở SL-2e (C-127): `acf init` sinh vào `assurance-case/` (SR-50 có check); `guard` đọc `acf.toml` (D-29, C-141); hồ sơ của repo này đã dời vào `assurance-case/` (14/12/2026). Hết việc | ② | việc của agent; chủ dự án duyệt PR khoá | agent, sau cold read |
| SR-61 | Nhập hồ sơ theo framework cũ (C-147 bước 1): sáu loại dòng của framework cũ chưa có chỗ trong hồ sơ mới vì thành luật hay lựa chọn của chủ dự án: BR (luật nghiệp vụ, chủ dự án chốt, có phép kiểm), GR (luật chặn đầu ra AI), DE (dữ liệu gửi ra ngoài), AT (việc AI làm kèm mức quyền), CO (ràng buộc khách đặt), KC (lựa chọn kiến trúc khách nói trước). Mỗi loại sang Business Policy (BP), sang System requirement (SR) truy về một R, hay thêm loại Business Rule vào vocabulary | ④ | chạm BP, R và prefLabel | chủ dự án |
| SR-62 | C-149 lệch 2 bước C: khi bắt đầu chuyển dòng thật, dòng mới ghi gốc (`from BR-12`) và dòng cũ ấy còn nguyên chữ, không phải lời trỏ, thì đỏ. Chưa làm vì chưa có dòng nào được chuyển | ② | việc của agent, đã chốt ở C-149 | agent |
| SR-63 | C-150 còn các lát (L1 lệnh khảo sát đã làm ở SR-64; L2 bảng loại và điều kiện đã làm ở SR-63, SR-65, SR-66, gồm in số tệp theo loại; L5 loại đã bỏ đề xuất xoá đã làm ở SR-67; L4 đưa `references`, `legacy_records` thành loại đã làm ở SR-68): còn loại riêng của chủ dự án chưa có khoá `acf.toml`, C-150 chưa xếp lát | ② | việc của agent, đã chốt ở C-150 | agent |
| SR-69, SR-70 | Lát SL-6 (C-153, C-154): repo này có workflow `.github/workflows/acf-approval.yml` gọi `acf guard approval` (`pull_request_target`), bước SR-71 trong job `proof1` chạy bằng bản `acf` của nhánh đích, và bật `sr_change_needs_choice`. Còn: `acf guard install` sinh cách mới cho repo người dùng (SR-30), README hướng dẫn ghim Action theo SHA, home chạy `acf guard audit` theo lịch; chưa thử trên lần chạy thật rằng lần chạy `pull_request_target` mang `pull_requests[].head.sha` bằng head của PR (workflow chưa chạy được tới khi chủ dự án bật policy theo C-155; agent chạy lại job trên một PR mở sau khi bật). Check `approval` chưa là check bắt buộc ở `.github/branch-protection.json` và CODEOWNERS vẫn đòi chủ dự án duyệt mọi tệp khoá (chặt hơn C-153): đổi bảo vệ nhánh là việc chủ dự án quyết | ② | việc của agent, đã chốt ở C-153, C-154 | agent |
| SR-69, C-154 | Repo ACF chưa có tag ruleset cho `v*`: ai có quyền ghi (kể cả bot) tạo, xoá hay đẩy lại được tag và release, và `release.yml` phát hành mọi tag `v*`. Ghim Action theo SHA (SR-69) không bị ảnh hưởng, nhưng tệp chạy cài theo tag (`cargo install --tag`, tải từ Releases, SR-32) thì có. Bật tag ruleset chặn tạo, sửa và xoá `v*` (repo public nên miễn phí) là đổi cài đặt repo, chủ dự án quyết | ④ | cài đặt repo là của chủ dự án | chủ dự án, qua home |
| C-156, D-31 | Tách nền tảng lưu mã (C-156): lát dời code GitHub sang BC-2 (port bằng từ của ACF, adapter GitHub) chưa có trong bảng Slices; agent đã đề xuất cách chia qua home, chờ chủ dự án chốt (thêm lát cần lời chốt, C-79). Tới khi có lát: D-26 (một bounded context) còn `accepted` bên cạnh D-31 (hai bounded context), vì đổi D-26 thành `superseded by D-31` cần một dòng Parallel changes trỏ về lát ấy (SR-52); BC-1 vẫn gọi GitHub | ④ | thêm lát và thứ tự lát là của chủ dự án | chủ dự án (home hỏi) |
| SR-31, C-154 | `action.yml` của repo ACF chưa là tệp khoá, mà nó quyết định cách mọi repo ghim build bản kiểm (vế build ngoài cây của SR-31 chỉ có test đọc chuỗi trong `action_chay_acf_check`). Có đưa `action.yml` vào gốc tin cậy của repo ACF không: người review nghiêng về khoá vì tệp hiếm đổi. Hỏi cùng câu tag ruleset. Ngoài ra `action-test` (trong `.github/`, PR khoá) nên dựng repo mẫu có `.cargo/config.toml` đặt `build.rustc-wrapper = "false"` để thử thật | ④ | gốc tin cậy là của chủ dự án | chủ dự án, qua home |
| SR-69, C-153 | Code của `acf guard approval` (`acf/src/choice/approval.rs`, cùng `acf/src/choice/who.rs` nạp cách đọc CODEOWNERS của `guard`) chưa khoá: một PR làm yếu hai tệp ấy (đổi `#[path]`, sửa `in_trust_root`) chỉ cần review thường, rồi PR sau sửa tệp khoá được bản đã yếu báo xanh (KL-60). Có khoá hai tệp ấy (hay chuyển lệnh vào `acf/guard/`, đã khoá) không. Hỏi cùng các câu ④ trên | ④ | gốc tin cậy là của chủ dự án | chủ dự án, qua home |
| SR-30 | Lệnh git hỏi nhánh chính chạy trong nhóm tiến trình riêng (để dừng được cả cây sau 10 giây), nên Ctrl-C ở terminal không tới git: người dùng chờ tới hết hạn 10 giây (góp ý review #198) | ② | việc của agent | agent |
| C-142, SR-7 | SR-7 truy theo bảng SR → check, dòng hồ sơ và cây module; `acf trace show <tệp>` tra ngược (SR-54). Đã dọn mã trong comment code (215 dòng; còn 83 dòng mã nằm trong câu giải thích hay dữ liệu test, sửa dần khi chạm tệp). Sự thật về môi trường trong comment đã thành K-32, K-33, K-34. Hết việc | ② | còn việc sửa | agent |
| C-111 tới C-118 | Đã dời (PR khoá SL-2e, 14/12/2026): `checks/` thành `acf/`, gói `acf`; `templates/` vào `acf/templates/`; bỏ `examples/`; `drafts/` thành `assurance-case/evidence/`; hồ sơ (`choices.md`, `architecture-characteristics.md`, `problem-space/`, `solution-space/`) vào `assurance-case/`; tệp chạy `guard` ra `acf/guard/`. Phần miễn `drafts/`, `examples/` đã bỏ (D-27). Tệp chạy `acf` đã vào `src/main.rs`. Module đã gom theo subdomain (`choice`, `assurance_case`, `trace`, `reference_corpus`, `vertical_slice`, `fitness_function`, `installation`; C-121, C-140); `acf.toml` khai `partitioning_roots = ["acf/src"]`, cấp một là `domain`, nên SR-47 chạy trên repo này. Hết việc | ② | việc của agent; chủ dự án duyệt PR khoá | agent, sau cold read |
| R-8, SR-13, SR-33 | R-8: tài liệu lỗi thời mà không qua link và không mang nhãn trạng thái. Link gãy (D-18) và nhãn trạng thái (D-23) đã có luật chặn; phần còn lại chỉ có cold read tài liệu (SR-33, C-84), không tất định, chỉ báo (KL-26) | ② | luật nợ có nguồn trong ngành; chạm đánh đổi thì thành ④ | agent đề xuất kèm nguồn; chủ dự án duyệt nếu chạm đánh đổi |
| R-1, O-1, O-2 | R-1 chưa đạt tới khi đo được O-1, O-2 (C-78): chủ dự án ghi số lần phải tự soát và số lỗi lọt qua check; chỗ ghi chưa chốt | ③ | chỉ chủ dự án quan sát được việc mình soát | chủ dự án, hạn 31/01/2027 |
| K-9, R-9 | K-9: agent mới đoán đúng mục đích có nghĩa là chủ dự án hiểu không | ③ | sự hiểu của chủ dự án; bộ não không có | chủ dự án, qua O-6 (C-78), hạn 31/01/2027 |
| R-6, C-75 | Giá mỗi lượt của gói trả phí (C-75); chốt sau khi có người dùng thử (C-77) | ④ | giá là của chủ dự án | chủ dự án |
| R-6, KL-1 | Người lạ có tài liệu nguồn dạng chữ, được phép dùng, để đặt vào kho cục bộ; là tiền đề để R-6 đạt với người lạ qua SR-39 | ③ | sự thật về người dùng, đo được khi có người dùng thử | chủ dự án, hỏi người dùng thử khi có (C-77) |
