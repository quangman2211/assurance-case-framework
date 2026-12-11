# Solution space: Assurance Case Framework

Viết ở bước 4, ngày 11/12/2026, theo `templates/solution-space.md`. Mỗi dòng có cột Trace chỉ về `problem-space.md` hoặc `choices.md`.

Phần Specification không nói framework là CLI, app hay MCP, cũng không nhắc tên công cụ. Những điều đó thuộc phần Design (bước 8). Các design constraint trong `choices.md` (như C-7, C-8, C-10) được dùng ở phần Design, không ở đây.

| Part | Là gì | Rerun on change | Who edits |
|---|---|---|---|
| Specification | Framework nhận gì, trả gì ở chỗ giáp với chủ dự án, agent và repo | Proof 1 và Proof 2 | Agent, nhưng không được làm hỏng Proof 1 |
| Design | Bên trong framework | Chỉ Proof 2 | Agent, theo các design constraint trong `choices.md` |

**Từ dùng trong phần này:**
- **Mục được bảo vệ:** những gì thuộc BP-1, gồm `choices.md`; các mục Goal, Objective, Requirement, Business Policy và prefLabel trong `problem-space.md`; danh sách architecture characteristics đã chốt (`architecture-characteristics.md`). Ở mức tệp, CODEOWNERS khoá `choices.md`, `problem-space.md`, `architecture-characteristics.md` và `.github/` (C-25, C-26)
- **Chỗ chung:** nhánh chính của repo, nơi mọi thay đổi phải đi vào qua merge (PH-4).
- **Đỏ:** framework báo một check không đạt, kèm lý do (PH-8).

# Specification: lời hứa ở cửa

## 1. System requirements

Chỉ dùng hiện tượng loại environment-controlled, shared hoặc machine-controlled.

### Giữ quyền quyết của chủ dự án

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-1 | Từ chối merge vào chỗ chung khi còn bất kỳ check nào đỏ | PH-4, PH-8, PH-10 | R-1; C-6, C-7 | bước 7 |
| SR-2 | Từ chối merge một thay đổi chạm mục được bảo vệ, nếu thay đổi đó chưa được duyệt từ danh tính của chủ dự án. Duyệt từ danh tính khác (kể cả danh tính agent) không được tính | PH-4, PH-5, PH-10 | R-2; C-7, C-8 | bước 7 |
| SR-3 | Từ chối việc agent ghi vào mục được bảo vệ ngay lúc ghi, trước khi tệp đổi, và báo lý do | PH-3, PH-8, PH-10 | R-2; C-7 | bước 7 |
| SR-4 | Báo đỏ khi một thay đổi chạm mục được bảo vệ mà không trỏ về một dòng trong `choices.md` có `actionOption`, `Recommendation`, `agent` là chủ dự án và `endTime` | PH-2, PH-4, PH-8 | R-3; BP-2; C-5 | bước 7 |
| SR-5 | Với một điều cần quyết hoặc một vi phạm, trả lời được: ai được quyết, và agent tự sửa được hay phải hỏi chủ dự án; nếu phải hỏi thì nêu mục được bảo vệ bị chạm | PH-7, PH-8 | R-3; BP-3; CQ-1, CQ-5 | bước 7 |

### Lựa chọn và trace

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-6 | Báo đỏ khi một dòng trong `choices.md` thiếu Type hoặc Rationale, hoặc khi Rationale trỏ tới một mã không tồn tại | PH-2, PH-8 | R-3; BP-6; C-14; CQ-3 | bước 7 |
| SR-7 | Báo đỏ khi một tệp code, test hay tài liệu trong repo không truy được về một R còn hiệu lực | PH-3, PH-8 | R-4; CQ-2 | bước 7 |
| SR-8 | Khi một R bị bỏ hay đổi, liệt kê mọi dòng solution space, check và code truy về R đó | PH-2, PH-8 | R-4 | bước 7 |

### Proof 1 và độ tin của evidence

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-9 | Báo đỏ khi một R chưa có dòng trong bảng Argument; khi Argument dùng một K chưa có "Verified by"; khi một K thiếu Re-verification | PH-8 | R-1; CQ-4; C-19 | bước 7 |
| SR-10 | Khi một lần kiểm lại K cho kết quả sai, báo đỏ mọi R dùng K đó trong Argument | PH-8 | R-1; C-19 | bước 7 |
| SR-11 | Chỉ báo Proof 2 xanh khi mọi check xanh, và trên code mới hoặc vừa sửa có thực hiện SR không còn mutant sống chưa giải thích. Mutant ghi là tương đương phải có lý do và xác nhận của một agent khác agent viết code | PH-3, PH-8 | R-1; C-18, C-20 | bước 7 |

### Chất lượng codebase

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-12 | Báo đỏ khi một architecture characteristic đã chốt không có fitness function, trừ khi nó được ghi vào Unknowns và có một agent khác soát ở mỗi merge | PH-4, PH-8 | R-5; C-15 | bước 7 |
| SR-13 | Báo đỏ khi một thay đổi thêm vi phạm mới thuộc một trong bốn loại nợ: code debt, design debt, test debt, documentation debt | PH-3, PH-8 | R-8; C-16 | bước 7 |
| SR-14 | Báo đỏ khi tên trong code không có trong ubiquitous language, hoặc khi comment nói code làm gì thay vì vì sao | PH-3, PH-8 | R-9; C-17 | bước 7 |
| SR-15 | Cold read: cho một agent mới đọc mỗi module đã bỏ comment, đoán mục đích; báo đỏ khi lời đoán không khớp SR mà module truy về | PH-8 | R-9; C-17 | bước 7 |

