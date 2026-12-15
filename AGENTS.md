# Assurance Case Framework: bối cảnh cho agent

Tệp dặn chung cho mọi agent (C-148). Claude Code đọc `CLAUDE.md`, tệp ấy chỉ nạp tệp này.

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
- **Lõi:** assurance case của mỗi lát, cùng quy tắc chỉ chủ dự án được đổi claim. Phần còn lại là khung, hoặc là phần thay được. Xem `assurance-case/evidence/positioning-and-core.md` mục 3.
- **Lịch sử:** repo tách ra từ `../cong-thuc-phan-mem` (framework cũ). Bản nháp đầu tiên ở `../cbok/framework-mau`.

## Xem tình hình ở đâu

Tệp này không tả tình hình, vì câu tả tình hình cũ đi mà không check nào đỏ (C-84, D-23). Xem ở chỗ máy giữ (`acf status` in gộp các mục dưới đây, kèm số dòng):

- Repo `quangman2211/assurance-case-framework`, nhánh chính `master`. Worktree `dogfood` (nhánh `worktree-dogfood`) dùng framework để build chính nó.
- SR nào đã có check: [acf/sr-map.toml](acf/sr-map.toml). SR có `checks = []` là chưa có.
- Lát nào đang mở: bảng Slices trong [assurance-case/solution-space/specification.md](assurance-case/solution-space/specification.md).
- Điều còn chờ trả lời: bảng Unknowns trong [assurance-case/problem-space/domain-knowledge.md](assurance-case/problem-space/domain-knowledge.md). Lựa chọn đã chốt: [assurance-case/choices.md](assurance-case/choices.md).
- Bằng chứng và phân tích (cold read, doc read, tra tên…): [assurance-case/evidence/](assurance-case/evidence/). Không còn khái niệm nháp (C-115): điều chưa chốt ghi vào Unknowns, phân tích trước khi chọn ghi ở thân PR.
- Câu trong tệp này hay README đã cũ: chạy `acf docs prompt` rồi giao cho một phiên agent mới (SR-33).

## Cấu trúc

| Đường dẫn | Nội dung |
|---|---|
| `README.md` | Problem, ba cột, Proof 1 và 2, lifecycle 9 bước, who edits what, early solution ideas |
| `vocabulary.md` | Thuật ngữ chuẩn: prefLabel tiếng Anh (ưu tiên schema.org), altLabel tiếng Việt, nguồn |
| `acf/` | Crate Rust `acf` (C-111): CLI `acf` ở `src/`, tệp chạy `guard` ở `guard/` (C-122), bảng SR → check `sr-map.toml`, mẫu ở `templates/` |
| `acf/templates/problem-space.md` | Template problem space: Ends, Business Policy, Influencer, Assessment, R, K, PH, Glossary (SKOS), Unknowns |
| `acf/templates/solution-space.md` | Specification (SR, Argument S, K ⊢ R, known limitations) và Design (architecture characteristics, bounded contexts, decisions, design constraints) |
| `figures/*.svg` | Hình |
| `assurance-case/` | Hồ sơ assurance case của chính repo này (dogfood, C-116, C-132): `choices.md`, `architecture-characteristics.md`, `problem-space/`, `solution-space/`, `evidence/` |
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

- **Ngôn ngữ (C-67):** nói chuyện với chủ dự án bằng tiếng Việt; chủ dự án là "anh", agent xưng "em". Cái của chủ dự án (hồ sơ dogfood `assurance-case/`, tệp này) viết tiếng Việt. Cái nhiều người dùng (README, `templates/`, `vocabulary.md`, `examples/`, hình, thông báo của check) viết tiếng Anh, vì repo mã nguồn mở cho người nhiều nước. Không đặt câu hỏi kiểm tra kiểu đố khi giải thích.
- **Tên và quyết định là của chủ dự án.** Agent chỉ đưa ra các lựa chọn, không tự chốt. Có lần agent tự đặt tên thư mục và bị nhắc "Anh chưa chốt tên mà".
- **Không đổi R, BP, Objective hay prefLabel trong Glossary.** Gặp điều bất ngờ thì ghi vào "Unknowns", không tự sửa.
- **Sơ đồ luôn là hình, không bao giờ vẽ bằng ký tự ASCII.**
  - Viết tệp SVG bằng Python, màu ghi rõ, nền trắng.
  - Render bằng Edge headless ra PNG trong scratchpad rồi xem lại trước khi báo xong.
  - Lệnh render: `msedge --headless=new --screenshot=<png> --window-size=W,H file:///<svg>`.
- **Nguồn:** dẫn địa chỉ trong bộ não (`isbn-…` mục N). Điều gì viết từ trí nhớ, chưa tra, thì ghi rõ là chưa tra. Bản gốc nằm ở `../cbok/framework-mau/ban-goc/` và **không đưa vào repo** vì bản quyền.
- **Xong một việc thì agent tự commit (bằng bot) và mở PR, không hỏi, nhưng không tự merge (C-151, thay C-46).** Mở PR rồi báo bộ điều phối (phiên home), kết thúc lượt để nhận tin. Bộ điều phối giao PR cho một phiên review; báo cáo review là bình luận trên PR (`gh pr view <số> --comments`). Có lỗi thì sửa trong chính PR. Chỉ merge khi review đạt và mọi check bắt buộc (`.github/branch-protection.json`) xanh. PR chạm tệp khoá (CODEOWNERS): chờ chủ dự án duyệt rồi mới merge. Tải tài liệu về phải xin phép trước.

## Việc còn mở

Chủ dự án quyết:
- Giá mỗi lượt của gói trả phí (C-75, C-77), sau khi có người dùng thử.
- Chỗ chủ dự án ghi số lần phải tự soát (O-1, C-78).
- Có mở repo cho người lạ không, và khi nào (KL-27, C-23).

Agent làm:
- Lát theo bảng Slices ở `assurance-case/solution-space/specification.md` mục 3: lát `open` là lát đang làm, lát `planned` làm theo cột Order. Việc còn thiếu của từng lát nằm ở Unknowns (`assurance-case/problem-space/domain-knowledge.md`) và ở dòng SR có `checks = []` trong `checks/sr-map.toml`.
- Ngoài bảng lát: Problem Frames và ADD thành gói phương pháp sau gói DDD (C-81); `kiem_doan` chưa chạy ở CI vì cần bộ não.
- Giới hạn đã biết của từng R: cột cuối bảng Argument và bảng Known limitations, cùng tệp Specification.
