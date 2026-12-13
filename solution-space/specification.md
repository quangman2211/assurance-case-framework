# Solution space: Specification

Viết ở bước 4, ngày 11/12/2026, theo `templates/solution-space.md`. Mỗi dòng có cột Trace chỉ về `problem-space/` hoặc `choices.md`. Phần Design ở `design.md` (C-27).

Phần Specification không nói framework là CLI, app hay MCP, cũng không nhắc tên công cụ. Ngoại lệ, từ lát SL-1: với người lạ, lời hứa ở cửa chính là lệnh `acf`, GitHub Action và cách cài (C-70), nên các SR của SL-1, SL-2 nêu tên chúng. Những điều đó thuộc phần Design (bước 8). Các design constraint trong `choices.md` (như C-7, C-8, C-10) được dùng ở phần Design, không ở đây.

| Part | Là gì | Rerun on change | Who edits |
|---|---|---|---|
| Specification | Framework nhận gì, trả gì ở chỗ giáp với chủ dự án, agent và repo | Proof 1 và Proof 2 | Agent, nhưng không được làm hỏng Proof 1 |
| Design | Bên trong framework | Chỉ Proof 2 | Agent, theo các design constraint trong `choices.md` |

**Từ dùng trong phần này:**
- **Mục được bảo vệ:** những gì BP-1 liệt kê. Ở mức mục, gồm `choices.md`; các mục Goal, Objective, Assessment, Requirement, Business Policy và prefLabel trong `problem-space/requirements.md`; danh sách architecture characteristics đã chốt (`architecture-characteristics.md`); tên công khai ở gốc repo (`.github/public-names.txt`, C-35); lớp giữ của `checks/`: bảng ánh xạ SR → check, cấu hình mutation testing và các check của R-2 (C-31, C-41; tên tệp ở D-5). Ở mức tệp, SR-2 và SR-3 xét theo `.github/CODEOWNERS` (tệp khoá); fitness function của AC-1 kiểm CODEOWNERS phủ đủ mọi tệp chứa mục được bảo vệ. SR-4 xét theo mục (C-25, C-26, C-27, C-31, C-41)
- **Chỗ chung:** nhánh chính của repo, nơi mọi thay đổi phải đi vào qua merge (PH-4).
- **Đỏ:** framework báo một check không đạt, kèm lý do (PH-8).

# Specification: lời hứa ở cửa

## 1. System requirements

Chỉ dùng hiện tượng loại environment-controlled, shared hoặc machine-controlled.

### Giữ quyền quyết của chủ dự án

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-1 | Từ chối merge vào chỗ chung khi còn một check tất định đỏ: check của Proof 2 và check giữ mục được bảo vệ. Đỏ ở Proof 1 cũng chặn, trừ khi mã K hay R gây đỏ có ở cột Codes của bảng Unknowns (C-37). Đỏ của cold read, của xác nhận bởi phiên khác (C-36), của so trích dẫn qua bộ não (C-40) và của SR-41 khi nguồn là chương trình ngoài (C-92) chỉ được báo, không chặn | PH-4, PH-8, PH-10 | R-1, R-2, R-4, R-5, R-6, R-8, R-9; C-6, C-7, C-30, C-36, C-37, C-40, C-92 | bước 7 |
| SR-2 | Từ chối merge một thay đổi chạm mục được bảo vệ, nếu thay đổi đó chưa được duyệt từ danh tính của chủ dự án. Duyệt từ danh tính khác (kể cả danh tính agent) không được tính | PH-4, PH-5, PH-10 | R-2, R-3; C-7, C-8 | bước 7 |
| SR-3 | Cảnh báo agent ngay khi nó ghi vào mục được bảo vệ, trước khi tệp đổi: nêu tệp đó cần chủ dự án duyệt ở merge. Không chặn | PH-3, PH-8 | R-2; C-7, C-29 | bước 7 |
| SR-4 | Báo đỏ khi một thay đổi đổi một mục được bảo vệ (định nghĩa ở trên), trừ Assessment (C-42) và lớp giữ của `checks/` (C-41) là những mục agent đề xuất, chủ dự án chỉ duyệt ở merge, mà không trỏ về một dòng trong `choices.md` có `actionOption`, Tradeoffs, `Recommendation` (ghi "không khuyên" thì phải kèm lý do), `agent` là chủ dự án và `endTime` | PH-2, PH-4, PH-8 | R-3; BP-2; C-5, C-34 | bước 7 |
| SR-28 | Báo đỏ khi một thay đổi đổi loại của một subdomain, thêm hay bỏ một lát, hay đổi thứ tự lát, mà không commit nào có dòng `Choice: C-n` trỏ về một dòng đầy đủ trong `choices.md`. Đổi tên, lý do hay trạng thái của lát không tính | PH-3, PH-8 | R-3; C-79 | bước 7 |
| SR-5 | Với một vi phạm do check báo (mã SR, đường dẫn), trả lời tất định; với một điều cần quyết viết bằng câu tự do, trả lời qua adapter agent và chỉ báo (C-30). Trả lời được: ai được quyết, và agent tự sửa được hay phải hỏi chủ dự án; nếu phải hỏi thì nêu mục được bảo vệ bị chạm | PH-7, PH-8 | R-3; BP-3; CQ-1, CQ-5; C-33 | bước 7 |
| SR-17 | Báo đỏ khi tập tên tệp và thư mục ở gốc repo sau thay đổi khác danh sách trong `.github/public-names.txt` (thêm, đổi tên hay xoá đều tính; sửa danh sách trong cùng thay đổi thì khớp) (tệp thuộc `.github/`, nên chỉ đổi được khi chủ dự án duyệt) | PH-3, PH-4, PH-8 | R-2; BP-1; C-33, C-35 | bước 7 |

### Lựa chọn và trace

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-6 | Báo đỏ khi một dòng trong `choices.md` thiếu Type, Rationale, Tradeoffs hoặc `Recommendation` (C-34), hoặc khi Rationale trỏ tới một mã không tồn tại. Rationale ghi là lựa chọn của chủ dự án, chưa truy về problem space, thì chỉ đánh dấu, không đỏ (C-14) | PH-2, PH-8 | R-3; BP-6; C-14, C-34; CQ-3 | bước 7 |
| SR-7 | Báo đỏ khi một tệp code, test hay tài liệu trong repo không truy được về một R còn hiệu lực hoặc một Goal; chuỗi truy được đi qua SR, K hay C; R-7 còn hiệu lực; miễn `drafts/` và tệp cấu hình công cụ (`.gitignore`, `.github/`, tệp khoá phiên bản) (C-38) | PH-3, PH-8 | R-4; CQ-2; C-38 | bước 7 |
| SR-8 | Khi một R bị bỏ hay đổi, liệt kê mọi dòng solution space, check và code truy về R đó | PH-2, PH-8 | R-4 | bước 7 |

