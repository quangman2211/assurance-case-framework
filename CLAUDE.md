# Assurance Case Framework: bối cảnh cho agent

Đọc tệp này trước khi làm bất cứ việc gì trong repo.

## Repo này là gì

Đây là framework để agent làm phần mềm **mà chủ dự án không cần soát**. Chủ dự án không bao giờ đọc lại sản phẩm của agent, nên mọi thiết kế phải dùng được mà không cần người kiểm. Mỗi lát làm ra một **assurance case** gồm:
- claim: R do chủ dự án quyết;
- lập luận: S, K ⊢ R;
- bằng chứng: phép kiểm chạy xanh.

Trong lập luận, S là Specification, K là quy luật của môi trường, R là yêu cầu.

- **Tên:** "Assurance Case Framework", chủ dự án chốt ngày 11/12/2026, giữ sau khi tra trùng ngày 12/12/2026 (C-47).
- **Loại:** framework về quy trình và bảo đảm. **Không phải** một cách thiết kế như DDD.
  - Framework chứa SDD: Specification viết trước code.
  - Các cách thiết kế (DDD, ADD…) cắm vào bên trong.
- **Lõi:** assurance case của mỗi lát, cùng quy tắc chỉ chủ dự án được đổi claim. Phần còn lại là khung, hoặc là phần thay được. Xem `drafts/positioning-and-core.md` mục 3.
- **Lịch sử:** repo tách ra từ `../cong-thuc-phan-mem` (framework cũ). Bản nháp đầu tiên ở `../cbok/framework-mau`.

## Xem tình hình ở đâu

Tệp này không tả tình hình, vì câu tả tình hình cũ đi mà không check nào đỏ (C-84, D-23). Xem ở chỗ máy giữ:

- Repo `quangman2211/assurance-case-framework`, nhánh chính `master`. Worktree `dogfood` (nhánh `worktree-dogfood`) dùng framework để build chính nó.
- SR nào đã có check: [checks/sr-map.toml](checks/sr-map.toml). SR có `checks = []` là chưa có.
- Lát nào đang mở: bảng Slices trong [solution-space/specification.md](solution-space/specification.md).
- Điều còn chờ trả lời: bảng Unknowns trong [problem-space/domain-knowledge.md](problem-space/domain-knowledge.md). Lựa chọn đã chốt: [choices.md](choices.md).
- Phần chưa chốt: [drafts/](drafts/). Phần nào chốt thì chuyển đi rồi xoá khỏi nháp.
- Câu trong tệp này hay README đã cũ: chạy `checks doc-read` rồi giao cho một phiên agent mới (SR-33).

## Cấu trúc

| Đường dẫn | Nội dung |
|---|---|
| `README.md` | Problem, ba cột, Proof 1 và 2, lifecycle 9 bước, who edits what, early solution ideas |
| `vocabulary.md` | Thuật ngữ chuẩn: prefLabel tiếng Anh (ưu tiên schema.org), altLabel tiếng Việt, nguồn |
| `templates/problem-space.md` | Template problem space: Ends, Business Policy, Influencer, Assessment, R, K, PH, Glossary (SKOS), Unknowns |
| `templates/solution-space.md` | Specification (SR, Argument S, K ⊢ R, known limitations) và Design (architecture characteristics, bounded contexts, decisions, design constraints) |
| `examples/bo-nao/` | Ví dụ áp dụng framework cho bộ não: problem space (viết lại từ lần thử 11/12/2026) và solution space (viết ngược từ code đã có, 12/12/2026) |
| `figures/*.svg` | Hình |
| `drafts/` | Phân tích chưa chốt. Phần nào chốt thì chuyển vào README hoặc mẫu, rồi xoá khỏi nháp |
| `sources.md` | Bản gốc đã đọc và những chỗ đã sửa sau khi đọc |

## Khái niệm chính

- **Ba cột:**
  - Problem space: thế giới, không nhắc tới phần mềm.
  - Specification: lời hứa ở cửa, khách thấy được.
  - Design: bên trong máy.

  Trace ("vì sao") chỉ đi một chiều, từ phải sang trái. Dòng nào không truy được về R còn hiệu lực là dòng thừa.
- **Proof 1:** S, K ⊢ R. Không cần biết bên trong máy.
- **Proof 2:** code thoả S, tức các phép kiểm chạy xanh.
- **K** là quy luật không đổi theo thời gian của môi trường, kể cả hành vi của agent và người. Những thứ không phải K thì ghi chỗ khác:
  - lịch sử: ghi vào Motivating Scenarios;
  - số liệu tại một thời điểm: ghi vào "As-is process";
  - K cần có nhưng chưa đúng: ghi vào "Unknowns".
- **Vòng đời 9 bước:**
  1. Chủ dự án kể vấn đề.
  2. Agent viết problem space.
  3. Chủ dự án xác nhận R.
  4. Agent viết Specification.
  5. Proof 1.
  6. Một agent mới thử đoán.
  7. Viết phép kiểm (đỏ).
  8. Design và code.
  9. Proof 2 (xanh).
- **Mô hình 4 ô** (chốt 12/12/2026, C-52; README mục Choices: four quadrants; nguồn: tài liệu riêng của chủ dự án, *Mô hình 4 ô quyết định khi làm việc với agent*, không nằm trong repo). Hai trục: công khai/riêng × sự thật/lựa chọn.
  - Ô ①: agent tra bộ não, ghi thành K.
  - Ô ②: agent tự quyết, ghi vào Design hoặc ADR.
  - Ô ③: chủ dự án cung cấp một lần.
  - Ô ④: chỉ chủ dự án quyết; agent không đề xuất đáp án.
