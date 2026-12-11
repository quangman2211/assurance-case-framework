# Problem space: bộ não phần mềm

Chỉ mô tả thế giới, không mô tả phần mềm. Viết lại từ `thu-mong-nen/mong.md` (lần thử 11/12/2026) theo mẫu.

Nguồn viết tắt: M1 = `docs/1-muc-tieu-va-boi-canh.md`; M2 = `docs/2-dong-nghiep-vu.md`; GC = `luu-tru/kham-pha/ghi-chu-tho.md`; TM = `docs/es1/thac-mac-ban-3.md`; KC = `docs/es1/khoa-cham-ban-3.json`; UC = `luu-tru/dac-ta/tra-mot-doan-nguon/use-case.md`.

## 1. Ends

**Vision:** "để agent khi ra quyết định sẽ có nguồn dữ liệu để tra cứu" (M1).

| ID | Goal | Attributed to, date |
|---|---|---|
| G-1 | "Bộ não tra cứu và trả lời được thắc mắc của anh" | chủ dự án, M1 |
| G-2 | Giữ lại điều nảy ra trong phiên (để sau) | chủ dự án, M1 |
| G-3 | Biết việc đã làm ở dự án khác (để sau) | chủ dự án, M1 |
| G-5 | Bán bộ khung cho người khác (để sau) | chủ dự án, M1 |

| ID | Objective | Goal | Deadline | Measure | Target | Baseline |
|---|---|---|---|---|---|---|
| O-1 | Trả lời đúng thắc mắc thật, kèm đúng chỗ trích | G-1 | **chưa có** | Trên 50 thắc mắc (TM): số câu đúng; kèm số lần chủ dự án phải tự chỉ đích danh nguồn | ít nhất 80% | 03/12/2026: 1 lần chỉ đích danh, sau khoảng 62 phút |
| O-2 | Trích không sai chữ | G-1 | **chưa có** | Số chỗ trích sai chữ; agent khác kiểm, chủ dự án không chấm tay | 0 trên 50 chỗ trích liên tiếp | 02/12/2026: 31 trên 32 khớp |

Theo BMM, Objective phải có hạn. Cả hai đang thiếu hạn: đưa vào mục 11.

## 2. Influencers and Assessments

| ID | Influencer | Internal / External | Category (BMM) | Attributed to, date |
|---|---|---|---|---|
| IF-1 | Đọc lý thuyết một khái niệm, sai 1-2 chữ là nghĩa đã khác | external | Environment | chủ dự án, M1 |
| IF-2 | Kho sách của chủ dự án là epub dựng lại từ trang O'Reilly, tiếng Anh; một phần có bản dịch | internal | Resource | M2 |
| IF-3 | Agent chuyển epub sang markdown không theo chuẩn nào, nên rơi bảng và hình | external | Technology | chủ dự án, M1 |
| IF-4 | Có API xếp lại bên ngoài (DeepInfra) | external | Supplier | phiên chính, 11/12/2026 |

| ID | Influencer | Affects Ends | Judgment | Potential Impact | Attributed to, date |
|---|---|---|---|---|---|
| AS-1 | IF-1 | O-2 | Một chữ sai trong đoạn trích làm hỏng câu trả lời | Risk | chủ dự án, M1 |
| AS-2 | IF-3 | O-1 | Bảng, hình rơi thì thắc mắc cần bảng không trả lời được | Risk | chủ dự án, M1 |
| AS-3 | (chung) | O-1 | "Agent tra lan man, không đúng câu hỏi anh cần" | Risk | chủ dự án, M1 |
| AS-4 | IF-4 | O-1 | Xếp lại tốt hơn nhưng phải gửi chữ sách ra ngoài | Risk và Reward | chưa có ai đánh giá |

## 3. Business Policies

| ID | Business Policy | Attributed to, date |
|---|---|---|
| BP-1 | Chủ dự án không ghi sổ, không chấm tay | chủ dự án, M1 |
| BP-2 | Sách chủ dự án mua, chỉ dùng nội bộ | chủ dự án, M1 |
| BP-3 | Ưu tiên chạy trên máy chủ dự án; gửi chữ sách ra API ngoài chỉ khi đơn vị uy tín, cam kết không giữ, không huấn luyện | chủ dự án, M1 |
| BP-4 | Không kịp thì lùi hạn, không hạ độ chính xác | chủ dự án, M1 |

## 4. Domain knowledge

**Actors:** chủ dự án, một người, làm việc 100% cùng agent (GC 47).

**As-is process, khi cần kiến thức:**
1. Chủ dự án tự mở sách, chép đoạn, dán vào prompt.
2. Agent tra 13 quyển bản dịch markdown trong `sach/` bằng đọc tệp và tìm chữ.
3. Agent vào Drive, chọn sách theo tên thư mục, tải về, tự chuyển sang markdown; lần sau làm lại từ đầu.

