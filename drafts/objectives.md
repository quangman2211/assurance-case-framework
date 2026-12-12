# Phương án Objective cho G-1 tới G-5 (C-61)

Agent chuẩn bị ngày 12/12/2026; chủ dự án chọn thước đo, mức và hạn (ô ④, chạm Objective). Chọn xong thì agent ghi dòng C, điền bảng Objective trong `requirements.md` (PR khoá) và xoá tệp này.

## Cách dựng: Goal–Question–Metric

GQM đi từ trên xuống: "we start with goals, then questions that need answering to determine whether goals are being met, and metrics that can help answer these questions" (*Building Software Teams*, `isbn-9781491951781` mục 9 đoạn 1). Sách cũng cảnh báo bẫy "treating the metric": "The team optimizes the metrics but does not solve the problem that the metric is meant to signal." (mục 9 đoạn 3).

Ở đây agent vừa làm vừa có thể đo, nên bẫy này nặng hơn bình thường. Agent ưu tiên thước đo **chủ dự án quan sát được**, agent không tự làm đẹp được. Thước đo máy tự tính chỉ dùng làm phụ.

BMM: Objective phải có hạn và đo được (README, Sources).

## Phương án

| Goal | Câu hỏi | A (agent khuyên) | B | Được và mất |
|---|---|---|---|---|
| G-1 tin mà không soát | Chủ dự án còn phải tự soát không? Có lỗi lọt qua check không? | Số lần trong tháng chủ dự án phải mở code hay hồ sơ để tự kiểm, chủ dự án tự ghi; mức 0 lần trong tháng cuối của hạn. Kèm số lỗi chủ dự án thấy sau merge mà check không bắt; mức ≤1 mỗi tháng | Tỷ lệ R có Tình trạng "đạt" trong bảng Argument, máy tính; mức 100% | A: đo đúng điều G-1 nói, agent không làm đẹp được; chủ dự án phải ghi tay. B: tự động; agent sửa được chữ "đạt", đúng bẫy treating the metric |
| G-2 người lạ tự dùng | Người lạ đi từ cài tới check xanh mà không hỏi chủ dự án được không? | Số người lạ làm trọn `acf init` → `acf check` xanh mà không hỏi; mức ≥1 người (vòng đầu), ≥3 người (vòng sau) | Thời gian từ cài tới check xanh đầu tiên; mức ≤30 phút | A: đo thẳng "tự dùng"; cần tìm người thử. B: dễ đo hơn, nhưng nhanh chưa chắc là đúng |
| G-3 dự án đã có code | Framework áp được lên repo có sẵn code không? | Số repo có sẵn code đã có hồ sơ và Proof 1 chạy được; mức ≥1 (bo-nao-phan-mem) | Tỷ lệ module của repo đó truy được về một R; mức ≥80% | A: mốc rõ, đã có ứng viên. B: đo độ sâu, tốn công hơn |
| G-4 nhiều loại agent | Một agent khác Claude Code đi trọn một lát được không? | Số loại agent đã làm xong một lát mà check xanh; mức ≥2 | Số loại agent chạy được `acf check`; mức ≥2 | A: đo việc thật. B: dễ, nhưng chạy lệnh chưa phải làm theo quy trình |
| G-5 chủ dự án hiểu Rust | Chủ dự án tự đọc và sửa được code của dự án chưa? | Số module chủ dự án tự giải thích được mục đích mà khớp lời đoán của cold read; mức ≥3 (nối với K-9) | Chủ dự án tự sửa một check nhỏ mà CI xanh; mức 1 lần | A: đo hiểu, và trả lời luôn K-9. B: đo làm được, rõ ràng hơn, chỉ một lần |

## Hạn

Hạn là sự thật riêng (thời gian, C-63) hoặc lựa chọn của chủ dự án; agent không đoán. Gợi ý cách đặt: một hạn chung cho vòng đầu (G-1, G-5), một hạn sau cho G-2 tới G-4 (R-7 làm sau, C-62).
