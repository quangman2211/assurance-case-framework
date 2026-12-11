# Assurance Case Framework: bối cảnh cho agent

Đọc tệp này trước khi làm bất cứ việc gì trong repo.

## Repo này là gì

Đây là framework để agent làm phần mềm **mà chủ dự án không cần soát**. Chủ dự án không bao giờ đọc lại sản phẩm của agent, nên mọi thiết kế phải dùng được mà không cần người kiểm. Mỗi lát làm ra một **assurance case** gồm:
- claim: R do chủ dự án quyết;
- lập luận: S, K ⊢ R;
- bằng chứng: phép kiểm chạy xanh.

Trong lập luận, S là Specification, K là quy luật của môi trường, R là yêu cầu.

- **Tên:** "Assurance Case Framework", chủ dự án chốt ngày 11/12/2026.
- **Loại:** framework về quy trình và bảo đảm. **Không phải** một cách thiết kế như DDD.
  - Framework chứa SDD: Specification viết trước code.
  - Các cách thiết kế (DDD, ADD…) cắm vào bên trong.
- **Lõi:** assurance case của mỗi lát, cùng quy tắc chỉ chủ dự án được đổi claim. Phần còn lại là khung, hoặc là phần thay được. Xem `drafts/positioning-and-core.md` mục 3.
- **Lịch sử:** repo tách ra từ `../cong-thuc-phan-mem` (framework cũ). Bản nháp đầu tiên ở `../cbok/framework-mau`.

## Trạng thái (11/12/2026)

- Repo private `quangman2211/assurance-case-framework`, commit đầu `64a4539` trên `master`. Worktree `dogfood` (nhánh `worktree-dogfood`) dùng framework để build chính nó.
- Có mẫu cho problem space và solution space, và ví dụ problem space của bộ não.
- Bộ kiểm `checks/` (Rust) chạy ở CI: Proof 1, giữ R-2, SR-4, SR-7, SR-12, SR-16, SR-18, nợ code, mutation testing. Bảng SR → check ở `checks/sr-map.toml`.
- `drafts/positioning-and-core.md` gồm định vị, lõi, chín bước, cách thiết kế cắm vào, và ghép mô hình 4 ô với bộ não (mục 7). Tất cả **chưa chốt**.

## Cấu trúc

| Đường dẫn | Nội dung |
|---|---|
| `README.md` | Problem, ba cột, Proof 1 và 2, lifecycle 9 bước, who edits what, early solution ideas |
| `vocabulary.md` | Thuật ngữ chuẩn: prefLabel tiếng Anh (ưu tiên schema.org), altLabel tiếng Việt, nguồn |
| `templates/problem-space.md` | Template problem space: Ends, Business Policy, Influencer, Assessment, R, K, PH, Glossary (SKOS), Unknowns |
| `templates/solution-space.md` | Specification (SR, Argument S, K ⊢ R, known limitations) và Design (architecture characteristics, bounded contexts, decisions, design constraints) |
| `examples/bo-nao/` | Ví dụ áp dụng framework cho bộ não. Bảng K vẫn ghi lịch sử, chưa theo hướng dẫn mới |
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
- **Mô hình 4 ô** (đang cân nhắc, nguồn: tài liệu riêng của chủ dự án, *Mô hình 4 ô quyết định khi làm việc với agent*, không nằm trong repo). Hai trục: công khai/riêng × sự thật/lựa chọn.
  - Ô ①: agent tra bộ não, ghi thành K.
  - Ô ②: agent tự quyết, ghi vào Design hoặc ADR.
  - Ô ③: chủ dự án cung cấp một lần.
  - Ô ④: chỉ chủ dự án quyết; agent không đề xuất đáp án.
- **Bộ não** (`../bo-nao-phan-mem`, MCP "Bo-Nao"): một IR system, đóng vai retriever trong RAG. Nó trả đoạn nguyên văn kèm chỗ trích và không tự viết câu trả lời. `kiem_doan` kiểm trích dẫn khớp từng chữ.

## Quy tắc làm việc

- **Thuật ngữ:** tiêu đề mục, tên cột, tên tệp và từ khoá dùng prefLabel tiếng Anh trong `vocabulary.md` (ưu tiên schema.org, rồi chuẩn của ngành, cuối cùng mới đặt mới và khai "coined"). Câu chữ nội dung viết bằng tiếng của người dùng. Chủ dự án chốt ngày 11/12/2026.

- **Ngôn ngữ:** tiếng Việt. Chủ dự án là "anh", agent xưng "em". Không đặt câu hỏi kiểm tra kiểu đố khi giải thích.
- **Tên và quyết định là của chủ dự án.** Agent chỉ đưa ra các lựa chọn, không tự chốt. Có lần agent tự đặt tên thư mục và bị nhắc "Anh chưa chốt tên mà".
- **Không đổi R, BP, Objective hay prefLabel trong Glossary.** Gặp điều bất ngờ thì ghi vào "Unknowns", không tự sửa.
- **Sơ đồ luôn là hình, không bao giờ vẽ bằng ký tự ASCII.**
  - Viết tệp SVG bằng Python, màu ghi rõ, nền trắng.
  - Render bằng Edge headless ra PNG trong scratchpad rồi xem lại trước khi báo xong.
  - Lệnh render: `msedge --headless=new --screenshot=<png> --window-size=W,H file:///<svg>`.
- **Nguồn:** dẫn địa chỉ trong bộ não (`isbn-…` mục N). Điều gì viết từ trí nhớ, chưa tra, thì ghi rõ là chưa tra. Bản gốc nằm ở `../cbok/framework-templates/ban-goc/` và **không đưa vào repo** vì bản quyền.
- **Xong một việc thì agent tự commit (bằng bot) và mở PR, không hỏi (C-46).** PR không chạm tệp khoá: agent tự merge khi ba check bắt buộc xanh. PR chạm tệp khoá (CODEOWNERS): chờ chủ dự án duyệt rồi mới merge. Tải tài liệu về phải xin phép trước.

## Việc còn mở

Chủ dự án quyết:
- Chốt định vị (nháp mục 2), lõi (mục 3) và việc ghép 4 ô (mục 7).
- Bốn điểm ở mục 7.7 của nháp:
  1. Ở ô ④ agent được đưa gì.
  2. Hồ sơ bối cảnh có nạp vào bộ não không.
  3. Câu "công khai hay riêng" dựa vào bộ não hay vào phán đoán của agent.
  4. Có dùng hook chặn agent ghi vào tệp lựa chọn không.
- R-2 của bộ não: thu hẹp lại, hay thêm hook ép agent kiểm trích dẫn.

Agent làm, sau khi được chốt:
- Viết bộ kiểm cho Proof 1. Bộ kiểm báo:
  - R chưa có lập luận;
  - lập luận dùng K chưa được kiểm;
  - dòng không có gốc.
- Sửa bảng K của ví dụ bộ não theo hướng dẫn mới.
- Điền solution space cho ví dụ bộ não.
- Tra nguyên văn Problem Frames và ADD trước khi đưa vào mẫu.
- Tra xem tên đã có ai dùng chưa (GSN, SACM) trước khi công bố.