Số liệu hiện trạng: ngày 06/12/2026 kho có 71.015 tệp epub, 782 GiB, 305 quyển có bản dịch (agent đếm, M2). Bản dịch markdown trong `sach/` còn 722 trên 1.630 bảng, 0 trên 3.908 hình (M2). Script lưu từng chương O'Reilly thành MHTML, dựng thành epub, đẩy lên Drive `Ebook-Goc` (M2).

| ID | Domain knowledge | Evidence | Verified by, date | Used by R | Re-verification |
|---|---|---|---|---|---|
| K-1 | Sách trong kho là epub dựng từ trang lưu nguyên chương, nên chữ trong epub là chữ gốc của sách | As-is process | chủ dự án mô tả script, M2 | R-2 | kiểm lại khi cách dựng epub đổi |
| K-2 | Số sách trong kho lớn hơn nhiều so với số sách một phiên agent đọc được | As-is process (06/12/2026) | agent đếm, M2 | R-4 | kiểm lại khi cỡ kho hay sức đọc của agent đổi |
| K-3 | Chuyển sách sang markdown theo cách hiện nay làm rơi bảng và hình | As-is process (bản dịch trong `sach/`) | M2 | R-3 | kiểm lại khi cách chuyển sang markdown đổi |
| K-4 | Agent có lúc ghi một câu là nguyên văn mà câu đó không có trong nguồn | MS-4 | UC dòng 155 | R-2 | theo dõi khi chạy thật (`kiem_doan` báo không khớp) |
| K-5 | Không có chỉ mục theo nội dung thì agent chọn sách theo tên thư mục, tải nhiều quyển lạc đề trước khi ra quyển cần | MS-5 | M2 EV-1 tới EV-11 | R-4 | kiểm lại khi kho có chỉ mục |

Bảng này viết lại ngày 12/12/2026 theo hướng dẫn trong mẫu: chuyện đã xảy ra (02/12, 03/12) chuyển sang Motivating scenarios MS-4, MS-5; con số hiện trạng chuyển sang As-is process; số lần chủ dự án chép tay chưa đo được nên nằm ở Unknowns, không phải K.

## 5. Phenomena

| ID | Phenomenon | Control |
|---|---|---|
| PH-1 | Chủ dự án nảy ra một thắc mắc | environment-controlled, hidden |
| PH-2 | Thắc mắc được gõ thành câu hỏi gửi đi | environment-controlled, shared |
| PH-3 | Đoạn sách trả về kèm chỗ trích | machine-controlled |
| PH-4 | Chủ dự án đọc đoạn và dùng được hay không | environment-controlled, hidden |
| PH-5 | Epub có mặt trên Drive `Ebook-Goc` | environment-controlled, shared (khi có quyền) |
| PH-6 | Một agent ghi một câu mang chỗ trích | environment-controlled, shared (khi được gửi kiểm) |

| Phenomenon | Needed from owner | Available |
|---|---|---|
| PH-5 | Đường dẫn Drive, quyền đọc, cài rclone, chỉ chỗ tệp cấu hình, bấm cấp quyền Google | Có (lần thử 11/12/2026) |
| PH-5 | Đồng ý dung lượng mỗi lần tải sách | Hỏi theo từng lần |
| PH-3 | Máy chạy kho (Mac, Postgres) bật, có quyền truy cập | Có |

## 6. Requirements

| ID | Requirement | Confirmed by, date |
|---|---|---|
| R-1 | Chủ dự án không còn phải tự mở sách, chép đoạn, dán vào prompt | M1 |
| R-2 | Đoạn nào mang chỗ trích và đã qua phép kiểm chữ trích thì khớp từng chữ với sách | M1; chủ dự án thu hẹp ngày 12/12/2026 (câu agent không gửi kiểm thì không bảo đảm) |
| R-3 | Bảng và hình của đoạn được tra vẫn còn | M1 |
| R-4 | Chủ dự án không phải chỉ đích danh quyển cần | M1 |
| R-5 | Sách không có thì chủ dự án được báo là không có, không nhận đoạn lạc đề | KC câu 25, chưa có lời chủ dự án nói thẳng |

## 7. Motivating scenarios and competency questions

| ID | Scenario (date, source) | Expected solution |
|---|---|---|
| MS-1 | 01/12/2026, phiên 31390682: "use case hay user story nó khác nhau cái gì. Vì sao phải chọn 1 trong 2" | Đoạn nguyên văn từ Wiegers, chương 8 hoặc chương 20 |
| MS-2 | 02/12/2026, phiên 7f09bec1: "Miền BC Miền con khác gì nhau" | Đoạn nguyên văn từ *Learning DDD* chương 3, Millett, hoặc *Implementing DDD* chương 2 |
| MS-3 | 26/11/2026, phiên 1a96c43b: cách chia việc khi cả đội dùng agent | "Bộ não không có" |
| MS-4 | 02/12/2026: câu ghi là nguyên văn mà không có trong sách (K-4) | Không khớp từng chữ thì không mang chỗ trích |
| MS-5 | 03/12/2026: tải 43 quyển, sau 62 phút mới ra Wiegers (K-5) | Ra quyển Wiegers mà không ai chỉ; bảng còn |