- **Bộ não** (`../bo-nao-phan-mem`, MCP "Bo-Nao"): một IR system, đóng vai retriever trong RAG. Nó trả đoạn nguyên văn kèm chỗ trích và không tự viết câu trả lời. `kiem_doan` kiểm trích dẫn khớp từng chữ.

## Quy tắc làm việc

- **Thuật ngữ:** tiêu đề mục, tên cột, tên tệp và từ khoá dùng prefLabel tiếng Anh trong `vocabulary.md` (ưu tiên schema.org, rồi chuẩn của ngành, cuối cùng mới đặt mới và khai "coined"). Câu chữ nội dung viết bằng tiếng của người dùng. Chủ dự án chốt ngày 11/12/2026.

- **Ngôn ngữ (C-67):** nói chuyện với chủ dự án bằng tiếng Việt; chủ dự án là "anh", agent xưng "em". Cái của chủ dự án (hồ sơ dogfood, `choices.md`, `drafts/`, tệp này) viết tiếng Việt. Cái nhiều người dùng (README, `templates/`, `vocabulary.md`, `examples/`, hình, thông báo của check) viết tiếng Anh, vì repo mã nguồn mở cho người nhiều nước. Không đặt câu hỏi kiểm tra kiểu đố khi giải thích.
- **Tên và quyết định là của chủ dự án.** Agent chỉ đưa ra các lựa chọn, không tự chốt. Có lần agent tự đặt tên thư mục và bị nhắc "Anh chưa chốt tên mà".
- **Không đổi R, BP, Objective hay prefLabel trong Glossary.** Gặp điều bất ngờ thì ghi vào "Unknowns", không tự sửa.
- **Sơ đồ luôn là hình, không bao giờ vẽ bằng ký tự ASCII.**
  - Viết tệp SVG bằng Python, màu ghi rõ, nền trắng.
  - Render bằng Edge headless ra PNG trong scratchpad rồi xem lại trước khi báo xong.
  - Lệnh render: `msedge --headless=new --screenshot=<png> --window-size=W,H file:///<svg>`.
- **Nguồn:** dẫn địa chỉ trong bộ não (`isbn-…` mục N). Điều gì viết từ trí nhớ, chưa tra, thì ghi rõ là chưa tra. Bản gốc nằm ở `../cbok/framework-mau/ban-goc/` và **không đưa vào repo** vì bản quyền.
- **Xong một việc thì agent tự commit (bằng bot) và mở PR, không hỏi (C-46).** PR không chạm tệp khoá: agent tự merge khi mọi check bắt buộc (`.github/branch-protection.json`) xanh. PR chạm tệp khoá (CODEOWNERS): chờ chủ dự án duyệt rồi mới merge. Tải tài liệu về phải xin phép trước.

## Việc còn mở

Chủ dự án quyết:
- Giá mỗi lượt của gói trả phí (C-75, C-77), sau khi có người dùng thử.
- Chỗ chủ dự án ghi số lần phải tự soát (O-1, C-78).

Agent làm (đã chốt, C-52, C-53, C-64 tới C-67):
- ~~Đổi mẫu và thêm check theo nháp mục 7.5~~: xong 12/12/2026. Còn: `kiem_doan` chưa chạy được ở CI vì cần bộ não.
- Project corpus (C-65): ~~lệnh tra, đọc dòng theo mã, kiểm câu trích; liên kết SR → hàm~~ xong (SR-22, `checks corpus`); ~~check CI kiểm câu dẫn lời chủ dự án~~ xong (SR-23).
- ~~Chuyển phần nhiều người dùng sang tiếng Anh (C-67): README, `templates/`, `vocabulary.md`, `examples/`, hình, thông báo của check~~: xong 12/12/2026 (PR #36 tới #43). Check nhận dấu cả hai thứ tiếng (D-17); dấu đọc từ hồ sơ tiếng Việt ("Tình trạng", "chưa đạt"…) giữ nguyên.
- Cổng 1 và 2 của repo này đã qua (C-72 tới C-74); bảng lát ở `solution-space/specification.md` mục 3. SL-1 (`acf --version`, `acf init`, `acf check`) xong phần agent, R-7 đạt trong vòng đầu; chờ chủ dự án ở cổng 3. Lát kế tiếp: SL-2.
- Lượt chốt 12/12/2026 (C-76 tới C-81): SL-1 đóng, lát kế tiếp SL-2, rồi SL-2b, SL-2c (gói nguồn), SL-3. Agent làm: check đối chiếu Subdomains, Slices với dòng C (C-79); đổi prefLabel "Business" thành "business domain" ở `vocabulary.md`, README, hình (C-80); Problem Frames và ADD thành gói phương pháp sau gói DDD (C-81).
- Pipeline có cổng (C-68) và vertical slice (C-69), mỗi việc một PR: README mục Lifecycle viết lại theo ba cổng, kèm hình; mẫu (cột xác nhận ở cổng, mục Slices trong Specification, Decisions chạm đánh đổi có Trace C-n); `vocabulary.md` (gate, slice plan, story map, architecture quantum, có nguồn đã tra); check giữ thứ tự cổng, lát, và D chạm đánh đổi cần C-n; hồ sơ dogfood đi qua cổng 1 và 2.
- Gói phương pháp (C-71), lát SL-2b: `acf init --method`, `acf method`; gói DDD đầu tiên (bước chia subdomain có nguồn, cột Business domain, Actor, Use cases, Entities, luật kiểm tên và trace).
- CLI `acf` (C-70), mỗi bước một PR: `acf.toml` thay chỗ ghi cứng (chạm guard, chờ duyệt); nhúng mẫu, `acf init`; gộp lệnh kiểm thành `acf check`, thêm `status`, `gate`, `slice`, `new`; GitHub Action và bản phát hành; README mục cài đặt.
