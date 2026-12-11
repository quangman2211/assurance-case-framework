# Bản gốc của các nguồn

Tải và đọc ngày 11/12/2026. Tệp nằm ở `cbok/framework-templates/ban-goc/` trên máy chủ dự án (PDF, kèm bản chữ trích ra để tra). Không đưa vào repo này: bản gốc thuộc quyền của tác giả và nhà xuất bản. Tệp này giữ nguồn kiểm được cho những gì framework lấy từ sách (BP-4, R-6).

| Khái niệm dùng trong framework | Bản gốc | Tệp | Lấy từ | Đã đọc |
|---|---|---|---|---|
| Vision, Goal, Objective, Influencer, Assessment, Potential Impact, Business Policy | OMG, *Business Motivation Model* 1.3, formal/15-05-19, tháng 4/2015 | `bmm-1.3.pdf` | omg.org (trang chính thức) | Mục 7.3, 8.1, 8.2, 8.5 |
| prefLabel, altLabel, definition, example | W3C, *SKOS Reference*, Recommendation 18/08/2009 | `skos-reference.html` | w3.org (trang chính thức) | Kiểm bốn thuộc tính; tối đa một prefLabel mỗi ngôn ngữ |
| Domain knowledge (indicative), requirements (optative), specification, designation, phenomena, S, K ⊢ R, điều kiện xong | Zave và Jackson, "Four dark corners of requirements engineering", *ACM TOSEM* 6(1), 1997 | `zave-jackson-1997.pdf` | pamelazave.com (trang của tác giả) | Mục 1 tới 6 |
| Motivating scenario, competency question, xếp tầng câu hỏi | Grüninger và Fox, "Methodology for the design and evaluation of ontologies", IJCAI-95 workshop, 1995 | `gruninger-fox-1995.pdf` (bản scan; ảnh trang `gf-*.png`) | utoronto.ca (phòng thí nghiệm của tác giả) | Trang 1 tới 4 |
| Co-evolution của problem space và solution space | Dorst và Cross, "Creativity in the design process: co-evolution of problem–solution", *Design Studies* 22(5), tháng 9/2001 | `dorst-cross-2001.pdf` | jonkolko.com (bản do anh gửi; trang web cá nhân, không phải nhà xuất bản) | Tóm tắt, mục 3, 4, 5 |
| Twin Peaks | Nuseibeh, "Weaving together requirements and architectures", *IEEE Computer* 34(3), 2001 | không có | chỉ có bản trả phí | Chưa đọc; dùng qua Rozanski và Woods |
| Problem space, solution space trong DDD | Millett, *Patterns, Principles, and Practices of DDD*, 2015 | trong bộ não | `isbn-9781118714706` | Đã đọc |
| Design input, design output, "the line" | INCOSE, *Needs and Requirements Manual* | trong bộ não | `isbn-9781394152742` | Đã đọc |

## Chỗ framework đã sửa sau khi đọc bản gốc

| Chỗ cũ | Bản gốc nói | Sửa thành |
|---|---|---|
| Influencer có cột "Loại: ràng buộc, rủi ro, lý do phải làm" | BMM: Influencer luôn trung lập; rủi ro là Potential Impact của một Assessment; câu suy thẳng ra quy tắc là Business Policy, không phải Influencer | Ba bảng riêng: Influencers, Assessments, Business Policies |
| Objective chỉ có "đo bằng gì" | BMM: Objective phải có hạn và đo được | Thêm cột Hạn. Ví dụ bộ não lộ ra O-1, O-2 chưa có hạn |
| Mục "Environment" | Zave và Jackson gọi câu về môi trường hôm nay là indicative, thường gọi là domain knowledge, mỗi câu phải được kiểm là đúng | Đổi tên thành Domain knowledge, thêm cột "Đã kiểm là đúng" |
| "Touch points" | Lấy từ một sách về Microsoft Fabric, không có trong bản gốc của Grüninger và Fox. Zave và Jackson có khái niệm chặt hơn: hiện tượng, xếp theo ai điều khiển và phần mềm có thấy không | Mục Phenomena; tài khoản, quyền, việc tay là hiện tượng |
| "Ca thật" là competency question | Grüninger và Fox: motivating scenario (chuyện có thật kèm lời giải mong) đi trước, rồi mới rút ra competency question; câu hỏi nên xếp tầng | Hai bảng: scenario, rồi competency question có cột Tầng |
| Glossary cột "Định nghĩa" | Zave và Jackson: mỗi thuật ngữ cơ bản phải có designation, lời giải thích bằng chữ gắn vào thứ có thật | Cột đổi tên Designation (vẫn là skos:definition) |
| Quan hệ hai tầng viết bằng lời | Zave và Jackson: S, K ⊢ R; specification không dùng hiện tượng phần mềm không thấy, không ép môi trường, không nói về tương lai | Bảng S, K ⊢ R và cột "Hiện tượng dùng" ở solution space |
| "Một khái niệm có một người chủ" | Từ sách Microsoft Fabric, không có trong bản gốc nào đã đọc | Không dùng làm quy tắc chuẩn |
