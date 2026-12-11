# Solution space: bộ não phần mềm

Viết ngày 12/12/2026 theo `templates/solution-space.md`, từ tài liệu và code của repo bo-nao-phan-mem (bản máy chủ 0.6.1). Viết tắt: ADR-n = `docs/adr/`; QS-n = `docs/5-kich-ban-do-duoc.md`; L8 = `docs/lat/lat-8-khep-moc-2.md`; L9 = `docs/lat/lat-9-viec-treo.md`. Đường dẫn trong cột Check tính từ gốc repo đó.

Đây là ví dụ: bộ não đã có code trước khi có framework, nên phần này viết ngược từ cái đã làm (as-built). Dự án mới thì viết phần Specification trước code.

# Specification: lời hứa ở cửa

## 1. System requirements

| ID | System requirement | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-1 | Nhận một câu tìm, trả danh sách quyển trong kho xếp theo độ khớp, mỗi quyển kèm tối đa 3 mục khớp; không trả chữ sách | PH-2, PH-3 | R-4, CQ-1 | `tests/lat6/nam_cong_cu.test.ts` |
| SR-2 | Nhận câu tìm và 1 tới 5 quyển, trả các đoạn khớp, mỗi đoạn kèm chỗ trích (quyển, mục, số đoạn) | PH-2, PH-3 | R-1, CQ-2, CQ-3 | `tests/lat6/nam_cong_cu.test.ts` |
| SR-3 | Nhận một chỗ trích, trả đoạn nguyên văn ở đó; chữ lệch với bản đã lưu thì không trả | PH-3 | R-1, R-2 | `tests/lat2/tra.test.ts` (`test_gr1_ma_bam_khong_khop`) |
| SR-4 | Nhận một câu và một chỗ trích, trả "khớp" khi câu nằm liền trọn trong đoạn (sau khi chuẩn hoá khoảng trắng và dấu nháy), "không khớp" khi không | PH-6, PH-3 | R-2, CQ-5 | `tests/lat2/doc_va_kiem.test.ts`, `tests/lat9/kiem_nhay.test.ts` |
| SR-5 | Đoạn là bảng thì trả đủ hàng và cột; bảng dài cắt theo hàng, lặp lại tiêu đề; hình trả chú thích nguyên văn | PH-3 | R-3 | `tests/lat1/goi_nap.test.ts` (`test_br009_*`), `tests/lat1/nap_mot_quyen.test.ts` (`test_adr8_du_bang_hinh_ma`) |
| SR-6 | Không tra được (kho tắt, máy hỏng) thì báo "không tra được", không bao giờ trả kết quả rỗng như thể kho không có | PH-3 | R-5 | `tests/lat6/nam_cong_cu.test.ts` (`test_gr5_tim_moi_postgres_tat`) |
| SR-7 | Trên bộ 50 thắc mắc có khoá chấm, ít nhất 80% thắc mắc ra đúng đoạn | PH-2, PH-3 | R-4, O-1, CQ-2, CQ-3 | `tests/lat5/es1_ban_3.test.ts`; đã đo 84% ngày 09/12/2026 (L8) |

### Argument: S, K ⊢ R

| Requirement | System requirements | Domain knowledge |
|---|---|---|
| R-1 | SR-2, SR-3 | K-2 (kho quá lớn để agent tự đọc, nên phải có chỗ tra) |
| R-2 | SR-3, SR-4 | K-1 (chữ lưu là chữ gốc), K-4 (agent có lúc ghi sai, nên phải có phép kiểm); chỉ đạt nếu agent gửi câu đi kiểm: KL-1 |
| R-3 | SR-5 | K-3 (cách chuyển cũ làm rơi bảng, hình) |
| R-4 | SR-1, SR-7 | K-2, K-5 (không có chỉ mục theo nội dung thì agent chọn sai quyển) |
| R-5 | SR-6 | chỉ một nửa: máy không tự kết luận "không có"; xem KL-2 |

## 2. Known limitations

| ID | Known limitation | Affects | Trace |
|---|---|---|---|
| KL-1 | Máy kiểm được câu trích nhưng không ép agent gửi câu đi kiểm. R-2 chỉ đạt cho câu nào đã qua SR-4 | R-2, O-2, CQ-5 | Unknowns của problem space: thu hẹp R-2 hay thêm hook ép kiểm, chủ dự án chọn |
| KL-2 | Kết quả rỗng chỉ nghĩa "không gì khớp các từ đó"; kết luận "kho không có" là việc của agent sau khi thử câu tìm khác (ADR-12 điểm 3) | R-5, CQ-4 | R-5 chưa có lời chủ dự án nói thẳng (problem space mục 6) |
| KL-3 | Bảng là ảnh thì chữ trong bảng do máy đọc ảnh, mang nhãn riêng, không đảm bảo khớp từng chữ | R-2, R-3 | ADR-7 |

# Design: bên trong máy

## 3. Architecture characteristics