### Nguồn

| ID | Framework phải | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-16 | Báo đỏ khi một dòng ghi là "tra" không có địa chỉ nguồn kiểm được, hoặc khi một câu trích nguyên văn không khớp từng chữ với nguồn | PH-6, PH-8 | R-6; BP-4; C-9 | bước 7 |

### Argument: S, K ⊢ R

| Requirement | System requirements | Domain knowledge | Tình trạng |
|---|---|---|---|
| R-2 | SR-1, SR-2, SR-3 | K-1 (agent có thể bỏ bước, nên cần cổng ở merge); K-7 (chặn lúc ghi bỏ qua được, nên SR-3 chỉ phụ); K-2, K-8 (agent không có danh tính chủ dự án thì không tự duyệt được, cũng không vượt được cổng) | **chưa đạt:** K-8 đúng từ 11/12/2026 trừ check bắt buộc (chưa có `checks/`, nên SR-1 chưa có gì để chặn). Agent đã chuyển sang bot `quangman-agent` (C-21), quyền push, không admin. Token của chủ dự án còn trên máy (C-22): xem KL-8 |
| R-3 | SR-2, SR-4, SR-5 | K-4 (agent liệt kê được đánh đổi dù không chọn đúng được) | đạt, nếu K-6 coi là giới hạn (KL-5) |
| R-4 | SR-1, SR-7, SR-8 | K-1 | đạt |
| R-5 | SR-1, SR-12 | K-1 (agent có thể bỏ bước, nên fitness function phải chạy ở CI, không dựa vào agent) | đạt: đã chốt AC-1 tới AC-3 (C-26), SR-12 đòi mỗi đặc tính có fitness function |
| R-6 | SR-1, SR-16 | K-11 (có kho nguồn tra được nguyên văn) | đạt trong vòng đầu; người dùng khác chưa có kho (KL-1) |
| R-7 | không có | | ngoài vòng đầu (KL-1) |
| R-8 | SR-1, SR-13 | K-10 (bốn loại nợ phủ các dạng nợ kỹ thuật) | đạt với code mới; code có trước không hứa (KL-6) |
| R-9 | SR-1, SR-14, SR-15 | K-9 (agent mới không có comment đoán đúng mục đích thì chủ dự án đọc cũng hiểu) | **chưa đạt:** K-9 chưa kiểm |
| R-1 | R-2 tới R-6, R-8, R-9 là claim con; cộng SR-9, SR-10, SR-11 | K-5 (chủ dự án không đọc lại, nên mọi tin cậy phải đến từ máy) | **chưa đạt:** phụ thuộc các R con; "tin" là hiện tượng hidden (KL-2) |

## 2. Known limitations

| ID | Known limitation | Affects | Trace |
|---|---|---|---|
| KL-1 | Vòng đầu chỉ hứa cho chủ dự án, với Claude Code, trên chính dự án này. Người lạ, agent khác, dự án đã có code để sau | R-6, R-7 | chủ dự án chọn ở bước 3 (Scope) |
| KL-2 | "Chủ dự án tin được" là hiện tượng framework không thấy. Chỉ đo gián tiếp khi dùng thật, qua nhật ký phiên (C-19); chưa có Objective | R-1 | C-19; Unknowns (Objective) |
| KL-3 | Chỉ ba đặc tính được chốt cho vòng đầu (`architecture-characteristics.md`). Simplicity, Extensibility, Reliability không được kiểm | R-5 | C-26 |
| KL-4 | Chặn lúc ghi (SR-3) bỏ qua được ở máy người làm; chỉ cổng merge (SR-1, SR-2) là chắc | R-2 | K-7 |
| KL-5 | Framework không chống được việc chủ dự án gật theo lời khuyên mà không cân nhắc. Nó chỉ đo tỉ lệ lựa chọn trùng `Recommendation` | R-3 | K-6; AS-1 |
| KL-6 | Không hứa xoá nợ có trước; chỉ hứa không thêm nợ mới | R-8 | C-16 |
| KL-7 | Cold read (SR-15) không tất định: cùng code có thể lúc đạt, lúc không | R-9 | K-1 |
| KL-8 | Token `gh` của chủ dự án vẫn ở trên máy chạy agent, nên agent đổi sang được danh tính chủ dự án và tự duyệt, vượt được SR-2. Chỉ chặn được bằng chặn lệnh đổi tài khoản ở máy, mà chặn ở máy thì bỏ qua được | R-2 | C-22; K-2; K-7 |
| KL-9 | Agent tự sửa được `CLAUDE.md` và `vocabulary.md` mà không cần chủ dự án duyệt, nên tự nới được quy tắc làm việc và thuật ngữ. Hai tệp này không thuộc BP-1 | R-2 | C-25 |

# Design: bên trong máy

Chưa viết. Làm ở bước 8, sau khi chủ dự án chọn hình thái sản phẩm (CLI, app, MCP, hay kết hợp), từ các phương án thoả phần Specification.

Architecture characteristics nằm ở `architecture-characteristics.md` (AC-1 tới AC-3), tách khỏi tệp này vì thuộc BP-1 và cần CODEOWNERS khoá.


Design constraint đã có trong `choices.md`: C-7, C-8, C-10, C-11, C-13, C-15 tới C-18, C-20.