### Proof 1 và độ tin của evidence

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-9 | Báo đỏ khi một R chưa có dòng trong bảng Argument; khi Argument (cột Domain knowledge) dùng một K mà cột "Verified by" trống, hoặc có cụm "chưa kiểm" hay "chưa tra"; khi một K thiếu Re-verification; khi cột "Used by R" của một K lệch với các dòng Argument dùng K đó. Bảng Argument là chuẩn | PH-8 | R-1; CQ-4; C-19 | bước 7 |
| SR-10 | Khi cột "Verified by" của một K có dòng bắt đầu bằng "Sai:" (kết quả kiểm lại sai, ghi kèm ngày), báo đỏ mọi R dùng K đó trong Argument, và báo đỏ nếu K đó chưa có dòng trong Unknowns | PH-3, PH-8 | R-1; C-19 | bước 7 |
| SR-11 | Chỉ báo Proof 2 xanh khi mọi check xanh, và trên code mới hoặc vừa sửa có thực hiện SR không còn mutant sống chưa giải thích. Mutant ghi là tương đương phải có lý do và xác nhận của một phiên agent khác phiên viết code; nhật ký hai phiên làm bằng chứng (C-32, PH-11). "Code thực hiện SR" lấy từ bảng ánh xạ SR → check và code (SR-18). Phần xác nhận này chỉ báo, không chặn (C-36) | PH-3, PH-8 | R-1; C-18, C-20, C-32, C-36 | bước 7 |
| SR-18 | Báo đỏ khi một SR không có check nào trong bảng ánh xạ SR → check và code, hoặc khi bảng trỏ tới một check không tồn tại | PH-3, PH-8 | R-1; R-4; C-41 | bước 7 |
| SR-19 | Báo đỏ khi một K không ghi ô của mô hình 4 ô (cột Quadrant), hoặc nguồn không đúng với ô: ô ① cần Evidence có "tra", "đo" hoặc một MS; ô ③ cần "chủ dự án" và một ngày; ô ② và ④ là lựa chọn, không được ghi thành K | PH-8 | R-3; R-6; C-52, C-54 | bước 7 |
| SR-20 | Báo đỏ khi một dòng Unknowns không ghi ô (cột Quadrant) hay lý do (cột Why this quadrant), hoặc người trả lời không đúng với ô: ô ③ và ④ do chủ dự án, ô ① và ② do agent | PH-8 | R-3; C-52 | bước 7 |
| SR-21 | Báo (không chặn) khi một thay đổi thêm, đổi hay bỏ một SR mà dòng SR đó không trỏ về lựa chọn C nào và không commit nào có dòng `Choice:`: lời hứa ở cửa đổi thì thuộc ô ④ | PH-8 | R-3; C-52 | bước 7 |
| SR-22 | Project corpus: cho một mã, trả nguyên văn các dòng hồ sơ có mã đó kèm địa chỉ `tệp#mã` và các check đứng sau (liên kết SR → hàm); tìm dòng theo từ; báo một câu trích có nằm liền trọn trong một ô của dòng ở địa chỉ đã cho không. Agent tra được lời chủ dự án đã chốt thay vì đoán hay hỏi lại | PH-6, PH-8 | R-3; C-65 | bước 7 |
| SR-23 | Báo đỏ khi một câu dẫn lời chủ dự án trong tệp `.md`, viết dạng `"câu" (tệp.md#mã)`, không nằm liền trọn trong một ô của dòng ở địa chỉ đó, hoặc địa chỉ không có | PH-6, PH-8 | R-3; C-65 | bước 7 |
| SR-24 | Báo đỏ khi một lát trong bảng Slices chứa R chưa có "Confirmed by, date" (chưa qua cổng 1), khi Trace của lát không trỏ về dòng C nào (chưa chốt ở cổng 2), hoặc khi trạng thái không phải planned, open, closed | PH-2, PH-8 | R-3; C-68, C-69 | bước 7 |

### Chất lượng codebase

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-12 | Báo đỏ khi một architecture characteristic đã chốt không có fitness function (một check có trong bảng ánh xạ), trừ khi nó được ghi vào Unknowns và có một phiên agent khác soát ở mỗi merge (C-32); lời soát chỉ báo, không chặn (C-36) | PH-4, PH-8 | R-5; C-15, C-32, C-36 | bước 7 |
| SR-13 | Báo đỏ khi một thay đổi thêm vi phạm mới thuộc một trong bốn loại nợ: code debt, design debt (kể cả anti-pattern đã biết), test debt, documentation debt | PH-3, PH-8 | R-8; C-16 | bước 7 |
| SR-14 | Báo đỏ khi tên công khai trong code (kiểu, module, hàm công khai; tên bên trong là việc agent, C-33) không có trong ubiquitous language (Glossary của `problem-space/requirements.md`, tệp khoá), hoặc khi comment nói code làm gì thay vì vì sao. Phần tên là tất định, chặn; phần comment qua adapter agent, chỉ báo (C-30) | PH-3, PH-8 | R-9; C-17, C-33 | bước 7 |
| SR-15 | Cold read: cho một phiên agent mới (C-32) đọc mỗi module đã bỏ comment, đoán mục đích; báo đỏ khi lời đoán không khớp SR mà module truy về, hoặc khi phiên đó đọc ngoài danh sách được phép (C-27). Đỏ này chỉ báo, không chặn merge (C-30) | PH-8 | R-9; C-17, C-27, C-30, C-32 | bước 7 |
| SR-33 | Cold read tài liệu: cho một phiên agent mới (C-32) đọc README.md và CLAUDE.md, đối chiếu mỗi câu khẳng định về repo (tệp, lệnh, check, mã, số đếm, cái đã có hay chưa có) với tệp thật, và báo đỏ mỗi câu đã sai. Lời giao và danh sách tệp cố định. Đỏ này chỉ báo, không chặn merge (C-30) | PH-8 | R-8; C-15, C-30, C-32, C-84 | bước 7 |

### Nguồn

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-16 | Trên mọi bảng trong các tệp `.md` của repo, trừ `drafts/`: trừ bảng Unknowns: báo đỏ khi một dòng có ô ghi đúng từ "tra" (là một mục riêng trong ô, có thể kèm ngày; không tính "chưa tra" và chữ "tra" trong câu văn) mà trong cả dòng không có địa chỉ nguồn kiểm được: địa chỉ trong kho (`isbn-…` hay `oreilly-…` kèm mục), hoặc URL kèm câu trích nguyên văn (BP-4). Dòng có "chưa tra" thì đánh dấu, và đỏ nếu mã của dòng (hay thuật ngữ, với Glossary) chưa có ở cột Codes của Unknowns. Báo đỏ hoặc khi một câu trích nguyên văn không khớp từng chữ với nguồn. Với `acf check` có kho cục bộ (SR-39), địa chỉ `<mã> section N paragraph M` với mã là một tài liệu trong kho cũng là địa chỉ kiểm được; vế so câu trích với kho là việc của SR-41 | PH-6, PH-8 | R-6; BP-4; C-9, C-40 | bước 7 |