| ID | Architecture characteristic | Threshold | Trace | Fitness function |
|---|---|---|---|---|
| AC-1 | Toàn vẹn chữ: không bao giờ trả chữ lệch mã băm đã lưu | 0 lần | AS-1, O-2 | `tests/lat2/tra.test.ts` (QS-3, QS-4) |
| AC-2 | Dựng lại được: chuyển cùng một quyển hai lần ra cùng mã băm | 100% | AS-2 | `tests/lat1/nap_lai.test.ts` (`test_qs8_*`) |
| AC-3 | Thời gian một lời gọi tìm trong quyển | dưới 30 giây (tối thiểu), dưới 5 giây (mong muốn); đo 09/12/2026: trung vị 2,69 giây, phân vị 95 là 4,98 giây | AS-3, O-1 | QS-6, đo trong L8 |
| AC-4 | Cách ly kho: không đoạn chữ sách nào ra khỏi máy của chủ dự án ngoài lời gọi có khoá | 0 đoạn | AS-4 | `tests/lat3/may_chu_mcp.test.ts` (`test_gr4_khong_khoa`) |

## 4. Bounded contexts

| ID | Bounded context | Responsibility | Subdomain | Trace |
|---|---|---|---|---|
| BC-1 | Bộ não | Lập chỉ mục, tra đoạn có nguồn, kiểm chữ trích; không viết câu trả lời | SD-1 tới SD-5, SD-8 của bo-nao-phan-mem (chưa chép sang problem space, mục 10) | SR-1 tới SR-7 |

### Ubiquitous language: BC-1

| prefLabel | altLabel | definition | example | Glossary term |
|---|---|---|---|---|
| địa chỉ | chỗ trích | Bộ ba (mã tài liệu, mục, số đoạn) | `isbn-9780136885979` mục 266 đoạn 1 | chỗ trích |
| đoạn | passage | Đơn vị chữ nhỏ nhất có địa chỉ và mã băm; có loại chữ, bảng, khối mã, chú thích hình | | đoạn nguyên văn |
| đoạn trích ngắn | snippet | Tối đa 50 từ quanh chỗ khớp, chỉ để chọn; không phải nguyên văn | | (không có; nghĩa riêng của mô hình) |

## 5. Decisions

| ID | Context | Options | Decision | Trace | Consequences |
|---|---|---|---|---|---|
| D-1 | Tìm theo nghĩa hay theo từ | A: vector, phễu hai tầng (ADR-5, ADR-6); B: BM25 cộng xếp lại 20 đoạn đầu | B (ADR-12) | SR-1, SR-2, SR-7 | Đơn giản hơn; đã đạt 84% trên ES-1; không có ngưỡng "không có" (KL-2) |
| D-2 | Lưu chữ | A: sửa tại chỗ; B: lưu theo mã băm, chỉ thêm | B (ADR-3, ADR-4) | SR-3, AC-1 | Mọi lần trả chữ đều kiểm mã băm |
| D-3 | Chuyển epub | A: qua công cụ chuyển sẵn có; B: tự đọc XHTML, lớp kiểm năm điều trước khi ghi | B (ADR-8, ADR-11) | SR-5, AC-2 | Giữ bảng, hình, khối mã |
| D-4 | Chỗ chạy tra | A: VPS giữ kho (ADR-2); B: tra trên máy chủ dự án, VPS chỉ chuyển lời gọi | B (ADR-13) | AC-4 | Máy chủ dự án tắt thì tra không được (SR-6 báo đúng) |
| D-5 | Xếp lại | A: API ngoài; B: mô hình chạy trên máy chủ dự án | B (L9) | AC-3, AC-4 | Xếp lại chiếm khoảng 85% thời gian lời gọi |

## 6. Design constraints

| ID | Design constraint | Rationale | Trace |
|---|---|---|---|
| CO-1 | Chữ sách chỉ nằm trên máy chủ dự án; không gửi ra API ngoài | Chủ dự án chưa trả lời AS-4 | BP-3 |
| CO-2 | Mọi lời gọi cần khoá và ghi nhật ký | Sách chỉ dùng nội bộ | BP-2 |
| CO-3 | Đúng chữ và độ trúng đo bằng máy (khoá chấm, `kiem_doan`), không người chấm tay | Chủ dự án không chấm tay | BP-1 |
| CO-4 | Không hạ ngưỡng SR-7, AC-1 để kịp hạn | Không kịp thì lùi hạn | BP-4 |

## Chỗ ví dụ chưa khớp mẫu

- Cột Check trỏ sang repo bo-nao-phan-mem, không phải `checks/` của repo này; bộ kiểm SR-7, SR-18 ở đây chưa chạy được trên nó.
- ADR-7 vẫn nêu tên công cụ cũ (`xem_hinh`, `tim_doan`) đã bị ADR-12 thay; ADR-12 và ADR-13 còn ghi "đề xuất", chờ chủ dự án.