| ID | Scenario | Question | Input | Expected answer | Tier | Confirmed by |
|---|---|---|---|---|---|---|
| CQ-1 | MS-5 | Quyển nào trong kho bàn chủ đề này? | "software requirements" | Có Wiegers *Software Requirements* | 1 | chưa có |
| CQ-2 | MS-1 | Đoạn nào trả lời thắc mắc này? | "Use case và user story khác nhau ở chỗ nào, và khi nào nên dùng cái nào?" | Wiegers chương 8 "Use cases and user stories" hoặc chương 20 | 2 (dùng CQ-1) | KC câu 11, chủ dự án duyệt |
| CQ-3 | MS-2 | Đoạn nào trả lời thắc mắc này? | "Miền, miền con và bounded context khác nhau thế nào?" | Một trong ba mục ở MS-2 | 2 | KC câu 20 |
| CQ-4 | MS-3 | Kho có đoạn nào trả lời thắc mắc này không? | "Khi mỗi người trong đội dùng agent để viết code, chia việc và quản lý việc thế nào?" | Không có | 2 | KC câu 25 |
| CQ-5 | MS-4 | Câu này có đúng từng chữ với chỗ trích không? | Một câu và một chỗ trích | Khớp / không khớp | 1 | UC dòng 155 |

## 8. Scope

- **In scope:** tra sách trong kho của chủ dự án, đưa đoạn nguyên văn kèm chỗ trích, kiểm đoạn dẫn.
- **Out of scope (để sau):** G-2, G-3, G-5; viết câu trả lời thay cho đoạn nguyên văn.

## 9. Glossary

| prefLabel | altLabel | definition (designation) | example | Source |
|---|---|---|---|---|
| thắc mắc | câu hỏi; information need (IR) | Điều chủ dự án cần biết để làm việc, rộng hơn chữ gõ vào ô tìm | MS-1 | lời khách; tên IR theo *Relevant Search* mục 1.3.1 |
| đoạn nguyên văn | nguyên văn; passage (IR) | Chữ chép từ sách, khớp từng chữ | | lời khách |
| chỗ trích | citation, địa chỉ | Chỉ ra đoạn nằm ở quyển nào, mục nào | | lời khách |
| bản gốc | epub gốc | Epub tiếng Anh dựng lại từ trang O'Reilly, không phải bản nhà xuất bản phát hành | | lời khách (M2) |
| bản dịch | | Bản tiếng Việt của một bản gốc | 305 quyển | lời khách |
| kho | thư viện; document collection, corpus (IR) | Toàn bộ sách của chủ dự án | K-2 | lời khách |
| bộ não | knowledge base (nghĩa tra cứu, không phải nghĩa hệ chuyên gia); information retrieval system (IR system) | Chỗ agent tra trong kho trước khi trả lời thắc mắc: đưa câu tìm vào, nhận về đoạn nguyên văn liên quan nhất kèm chỗ trích, và kiểm được một câu dẫn có khớp từng chữ với sách không. Bộ não không tự viết câu trả lời. Với khách: "thư viện tra cứu cho AI, trả lời có chỗ trích" | CQ-1, CQ-5 | lời khách (tên); IR system theo *Relevant Search* mục 1.3; vai retriever trong RAG theo *Generative AI Solutions with Databricks* mục 5 |
| câu tìm | query (IR) | Chữ agent gửi vào bộ não để diễn đạt một thắc mắc | | IR |
| khoá chấm | judgment list (IR) | Danh sách ghi đoạn nào là đúng cho thắc mắc nào, dùng để đo bộ não tìm đúng tới đâu | O-1 | IR, *Relevant Search* mục 1.3.1 |

## 10. Subdomains

Chưa chép sang. Bản hiện có: `docs/3-mien-con.md` của bo-nao-phan-mem (SD-1 tới SD-8). Khi chép phải bỏ phần nói về lời giải, chỉ giữ miền con, loại và lý do.

## 11. Unknowns

| Unknown (TBD/TBR) | Answered by |
|---|---|
| Hạn của O-1 và O-2 | chủ dự án |
| "Trả lời thắc mắc" khác "đưa đoạn nguyên văn kèm chỗ trích" thế nào | chủ dự án |
| AS-4: có chấp nhận gửi chữ sách tới API xếp lại bên ngoài theo BP-3 không | chủ dự án |
| Bảng, hình nào cần; M2 ghi "điều này do agent quyết" | agent, theo scenario |
| Số lần chép tay một tháng; số lần tra trượt vì mất bảng | đo |
| Kết quả đúng của CQ-2 tới CQ-4 chưa có lời chủ dự án nói thẳng "đoạn này là đoạn anh cần" | chủ dự án |
| Bốn con số "bao nhiêu quyển" khác nhau (54.465; 71.015; khoảng 2.200; 320) | tra |