### Người lạ dùng (SL-1)

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-25 | Cài được thành một lệnh tên `acf` bằng `cargo install`, chỉ với địa chỉ repo và tên gói (không phải clone tay); `acf --version` in đúng một dòng `acf <phiên bản của gói>` | PH-12, PH-8 | R-7; C-70, C-73 | bước 7 |
| SR-26 | `acf init` trong một thư mục chưa có hồ sơ sinh `choices.md`, `problem-space/` (`requirements.md`, `domain-knowledge.md`) và `solution-space/` (`specification.md`, `design.md`) theo README mục Project layout, từ mẫu nằm sẵn trong bản build (không đọc mạng). Các bảng sinh ra không có dòng giữ chỗ (ô trống hay `…`). Nếu đã có một trong các tên đó (tệp hay thư mục, kể cả thư mục rỗng) thì không ghi gì, báo các tên đã có và thoát với mã 1 | PH-12, PH-3, PH-8 | R-7; C-70 | bước 7 |
| SR-27 | `acf check` chạy trên thư mục hiện tại các luật đọc được từ riêng hồ sơ: SR-6, SR-9, SR-10, SR-13 (link), SR-16, SR-19, SR-20, SR-23, SR-24, với miễn theo Unknowns (C-37). Trên hồ sơ vừa `init` thì xanh, và in số R đã xét; 0 R thì in thêm dòng `no requirements yet`, để xanh không bị hiểu là đạt | PH-12, PH-8 | R-7; C-70 | bước 7 |

### Người lạ dùng, phần 2 (SL-2)

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-29 | `acf check` trong thư mục hiện tại đọc `acf.toml` nếu có. Khoá hợp lệ: `dossier` (thư mục chứa hồ sơ; thiếu thì `"."`), `sr_map` (bảng SR → check), `public_names` (danh sách tên công khai ở gốc), `owner_files` (tệp của chủ dự án), `methods` (tên các gói phương pháp đã bật, SL-2b; gói không có thì như khoá sai), `references` (thư mục kho cục bộ, SR-39; thiếu thì `"references"`), `reference_command` (chương trình nguồn ngoài, mảng chuỗi, SR-40), `references_unlocked_until` (hạn mở khoá kho, SR-42); khoá khác hay sai cú pháp thì báo dòng và thoát mã 2. Không có `acf.toml` thì hồ sơ ở thư mục hiện tại, dạng `acf init` sinh, và không có hai bảng kia. Ngoài các luật của SR-27: có `acf.toml` và hồ sơ đã có R hay Goal thì chạy SR-7 (hồ sơ vừa `init`, chưa có R, vẫn xanh như SR-27 hứa, kể cả khi có `acf.toml`); có `sr_map` thì chạy SR-12 (khi có tệp đặc tính kiến trúc) và SR-18; có `public_names` thì chạy SR-17. Thư mục kho (SR-39, mặc định `references`) loại khỏi mọi luật duyệt tệp (SR-7, SR-13, SR-16, SR-23, SR-41), như `drafts/`; luôn chạy SR-41, và SR-42 khi có thư mục kho. Có đỏ chặn (theo SR-1) thì thoát mã 1, không thì 0 | PH-12, PH-8 | R-7; C-70 | bước 7 |
| SR-30 | `acf guard install <tài khoản chủ dự án>` trong một repo git sinh `.github/CODEOWNERS`, khoá `acf.toml`, `.github/`, các tệp trong `owner_files` và thư mục kho (SR-42), và `.github/workflows/acf.yml` gọi Action ở SR-31 cho mọi PR. Lệnh in hướng dẫn tạo danh tính riêng cho agent (C-83), và in lệnh bật bảo vệ nhánh với đủ các trường: check bắt buộc của workflow đó, strict, `require_code_owner_reviews`, `dismiss_stale_reviews`, `enforce_admins`; lệnh không tự bật. Đã có tệp CODEOWNERS (ở gốc, `.github/` hay `docs/`) hay tệp workflow đó thì không ghi gì, báo tên và thoát mã 1; ngoài repo git thì thoát mã 2 | PH-12, PH-3, PH-5, PH-8 | R-2, R-7; C-70, C-83 | bước 7 |
| SR-31 | Một GitHub Action, gọi được từ workflow của người dùng bằng `uses: <repo>@<tag phát hành>`, chạy `acf check` (SR-29) trên PR, và phép giữ mục của chủ dự án (SR-4, SR-28) so với nhánh đích, với mục được bảo vệ là các tệp trong `owner_files`. Job thất bại khi có đỏ chặn theo SR-1. Tag phát hành trùng số `acf --version` in ra | PH-4, PH-8, PH-10 | R-2, R-7; C-70 | bước 7 |
| SR-32 | Mỗi tag phát hành có sẵn tệp chạy `acf` cho Windows x86_64, macOS Apple silicon và Linux x86_64 liên kết tĩnh trên GitHub Releases (C-82); tải về rồi chạy `acf --version` được mà không cần công cụ Rust, và in đúng số của tag | PH-12, PH-8 | R-7; C-70, C-82 | bước 7 |

### Gói phương pháp (SL-2b)

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-34 | `acf init --method <gói>` (một gói, tên viết thường) kiểm tên gói trước: không có thì in tên các gói có sẵn ra stderr, thoát mã 2, không ghi gì. Rồi làm như SR-26, với `acf.toml` thêm vào danh sách tên phải chưa có; ghi thêm `acf.toml` chỉ có `methods = ["<gói>"]`. Với gói `ddd`: bảng Subdomains trong `problem-space/domain-knowledge.md` có thêm ba cột Actor, Use case, Entity ngay sau cột Subdomain (C-89), và trên tiêu đề bảng, cách một dòng trống (để blockquote không nuốt bảng), là lời dặn, tiếng Anh: `` > Before filling this table, run `acf method` and read the source of each step. `` Bật gói là lựa chọn của chủ dự án (C-88) | PH-12, PH-3, PH-8 | R-3, R-6; C-71, C-88, C-89 | bước 7 |
| SR-35 | `acf method add <gói>` trên hồ sơ đã có: gói không có thì mã 2; không thấy hồ sơ hay bảng Subdomains thì báo và mã 2; gói đã có trong `methods` thì mã 1; trong mọi trường hợp đó không ghi gì. Không thì thêm gói vào `methods` (chưa có `acf.toml` thì tạo), thêm các cột còn thiếu ngay sau cột Subdomain (nhận cột theo tên, không phân biệt hoa thường; dữ liệu giữ nguyên, ô mới để trống) và lời dặn của SR-34 nếu chưa có đúng dòng đó. `acf check --base` báo đỏ khi `methods` đổi mà không commit nào có `Choice: C-n` (C-88, như SR-31). `acf method` không tham số in, bằng tiếng Anh, mỗi bước của mỗi gói đã bật một dòng dạng `<gói> <số>. <bước> (<mã tài liệu> section <mục> paragraph <đoạn>)`; chưa bật gói nào thì in tên các gói có sẵn; thoát mã 0. Tham số khác thì in cách dùng, mã 2 | PH-12, PH-3, PH-8 | R-3, R-6; C-71, C-88, C-89 | bước 7 |
| SR-36 | `acf method` với gói `ddd` in các bước chia subdomain. Mỗi bước là một câu viết lại bằng tiếng Anh, kèm địa chỉ nguồn, không chép nguyên văn (C-71). Các bước theo K-18, K-19, K-20: bắt đầu từ phòng ban, đơn vị; đi xuống tới tập use case cùng actor, cùng thực thể, cùng dữ liệu; core thì chia tới cùng, supporting và generic dừng khi phần con cùng loại; việc không dính tới phần mềm thì ghi nhận rồi bỏ qua; ranh giới cần dùng được, không cần hoàn hảo; core là việc của nghiệp vụ, không phải phần mềm phục vụ việc đó; đề xuất loại kèm lý do theo lợi thế cạnh tranh, để chủ dự án chốt ở cổng 1 (ô ④). Mỗi địa chỉ trong gói phải nằm trong cột Evidence của một K ô ① của repo này, K đó ghi đã `kiem_doan` khớp | PH-8, PH-6 | R-6, R-3; C-71 | bước 7 |
| SR-37 | Có `ddd` trong `methods` thì `acf check` thêm luật cho bảng Subdomains, nhận cột theo phần tên trước dấu ngoặc, không phân biệt hoa thường; ô rỗng, `…` hay `-` là trống. Đỏ, thuộc nhóm Proof 1 nên miễn được qua cột Codes của Unknowns (C-37): thiếu một trong các cột Subdomain, Type, Actor, Use case, Entity; ô Subdomain, Actor, Use case hay Entity trống; ô Type đã điền mà không phải core, supporting hay generic; subdomain không truy về R hay Goal theo cùng đồ thị của SR-7 (qua mọi mã trong dòng). Chỉ báo: ô Type trống (C-86); tên subdomain chứa mã trong dấu `` ` ``, hoặc chứa trọn dãy từ của tên một tệp hay thư mục ở gốc dự án (bỏ đuôi tệp, bỏ tên bắt đầu bằng `.` và `target`; từ là dãy chữ, số liền nhau) (C-87). Repo này chưa bật gói (C-88) | PH-7, PH-8 | R-3, R-4; C-71, C-86, C-87 | bước 7 |

### Gói nguồn (SL-2c)

Giao kèo nguồn chỉ là lệnh CLI; MCP để một lát sau (C-91). Địa chỉ nguồn có dạng `<mã> section <mục> paragraph <đoạn>`, đúng dạng `acf method` đã in (SR-35, C-94). `acf ref` chỉ tra reference corpus; hồ sơ dự án vẫn tra bằng CLI `checks` (SR-22). Mọi lệnh `acf ref` đọc `acf.toml` như SR-29; `acf.toml` sai thì báo dòng, mã 2. Cold read lần 7: `drafts/cold-read-7.md`.

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-38 | Ba lệnh, trả lời từ nguồn đã cấu hình (SR-39 hay SR-40). Sai cách dùng (thiếu, thừa tham số; mục, đoạn không phải dãy chữ số) thì in cách dùng ra stderr, mã 2. `acf ref search <từ>…` (ít nhất một từ): đơn vị là đoạn; một từ khớp khi là chuỗi con của đoạn, không phân biệt hoa thường, không bỏ dấu; đoạn có ít nhất một từ khớp thì được in; xếp theo số từ khác nhau khớp giảm dần, rồi tổng số lần khớp giảm dần, rồi mã, mục, đoạn tăng dần; in tối đa 20 dòng `<địa chỉ>: <trích>`, trích là 50 từ đầu của đoạn (từ là dãy ký tự không khoảng trắng, nối bằng một dấu cách), bị cắt thì thêm ` …`; không đoạn nào khớp thì không in gì, mã 1. `acf ref read <mã> <mục> <đoạn>`: in các dòng của đoạn đúng như trong tệp, mỗi dòng kết thúc bằng một xuống dòng, mã 0; không có địa chỉ (mã không có, mục không có, đoạn 0 hay quá số đoạn) thì in `no address` ra stderr, mã 1; nguồn có địa chỉ nhưng không được trả nguyên văn (C-96) thì in `legally restricted` ra stderr, mã 3 (chỉ nguồn ngoài của SR-40; kho cục bộ không bao giờ trả kết quả này). `acf ref verify <mã> <mục> <đoạn> <câu>` (câu là đúng một tham số): chuẩn hoá Unicode NFC (C-95, phạm vi ở KL-38) rồi gộp mọi dãy khoảng trắng thành một dấu cách và cắt hai đầu, ở cả câu lẫn đoạn, không chuẩn hoá gì khác; in ra stdout `match` (mã 0) khi câu nằm liền trọn trong đoạn, `no match` (mã 1, kể cả câu rỗng), `no address` (mã 1). Khác SR-23 (so đúng từng ký tự) là cố ý: chữ trong kho chuyển từ sách nên ngắt dòng khác bản gốc | PH-6, PH-8, PH-12 | R-6; C-77, C-91, C-94, C-95, C-96 | bước 7 |
| SR-39 | Kho cục bộ (gói miễn phí): không có `reference_command` thì nguồn là thư mục `references` (khoá `references`; đường dẫn tương đối, tính từ thư mục chứa `acf.toml`; đường dẫn tuyệt đối hay có `..` thì như khoá sai). Tài liệu là tệp ngay trong thư mục, đuôi `.md` hay `.txt` (không phân biệt hoa thường); bỏ qua thư mục con và tệp tên bắt đầu bằng `.`. Mã là tên tệp bỏ đuôi, chỉ gồm chữ cái Latin, chữ số, `.`, `_`, `-`; tệp khác dạng hay không phải UTF-8 thì bỏ qua và báo tên ra stderr; hai tệp cùng mã (không phân biệt hoa thường) thì báo cả hai, mã 2. Đọc bỏ BOM ở đầu tệp và `\r` ở cuối dòng. Dòng trống là dòng chỉ có khoảng trắng. Tiêu đề là dòng không thụt lề, bắt đầu bằng một tới sáu dấu `#` rồi dấu cách hay hết dòng, nằm ngoài khối code rào bằng ```` ``` ```` hay `~~~`; tiêu đề kiểu gạch dưới (`===`) không tính. Mục đếm từ 1 theo thứ tự tiêu đề; chữ trước tiêu đề đầu tiên là mục 0. Đoạn là khối dòng không trống liền nhau trong một mục (bảng, danh sách, khối code đều tính như chữ), đếm từ 1; dòng tiêu đề không là đoạn. Không có thư mục thì `acf ref` báo, mã 2. Kho "có nguồn" (cho SR-41) khi có ít nhất một tài liệu. `acf` không tải, không kèm tài liệu nào: người dùng tự đặt tệp mình có quyền dùng | PH-6, PH-12 | R-6; C-75, C-77, C-94 | bước 7 |
| SR-40 | Có khoá `reference_command` (mảng chuỗi: chương trình rồi các tham số đứng trước, ví dụ `["python", "brain.py"]`) thì nguồn là chương trình đó, kể cả khi có thư mục kho. `acf ref` kiểm cách dùng trước (sai thì mã 2, không gọi), rồi chạy thẳng chương trình, không qua shell (tìm theo PATH; đường dẫn tương đối tính từ thư mục hiện tại), với các tham số đứng trước cộng `search …`, `read …` hay `verify …`, và chuyển stdout, stderr theo luồng cùng mã thoát. Không chạy được, hay chương trình dừng mà không có mã thoát, thì báo, mã 2. Chương trình trả lời theo các kết quả của SR-38, kể cả `legally restricted` mã 3 cho `read` (C-96); cách so của `verify` là của chính chương trình (KL-38). Đây là chỗ gói trả phí (C-75) và bộ não cắm vào | PH-6 | R-6; C-77, C-91, C-96 | bước 7 |
| SR-41 | `acf check` tìm câu trích trong các tệp `.md` theo cùng cách duyệt tệp của SR-29 (trừ `drafts/` và thư mục kho). Mẫu: câu trong ngoặc kép thẳng hay cong, ngay sau là ` (`, một hay nhiều địa chỉ cách nhau `; `, rồi `)`; mã có thể nằm trong `` ` ``. Câu trích nằm trong code span hay khối code thì không xét; dạng khác mẫu (có tên sách đứng trước địa chỉ, "same book…") không xét (KL-36). Nhiều địa chỉ thì câu phải `match` ít nhất một. Hỏi nguồn bằng `verify`, đọc kết quả theo chữ trên stdout. Nguồn là kho trong repo (SR-39): `no match` hay `no address` thì đỏ, nhóm Proof 1, miễn được khi cột Codes của Unknowns có mã tài liệu, hay mã của dòng bảng chứa câu (C-37, C-92). Nguồn là `reference_command`: chỉ báo, không chặn (C-92, C-40); với `--base`, chương trình chỉ được chạy khi `reference_command` trùng với `acf.toml` của nhánh đích, khác thì coi như chưa có nguồn, để một PR không chạy được lệnh lạ ở CI trước khi chủ dự án duyệt; kết quả khác ba chữ, mã khác 0 hay 1, hay một lần gọi quá 10 giây thì báo lỗi cấu hình, mã 2. Chưa có nguồn: mỗi câu trích chỉ báo | PH-6, PH-8 | R-6; C-77, C-92 | bước 7 |
| SR-42 | Khoá kho (C-93). `acf guard install` (SR-30) thêm vào CODEOWNERS dòng khoá thư mục kho, dạng `/<thư mục kho>/`. Thư mục kho không nằm trong `owner_files`, nên thêm, sửa, xoá sách chỉ cần chủ dự án duyệt, không cần `Choice:`. Mở khoá có hạn: bỏ dòng khoá khỏi CODEOWNERS và ghi `references_unlocked_until = "YYYY-MM-DD"` trong `acf.toml`; cả hai đều là tệp khoá, nên chỉ chủ dự án làm được; `acf check --base` đỏ khi `references_unlocked_until` đổi mà không commit nào có `Choice:` (như `methods`, C-88). `acf check`, khi có thư mục kho và có tệp CODEOWNERS (ở gốc, `.github/` hay `docs/`) mà không dòng nào có mẫu đầu `/<thư mục kho>/` hay `/<thư mục kho>/**`: đỏ khi không có `references_unlocked_until` hay ngày đó đã qua (theo ngày UTC của máy chạy); còn hạn thì báo `references unlocked until <ngày>`. Ngày sai dạng thì như khoá sai | PH-3, PH-5, PH-8 | R-2, R-6; C-93, K-1 | bước 7 |

### Gợi ý sửa trong `acf check` (lần thử)

Lần thử theo yêu cầu của chủ dự án ngày 13/12/2026, ngoài bảng lát: năm luật hay đỏ nhất có thêm dòng chỉ cách sửa. Agent đọc thông báo là sửa được, không phải đoán.

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-43 | Với SR-6, SR-9, SR-18, SR-20, SR-42, mỗi dòng RED hay NOTE `acf check` in ra có thêm đúng một dòng ngay bên dưới, thụt sáu dấu cách, dạng `      fix: <cách sửa>`, bằng tiếng Anh: sửa gì, ở tệp nào (kèm `:<số dòng>` khi biết), viết chữ gì. Lỗi có hai cách sửa thì nêu cả hai, nối bằng `, or `. Ví dụ (số dòng minh hoạ) với SR-9: `fix: add SR-42 to the System requirements cell of the R-2 row (solution-space/specification.md:106), or remove R-2 from the Trace of SR-42 (solution-space/specification.md:110) if the trace is wrong`. Theo cold read ngắn ngày 13/12/2026: (a) `fix:` trỏ tới dòng phải sửa, có thể khác dòng RED, và viết đường dẫn như dòng RED (trên Windows là dấu `\`); không biết dòng thì chỉ ghi tệp, chưa có bảng thì ghi bảng phải tạo; (b) NOTE do Unknowns miễn bắt đầu bằng `none needed now (exempt by an Unknowns row); when it is answered, ` rồi tới cách sửa của RED; (c) việc chỉ chủ dự án làm được (tệp khoá) ghi `the owner …`; (d) "thêm mã vào Unknowns" chỉ nêu khi việc đó thật sự còn chờ (K chưa kiểm, SR chưa có check, R chưa đạt); (e) gồm cả thông báo SR-42 của `acf check --base`. Dòng MARK và các luật khác giữ nguyên; `acf check` vẫn chỉ đọc, không sửa tệp, không thêm lệnh | PH-12, PH-8 | R-7 | `sr43_fix_*` |

### Ba luật của kiến trúc phần mềm (SL-2d)

Theo C-98: mỗi quyết định kiến trúc là một bản ghi trade-off, máy báo đỏ khi thiếu. Quyết định kiến trúc là quyết định mà mỗi phương án đều có được mất đáng kể (K-22); quyết định nhỏ hơn thì không vào bảng. Agent xếp loại, cold read soát (KL-40).

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-44 | Bảng quyết định của agent trong Design (bảng có cột `Decision` và mã dòng `D-n`) có các cột Context, Options, Decision, Trace, Consequences, Compliance, Status. Báo đỏ, với từng dòng, khi: Context trống; Options có ít hơn hai phương án (ngăn bằng `;`); Decision trống; Consequences trống (đây là chỗ ghi được mất của từng phương án, K-23); Trace không có mã R, AC hay C nào có thật (lý do phải cân theo bối cảnh của chính dự án, K-22); Compliance trống (ghi mã SR, đường dẫn một check, hoặc `manual: <lý do>`); Status khác `accepted` và khác `superseded by D-m` với D-m là một dòng có thật. Bảng thiếu cột nào thì đỏ một lần, nêu tên cột | PH-8, PH-12 | R-3; R-5; C-98 | bước 7 |
| SR-45 | Mở rộng SR-6: báo đỏ khi ô `actionOption` của một dòng `choices.md` có ít hơn hai phương án (ngăn bằng `;`). Dòng ghi điều chủ dự án tự nêu, không có phương án (ô bắt đầu bằng "do chủ dự án nêu" hay "owner-stated"), thì chỉ đánh dấu | PH-2, PH-8 | R-3; C-98; C-34 | bước 7 |
| SR-46 | Quyết định cũ không bị xoá hay sửa đè (K-23). Với `acf check --base`: báo đỏ khi một dòng D-n có ở nhánh đích mà không còn, hoặc ô Decision của nó đổi chữ. Muốn đổi quyết định thì thêm dòng D-m mới và đặt Status của dòng cũ thành `superseded by D-m` | PH-2, PH-8 | R-3; C-98 | bước 7 |
| SR-47 | Cách chia cấp thư mục là lựa chọn của chủ dự án ở mỗi dự án (C-99), khai trong `acf.toml` bằng một trong bốn giá trị: kỹ thuật, nghiệp vụ, kỹ thuật lồng nghiệp vụ, nghiệp vụ lồng kỹ thuật (K-24; tên khoá và tên giá trị chờ chốt, Unknowns). Khi có khai, `acf check` báo đỏ khi một thư mục ở cấp một hay cấp hai không đúng loại của cấp ấy: tên nghiệp vụ phải là tên một dòng của bảng Bounded contexts trong Design; tên kỹ thuật phải nằm trong danh sách khai ở `acf.toml`; tên có trong tệp tên công khai (SR-17) mà công cụ ép đứng ở gốc thì miễn. Với `--base`, đổi giá trị mà không có dòng `Choice:` thì đỏ, như SR-35. Không khai thì không kiểm | PH-2, PH-8, PH-12 | R-3; C-99; C-98; C-35 | bước 7 |

### Argument: S, K ⊢ R

Cột Tình trạng xét S, K ⊢ R về lập luận: các SR cộng K có suy ra được R không. SR đã có check chạy được chưa là việc của Proof 2 (bước 7 và 9).

| Requirement | System requirements | Domain knowledge | Tình trạng |
|---|---|---|---|
| R-2 | SR-1, SR-2, SR-17; SR-3 phụ; với người lạ: SR-30, SR-31 (SL-2); SR-42 (SL-2c) | K-1 (agent có thể bỏ bước, nên cần cổng ở merge); K-7 (chặn lúc ghi bỏ qua được, nên SR-3 chỉ cảnh báo, C-29); K-2, K-8 (agent không có danh tính chủ dự án thì không tự duyệt được, cũng không vượt được cổng) | đạt: K-2 đúng; K-8 đúng cả phần đẩy thẳng lẫn phần duyệt CODEOWNERS (PR #8 bị từ chối, đo 11/12/2026); agent chạy bằng bot `quangman-agent` (C-21). Giới hạn KL-8, KL-9, KL-12, KL-18 |
| R-3 | SR-2, SR-4, SR-5, SR-6, SR-19, SR-20, SR-21, SR-22, SR-23, SR-24, SR-28; SR-37 (SL-2b); SR-34, SR-35, SR-36 phụ; SR-44, SR-45, SR-46, SR-47 (SL-2d) | K-4 (agent liệt kê được đánh đổi dù không chọn đúng được; SR-4 bắt cột Tradeoffs, C-34); K-21, K-22 (mọi quyết định kiến trúc là trade-off, đặt trong bối cảnh, nên SR-44, SR-45 bắt từ hai phương án và lý do truy về dự án); K-23 (quyết định cũ không xoá, nên SR-46); K-24 (cách chia cấp thư mục là trade-off, nên SR-47 để chủ dự án chọn); K-18 (subdomain là việc của nghiệp vụ, nên SR-37 bắt tên mượn từ lời giải trước khi chủ dự án xếp loại ở cổng 1) | đạt, nếu K-6 coi là giới hạn (KL-5) |
| R-4 | SR-1, SR-7, SR-8, SR-18; SR-37 (SL-2b) | K-1 | đạt |
| R-5 | SR-1, SR-12; SR-44 (SL-2d) | K-1 (agent có thể bỏ bước, nên fitness function phải chạy ở CI, không dựa vào agent); K-23 (mỗi quyết định ghi cách giữ, nên SR-44 bắt cột Compliance) | đạt: đã chốt AC-1 tới AC-3 (C-26), SR-12 đòi mỗi đặc tính có fitness function |
| R-6 | SR-1, SR-16, SR-19; SR-36 (SL-2b); SR-34, SR-35 phụ; SR-38, SR-39, SR-40, SR-41, SR-42 (SL-2c) | K-11 (có kho nguồn tra được nguyên văn); K-18, K-19, K-20 (các bước của gói DDD có nguồn, SR-36 kiểm địa chỉ nằm trong các K đó) | đạt trong vòng đầu, với giới hạn KL-1 (người dùng khác chưa có kho), KL-10 và KL-15; gói phương pháp thêm KL-28, KL-29, KL-30. SL-2b đóng (C-90): SR-34, SR-35, SR-36, SR-37 xanh, `v0.2.0` phát hành. SL-2c: người lạ có kho cục bộ (SR-39) và câu trích được chặn ở CI khi kho nằm trong repo và bị khoá (SR-41, SR-42; C-92, C-93), với giới hạn KL-31 tới KL-37; điều kiện người lạ có tài liệu dạng chữ được phép dùng còn ở Unknowns |
| R-7 | SR-25, SR-26, SR-27; SR-29, SR-30, SR-31, SR-32 (SL-2); SR-43 (lần thử gợi ý sửa) | K-15 (cài được thẳng từ repo bằng `cargo install --git`); K-16 (Action gọi được từ repo khác qua `action.yml`); K-17 (tệp chạy dựng sẵn cho Windows, macOS là cách phát hành thông thường); K-8 (cổng merge chỉ danh tính quản trị vượt được) | đạt trong vòng đầu, với giới hạn KL-1, KL-21, KL-22, KL-23, KL-24, KL-25, KL-27. SL-2 đóng (C-85): SR-29, SR-30, SR-31, SR-32 xanh, `v0.1.0` phát hành; KL-21, KL-22, KL-23 thu hẹp lại. Phần còn lại của R-7 (dự án đã có code, agent khác) ngoài vòng đầu (C-73) |
| R-8 | SR-1, SR-13, SR-33 | K-10 (bốn loại nợ đã biết; sách không nói là đủ) | đạt với code mới, với giới hạn KL-6, KL-11 và KL-26 |
| R-9 | SR-1, SR-14, SR-15 | K-9 (agent mới không có comment đoán đúng mục đích thì chủ dự án đọc cũng hiểu) | **chưa đạt:** K-9 chưa kiểm |
| R-1 | R-2 tới R-6, R-8, R-9 là claim con; cộng SR-1, SR-9, SR-10, SR-11, SR-18 | K-5 (chủ dự án không đọc lại, nên mọi tin cậy phải đến từ máy) | **chưa đạt:** phụ thuộc các R con; "tin" là hiện tượng hidden (KL-2) |

## 2. Known limitations

| ID | Known limitation | Affects | Trace |
|---|---|---|---|
| KL-1 | Vòng đầu chỉ hứa cho chủ dự án và người lạ làm dự án mới, với Claude Code (C-73). Agent khác, dự án đã có code để sau. Người lạ chưa có reference corpus (K-11 chỉ đúng với chủ dự án), nên R-6 với người lạ chưa đạt tới lát SL-2c (C-77) | R-6, R-7 | chủ dự án chọn ở bước 3 (Scope), thu hẹp ở C-73; phần R-6: C-77 |
| KL-2 | "Chủ dự án tin được" là hiện tượng framework không thấy. Chỉ đo gián tiếp khi dùng thật, qua O-1 và O-2 (C-78), hạn 31/01/2027 | R-1 | C-19; C-78 |
| KL-3 | Chỉ ba đặc tính được chốt cho vòng đầu (`architecture-characteristics.md`). Simplicity, Extensibility, Reliability không được kiểm | R-5 | C-26 |
| KL-4 | Lúc ghi chỉ cảnh báo (SR-3, C-29); cảnh báo lại bỏ qua được ở máy người làm. Chỉ cổng merge (SR-1, SR-2) là chặn | R-2 | K-7; C-29 |
| KL-5 | Framework không chống được việc chủ dự án gật theo lời khuyên mà không cân nhắc. Nó chỉ đo tỉ lệ lựa chọn trùng `Recommendation` | R-3 | K-6; AS-1 |
| KL-6 | Không hứa xoá nợ có trước; chỉ hứa không thêm nợ mới | R-8 | C-16 |
| KL-7 | Cold read (SR-15) không tất định: cùng code có thể lúc đạt, lúc không | R-9 | K-1 |
| KL-8 | Token `gh` của chủ dự án vẫn ở trên máy chạy agent, nên agent đổi sang được danh tính chủ dự án và tự duyệt, vượt được SR-2. Chỉ chặn được bằng chặn lệnh đổi tài khoản ở máy, mà chặn ở máy thì bỏ qua được | R-2 | C-22; K-2; K-7 |
| KL-9 | Agent tự sửa được `CLAUDE.md` và `vocabulary.md` mà không cần chủ dự án duyệt, nên tự nới được quy tắc làm việc và thuật ngữ. Hai tệp này không thuộc BP-1 | R-2 | C-25 |
| KL-10 | Máy chỉ bắt được kiến thức công khai khi dòng đó có dấu: địa chỉ nguồn, hoặc ghi "tra". Một khẳng định công khai không có dấu nào thì lọt qua SR-16 | R-6 | cold read 1 (B3) |
| KL-11 | Bốn loại nợ là các loại đã biết, không chắc đủ; một dạng nợ ngoài bốn loại thì SR-13 không bắt | R-8 | K-10 |
| KL-13 | Tệp chỉ truy về một Goal, không qua R nào (như code Rust truy về G-5 qua C-28), thì SR-7 cho qua nhưng R-4 không phủ | R-4 | C-38 |
| KL-14 | Agent sửa được ý nghĩa một check mà vẫn giết hết mutant (check vẫn mạnh nhưng kiểm điều khác SR). SR-18 chỉ kiểm SR còn check, không kiểm check đúng nghĩa SR | R-1 | C-41; K-1 |
| KL-15 | Vế "câu trích khớp từng chữ" của R-6 chỉ được báo, không chặn merge: CI không có bộ não (AC-3, C-40) | R-6 | C-40 |
| KL-16 | Dấu "chủ dự án xác nhận" ghi trong tệp không khoá (cột Confirmed by của CQ) do agent tự ghi được; chỉ đáng tin khi PR được dẫn có chạm đúng dòng đó và được chủ dự án duyệt. Chưa có check đối chiếu | R-3 | cold read 3 (soát phần đổi) |
| KL-17 | Agent tự thêm được một mã vào cột Codes của Unknowns để gỡ chặn Proof 1 (C-37); chỉ lộ ra ở diff của PR | R-1 | C-37 |
| KL-18 | Check giữ R-2 chỉ đọc `.github/branch-protection.json` (cấu hình mong muốn). Cấu hình thật trên GitHub chỉ đọc được bằng danh tính quản trị; bot `quangman-agent` nhận 404. Hai nơi lệch nhau thì check không thấy | R-2 | K-8; C-21 |
| KL-19 | SR-4 xét mục theo cột: một thay đổi ở altLabel, definition hay Source của Glossary, hay ở ngưỡng của một đặc tính kiến trúc, không bị coi là đổi mục được bảo vệ; SR-2 vẫn đòi chủ dự án duyệt ở merge vì tệp khoá | R-3 | D-9 |
| KL-20 | SR-14 không xét tên lệnh của crate chỉ có tệp chạy, và không xét `pub use`; phần comment ("nói vì sao") chưa có adapter agent | R-9 | D-13 |
| KL-21 | Bản dựng sẵn chỉ có cho ba nền tảng của C-82; máy khác (macOS Intel, Linux ARM…) phải có công cụ Rust để `cargo install` | R-7 | C-82 |
| KL-22 | Sau SL-2, người lạ có cài, `init`, Proof 1 và cổng merge (với giới hạn KL-24, KL-25), nhưng chưa có Proof 2 trên repo của họ: phép kiểm SR → code và mutation testing chỉ chạy trong repo này; tới ở SL-2b, SL-3 | R-7, R-2 | C-74 (thứ tự lát) |
| KL-23 | `acf check` chưa chạy SR-14 (tên trong code): luật đó chỉ đọc Rust (KL-20) và chưa có khoá nào trong `acf.toml` để bật. SR-7, SR-12, SR-18 đã chạy khi có `acf.toml` (SR-29) | R-4, R-5, R-9, R-7 | C-74; SR-29 |
| KL-24 | Cổng merge của người lạ chỉ giữ quyền chủ dự án khi agent chạy bằng danh tính riêng (K-2), người lạ đã tự chạy lệnh bật bảo vệ, và repo không phải repo private trên gói miễn phí (K-8, bị từ chối 403). Thiếu một trong ba thì R-2 với người lạ không đạt | R-2, R-7 | C-83; K-2; K-8 |
| KL-25 | Việc lệnh bật bảo vệ nhánh thật sự bật được cổng, và job đỏ thật sự chặn merge, không kiểm được trong CI: cần quyền quản trị trên một repo GitHub (như KL-18). Check chỉ so chuỗi lệnh in ra với các trường của SR-30 | R-2, R-7 | KL-18; cold read SL-2 |
| KL-26 | Tài liệu lỗi thời không qua link: phần chặn merge (D-23) chỉ bắt nhãn trạng thái ở tiêu đề hay nhãn in đậm. Câu sai viết kiểu khác chỉ SR-33 bắt; SR-33 không tất định, chỉ báo, và chỉ đọc README.md, CLAUDE.md | R-8 | C-84; C-15 |
| KL-27 | Repo này còn private: người lạ chưa tải được bản phát hành, chưa gọi được Action, chưa `cargo install --git` được. Mở repo là quyết định của chủ dự án | R-7 | C-23; C-85 |
| KL-28 | Gói phương pháp chỉ cho máy kiểm hình thức: đủ cột, đúng loại, có trace; luật tên chỉ là phép đoán và chỉ báo (C-87). Chia có hợp lý không, câu viết lại của một bước có đúng nghĩa nguồn không, thì dựa vào cold read (SR-15) và chủ dự án ở cổng 1 (C-71). Lời dặn đọc nguồn không ép được agent đọc (K-1) | R-3, R-6 | C-71; C-87; K-1 |
| KL-29 | Địa chỉ nguồn trong gói chỉ được `kiem_doan` khớp lúc viết gói; CI không có kho nên không kiểm lại khi nguồn hay địa chỉ đổi | R-6 | C-71; KL-1 |
| KL-30 | "Không chép nguyên văn" trong gói chỉ dựa vào người viết gói và cold read; máy không kiểm. Người lạ không có kho (KL-1) thì địa chỉ `acf method` in ra họ không mở được | R-6 | C-71; KL-1 |
| KL-31 | Kho cục bộ chỉ tốt bằng các tệp người dùng đặt vào: chuyển PDF, EPUB sang chữ là việc của người dùng, và quyền dùng tài liệu là của người dùng; framework không đưa ý kiến luật | R-6 | C-75; C-77 |
| KL-32 | Sửa một tệp trong kho cục bộ thì địa chỉ các đoạn sau chỗ sửa dịch đi, câu trích cũ thành `no address` hay `no match`: máy báo, nhưng không tự sửa địa chỉ | R-6 | C-77 |
| KL-33 | SR-41 chỉ chặn khi nguồn là kho nằm trong repo (C-92). Nguồn là chương trình ngoài (gói trả phí, bộ não) chỉ báo, như KL-15; tài liệu không được phép đưa vào repo thì câu trích chỉ được kiểm trên máy người dùng | R-6 | C-40; C-77; C-92 |
| KL-34 | Địa chỉ trong gói DDD (SR-35) là địa chỉ của bộ não. Số mục trong kho cục bộ tính theo tiêu đề của tệp người dùng tự chuyển, nên không bảo đảm trùng: địa chỉ của gói chỉ mở đúng bằng bộ não hay gói cùng cách đánh số (KL-30 vẫn còn) | R-6 | C-71; C-91 |
| KL-35 | Trong lúc kho mở khoá có hạn (C-93), agent sửa được sách, nên câu trích sai có thể được che bằng sách bị sửa; thay đổi còn trong lịch sử git nhưng không ai soát | R-6 | C-93; K-1 |
| KL-36 | SR-41 chỉ xét câu trích đúng mẫu. Câu không có dấu, hay viết khác mẫu (tên sách đứng trước địa chỉ), thì lọt, như KL-10 | R-6 | C-92 |
| KL-37 | `acf ref search` quét toàn văn và SR-41 hỏi nguồn một lần cho mỗi câu trích; chưa có giới hạn cỡ kho, kho lớn thì chậm | R-6 | C-91 |
| KL-38 | Chuẩn hoá NFC của `acf ref verify` chỉ phủ chữ Latin dựng sẵn (U+00C0–U+024F, U+1E00–U+1EFF) và dấu U+0300–U+036F, đủ cho tiếng Việt; chữ viết khác (Hy Lạp, Cyrillic, Hangul…) so nguyên dạng, nên dạng tổ hợp và dựng sẵn của chúng không khớp. Nguồn ngoài (SR-40) so theo quy tắc riêng của nó | R-6 | C-95 |
| KL-39 | SR-44 và SR-45 chỉ thấy hình thức: đủ cột, đủ hai phương án. Agent có thể ghi một phương án yếu cho đủ số; chất lượng phân tích chỉ có cold read soát, không tất định | R-3 | C-98 |
| KL-40 | Quyết định nào là "kiến trúc" (mỗi phương án có được mất đáng kể, K-22) do agent xếp loại; quyết định bị xếp nhầm là nhỏ thì không vào bảng và không check nào thấy. Framework cũng không ép xét lại quyết định theo định kỳ (hệ quả hai của luật một, K-21) | R-3, R-5 | C-98 |
| KL-12 | SR-3 chỉ thấy lần ghi qua công cụ ghi tệp của agent; ghi qua lệnh shell (`sed`, `echo >`) thì không được cảnh báo. Cổng merge vẫn bắt | R-2 | K-7; cold read 2 (B6) |

## 3. Slices

Chủ dự án chốt ở cổng 2 ngày 12/12/2026 (C-74). Lát chỉ đóng khi Proof 1 và Proof 2 xanh trên R của lát; SR của từng lát viết ở bước 4 khi lát mở.

| ID | Slice | Requirements | Competency questions | Order | Status | Trace |
|---|---|---|---|---|---|---|
| SL-1 | MVP: người lạ `cargo install` được `acf`, `acf init` sinh hồ sơ thư mục từ mẫu nhúng, `acf check` chạy Proof 1 trên hồ sơ đó | R-7 | | 1 | closed | C-74; C-73; C-76 |
| SL-2 | `acf.toml` thay chỗ ghi cứng; `acf guard install`; GitHub Action; bản build trên Releases | R-2, R-7 | | 2 | closed | C-74; C-70; C-85 |
| SL-2b | Gói phương pháp: `acf init --method`, `acf method`; gói DDD đầu tiên (bước chia subdomain, cột, luật kiểm) | R-3, R-6 | | 3 | closed | C-74; C-71; C-90 |
| SL-2c | Gói nguồn: giao kèo cắm nguồn (tra, đọc đoạn, kiểm câu) và gói kho cục bộ miễn phí; gói trả phí và bộ não cắm vào cùng giao kèo | R-6 | | 4 | closed | C-77; C-75; C-90; C-97 |
| SL-2d | Ba luật của kiến trúc phần mềm: bản ghi trade-off cho quyết định kiến trúc (C-n, D-n), có check; cách chia cấp thư mục là tùy chọn của mỗi dự án | R-3, R-5 | | 5 | open | C-98 |
| SL-3 | `acf status`, `acf gate`, `acf slice`, `acf new` | R-3 | CQ-1, CQ-5 | 6 | planned | C-74; C-68; C-97 |
| SL-4 | Dự án đã có code, agent khác | R-7 | | 7 | planned | C-74; C-73 (sau vòng đầu) |
