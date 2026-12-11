# Assurance Case Framework

Framework để agent làm phần mềm mà chủ dự án không cần soát. Mỗi lát làm ra một assurance case (hồ sơ đảm bảo): điều cần chứng minh, lập luận, bằng chứng, để máy kiểm thay cho người.

Đây không phải một cách thiết kế như DDD. Framework quy định thứ tự làm, quyết định ghi ở đâu và kiểm bằng gì; cách mô hình hoá (DDD, ADD…) cắm vào bên trong.

## Bài toán

Agent viết phần mềm. Chủ dự án không đọc lại tài liệu hay code. Vậy dựa vào đâu để tin phần mềm làm đúng điều chủ dự án muốn?

Ngành gọi bài toán này là software assurance: có đủ căn cứ để tin phần mềm làm đúng như dự định, mà không phải tin người làm. Cách làm quen thuộc là assurance case: một chuỗi lập luận nối điều cần chứng minh (claim) với bằng chứng (evidence) (Knight, *Fundamentals of Dependable Computing for Software Engineers*, mục 12.4). Framework này dựng một assurance case cho mỗi lát, và để máy kiểm chuỗi đó:

| Assurance case | Ở framework |
|---|---|
| Claim: điều cần chứng minh | Requirements (R), chủ dự án xác nhận |
| Context, assumption | Domain knowledge (K), agent kiểm là đúng |
| Argument: lập luận | Bảng S, K ⊢ R (chứng minh 1) |
| Evidence: bằng chứng | Phép kiểm trong `kiem/` chạy xanh (chứng minh 2) |

Chủ dự án chỉ chạm vào claim. Phần còn lại máy kiểm.

Tình trạng: đã có mẫu cho hai tầng và ví dụ problem space của bộ não. Bộ kiểm mới mô tả, chưa có mã.

Bản nháp chưa chốt: [ban-nhap/dinh-vi-va-loi.md](ban-nhap/dinh-vi-va-loi.md) (framework là loại gì, lõi, chín bước điền vào ô nào, việc còn mở).

## Ý chính

Hai tầng mang tên chuẩn của DDD. Tài liệu viết như code: bắt đầu bằng một tệp, chỉ tách khi có lý do. Thuật ngữ lấy từ chuẩn có sẵn, không tự đặt.

| Tầng | Là gì | Ai quyết | Thuật ngữ mượn |
|---|---|---|---|
| Problem space | Thế giới, không nói tới phần mềm: Ends, Influencers, Business Policies, domain knowledge, phenomena, requirements, scenario và competency questions, miền con | Khách (chủ dự án) nói, agent ghi lại | Zave và Jackson (domain knowledge, requirements, phenomena, designation); OMG BMM (Ends, Influencer, Assessment, Business Policy); Grüninger và Fox (motivating scenario, competency question); SKOS; DDD (subdomain) |
| Solution space | Điều mình chọn để đạt problem space. Hai phần: Specification, lời hứa ở cửa (system requirements, known limits); Design, bên trong máy (đặc tính kiến trúc, bounded context, quyết định, ràng buộc) | Agent chọn; chủ dự án chỉ trả lời câu A/B về ý định | Zave và Jackson (Specification); INCOSE (design input, constraint); DDD (bounded context); ADR |
| Bộ kiểm (`kiem/`) | Ca thật, đặc tính, quy ước thành phép kiểm máy chạy | Máy | |

Quan hệ giữa hai tầng (Zave và Jackson 1997) gồm hai phép chứng minh:
- **Chứng minh 1: S, K ⊢ R.** Lời hứa ở cửa (S, phần Specification của solution space) cộng quy luật của môi trường (K) phải đủ để requirements (R) đạt. Không cần biết bên trong máy.
- **Chứng minh 2: phần mềm thoả S.** Phép kiểm trong `kiem/`. Không cần biết khách muốn gì.

Lời hứa ở cửa là đường nối. Nó đứng yên thì thiết kế đổi thoải mái mà chứng minh 1 vẫn còn nguyên.

## Khi nào là xong mà không cần người soát

Zave và Jackson (mục 6.3) nêu năm điều kiện để kỹ thuật yêu cầu được coi là xong: specification giao cho đội xây được mà không cần thêm thông tin nào. Áp vào framework:

| Điều kiện của Zave và Jackson | Ở framework | Ai làm |
|---|---|---|
| 1. Mọi R được khách xác nhận | Cột "Khách đã xác nhận" ở mục Requirements | chủ dự án, một lần |
| 2. Mọi K được kiểm là đúng với môi trường | Cột "Đã kiểm là đúng" ở mục Domain knowledge | agent tra hoặc đo |
| 3. S chỉ dùng hiện tượng phần mềm thấy, không ép môi trường, không nói về tương lai | Cột "Hiện tượng dùng" ở System requirements | máy |
| 4. Chứng minh S, K ⊢ R | Bảng S, K ⊢ R và phép kiểm trong `kiem/` | máy |
| 5. S và K không mâu thuẫn | Phép kiểm chạy trên dữ liệu thật | máy |

Chỉ điều kiện 1 cần chủ dự án. Bốn điều kiện còn lại là việc của agent và máy. Bước thử đoán là cách kiểm vế "không cần thêm thông tin".

## Ai được sửa gì

Dorst và Cross: làm lời giải sẽ lộ ra điều bất ngờ về bài toán. Bảng này quyết định điều bất ngờ đi đâu, để chủ dự án chỉ phải trả lời câu hỏi chứ không phải soát tài liệu.

| Phần | Ai được sửa | Sửa xong thì |
|---|---|---|
| Ends, Requirements, Business Policies, nhãn chính trong Glossary | Chỉ chủ dự án | Chạy lại chứng minh 1 |
| Assessment có Potential Impact là Risk | Agent đề xuất, chủ dự án chốt | Kiểm có AC hoặc KL |
| Domain knowledge, Phenomena, Influencers | Agent thêm, kèm bằng chứng và người kiểm | Chạy lại chứng minh 1 |
| Tên khác trong Glossary | Agent thêm, kèm nguồn | Không phải chạy gì |
| Solution space phần Specification (lời hứa ở cửa) | Agent | Chạy lại chứng minh 1 và 2 |
| Solution space phần Design (thiết kế) | Agent tự do | Chạy lại chứng minh 2 |

Quy trình khi agent gặp điều bất ngờ:

1. Hỏi: điều này thuộc vùng nào?
2. **Đổi điều chủ dự án muốn** (R, Ends, BP, rủi ro cần nhận, hoặc một K chuỗi chứng minh cần mà đang sai): không tự sửa. Ghi vào Chưa biết, kèm câu hỏi A/B, rồi hỏi.
3. **Là sự thật về thế giới:** tự kiểm hoặc đo, thêm vào K hay PH kèm bằng chứng, chạy lại chứng minh 1.
4. **Chỉ là cách làm bên trong:** tự sửa phần Design, chạy lại chứng minh 2.

Chủ dự án chỉ chạm ở bước 2.

## Bốn chủ đề cắt ngang hai tầng

![Bốn chủ đề trên ba cột, kèm bước điền](hinh/bon-chu-de-ba-cot.svg)

Hình là bảng khi đã điền đủ, lấy bộ não làm ví dụ. Mỗi ô ghi bước nào của vòng đời điền nó: hình này nói ngăn nào chứa gì, hình ở mục Vòng đời nói thứ tự điền. Hai hình chung ba cột, khác hàng, giống cặp sơ đồ class và sơ đồ sequence của cùng một hệ thống.

Nghiệp vụ, yêu cầu, đặc tính kiến trúc và DDD không phải bốn bước. Ba trong bốn có một nửa ở mỗi tầng.

| Chủ đề | Problem space | Specification | Design |
|---|---|---|---|
| Nghiệp vụ khách hàng | Domain knowledge, Requirements | không có | không có |
| Yêu cầu | Requirements, Competency questions | System requirements | code thực hiện |
| Đặc tính kiến trúc | Objective, Assessment (rủi ro), Business Policy | Đặc tính khách thấy được, có ngưỡng | Đặc tính bên trong, Constraints |
| DDD | Subdomains | Thuật ngữ đi qua cửa | Bounded contexts, ngôn ngữ chung |

Sách DDD gộp Specification và Design thành một "solution space". Chia ba mức như trên đã có sẵn: Sommerville chia yêu cầu thành user requirements, system requirements và design specifications, ứng với kiểm thử chấp nhận, kiểm thử tích hợp và unit test (Laplante, *Requirements Engineering for Software and Systems*, chương 1).

Hai loại thứ tự:
- **Thời gian:** quay vòng. Làm lời giải có thể lộ ra sự thật mới của bài toán; khi đó sửa problem space là bình thường (Rozanski và Woods, mô hình Three Peaks).
- **Vì sao:** một chiều. Mỗi dòng ở solution space chỉ về một dòng ở problem space, không bao giờ ngược lại. Máy kiểm điều này.

Cặp tên problem space và solution space có gốc từ nghiên cứu thiết kế: mô hình co-evolution của Maher và cộng sự (1996), được Dorst và Cross (2001) kiểm bằng quan sát chín nhà thiết kế. Hai không gian cùng tiến hoá, trao đổi thông tin qua lại; đích là một cặp bài toán và lời giải khớp nhau. Dorst và Cross gọi điều bất ngờ là thứ đẩy việc đóng khung lại bài toán. DDD mượn cặp tên này sau.

Bảng bốn chủ đề và cách tách hai loại thứ tự là suy luận ghép từ các nguồn dưới, chưa có sách nào nói đúng như vậy.

## Cấu trúc thư mục

```
du-an/
  problem-space.md     một tệp cho tới khi phải tách
  solution-space.md    một tệp cho tới khi phải tách
  kiem/                phép kiểm: ca thật, đặc tính, quy ước
  src/
```

Lịch sử (ai hỏi gì, vòng nào, vì sao đổi) nằm ở git, không nằm trong tài liệu.

## Quy tắc tách tệp

Giống tách module trong code.

1. Một tệp cho tới khi có lý do tách.
2. Ở solution space: tách khi một thuật ngữ mang hai nghĩa. Mỗi nghĩa là một bounded context, mỗi context một tệp có ngôn ngữ chung riêng: `solution-space/<context>.md`.
3. Ở cả hai tầng: tách khi một mục phức tạp tới mức có thuật ngữ con riêng. Tệp chính giữ một dòng tóm tắt và đường dẫn.
4. Không tách theo loại tài liệu (thuật ngữ riêng, quyết định riêng, tính năng riêng), vì một khái niệm sẽ bị rải ra nhiều nơi.

## Quy tắc thuật ngữ

1. Lấy theo thứ tự: lời khách → chuẩn của ngành (CBOK, DDD, IEEE 29148…) → chuẩn chung (BMM, SKOS…). Chỉ đặt từ mới khi cả ba không có, và phải khai "đặt mới".
2. Mỗi thuật ngữ ghi theo SKOS: nhãn chính, tên khác, định nghĩa, ví dụ, nguồn.
3. Glossary ở problem space là từ của khách. Ngôn ngữ chung ở solution space là nghĩa trong mô hình, mỗi bounded context một bảng, mỗi thuật ngữ chỉ về từ gốc ở problem space.

## Vòng đời

![Chín bước của vòng đời đặt lên hai phần](hinh/vong-doi-hai-phan.svg)

Hình đặt chín bước lên ba cột: problem space, solution space phần Specification (lời hứa ở cửa), phần Design (bên trong máy). Cột cho biết bước đó ghi vào đâu; thứ tự từ trên xuống cho biết làm lúc nào.

| Bước | Ai | Làm gì | Ghi vào |
|---|---|---|---|
| 1. Kể vấn đề | Chủ dự án | Kể vấn đề; trả lời một lần về nguồn dữ liệu, phạm vi và các hiện tượng cần quyền, tài khoản, việc tay | |
| 2. Viết problem space | Agent | Theo `mau/problem-space.md`: chuyện thật, competency questions, R, quy luật K, hiện tượng, thuật ngữ | `problem-space.md` |
| 3. Xác nhận | Chủ dự án | Xác nhận R, chốt rủi ro, trả lời câu A/B trong mục Chưa biết | `problem-space.md` |
| 4. Viết lời hứa | Agent | Phần Specification của `mau/solution-space.md`: system requirements, bảng S, K ⊢ R, known limits | `solution-space.md` phần Specification |
| 5. Chứng minh 1 | Máy | Mỗi R có đủ lời hứa cộng quy luật K không | |
| 6. Thử đoán | Agent mới | Đọc hai tầng, chạm dữ liệu thật; chỉ nêu điều làm đổi kết quả ở problem space. Quy ước không vào tài liệu mà thành phép kiểm | |
| 7. Viết phép kiểm | Agent | Competency questions, lời hứa, đặc tính thành phép kiểm trước khi có mã. Đỏ thì dừng, không chỉnh đề | `kiem/` |
| 8. Thiết kế và code | Agent | Phần Design: đặc tính bên trong, bounded context, quyết định, ràng buộc; rồi mã | `solution-space.md` phần Design, `src/` |
| 9. Chứng minh 2 | Máy | Phép kiểm trong `kiem/` xanh | |

Ba vòng quay lại, cả ba đều về problem space:
- **Từ bước 5, chuỗi đứt:** một R thiếu mắt xích hoặc cần một K đang sai. Ghi vào Chưa biết, hỏi chủ dự án (xem mục Ai được sửa gì).
- **Từ bước 6, mơ hồ:** agent sửa problem space cho rõ.
- **Từ bước 8, bất ngờ về thế giới:** agent thêm K kèm bằng chứng, chạy lại chứng minh 1. Bất ngờ chỉ về cách làm bên trong thì sửa phần Design, không quay lại.

Thời gian đi zíc zắc và quay vòng giữa hai phần. Vì sao thì một chiều: mỗi dòng bên phải chỉ về một dòng bên trái, nên khi problem space đổi, máy chỉ ra các dòng solution space bị ảnh hưởng.

## Nguồn

Đọc nguyên văn qua bộ não ngày 11/12/2026 (sách trích lại):

| Khái niệm | Địa chỉ |
|---|---|
| Zave và Jackson, Four dark corners | `isbn-9781000593815` mục 45 |
| OMG Business Motivation Model | `isbn-9781567262988` mục 59 |
| Competency questions, phạm vi (sách trích lại; bản gốc Grüninger và Fox: xem `nguon-goc.md`) | `oreilly-0642572308322` mục 57, 58 |
| SKOS, tái dùng từ vựng | `isbn-9798868818233` mục 84 |
| Problem space, solution space | `isbn-9781118714706` mục 27 |
| Design input, design output, "the line" | `isbn-9781394152742` mục 104 |
| Three Peaks | `isbn-9780132906135` mục 81 |
| Problem–solution coevolution trong thiết kế phần mềm | `isbn-9781466501096` mục 40, 42, 43 |
| Ba mức yêu cầu của Sommerville | `isbn-9781000593815` mục 23 |
| Assurance case: claim, argument, evidence | `isbn-9781439862551` mục 226, 229 |

Bản gốc đã tải và đọc ngày 11/12/2026: xem `nguon-goc.md`.

## Ví dụ

`vi-du/bo-nao/problem-space.md`: problem space của bộ não phần mềm, viết lại từ lần thử ngày 11/12/2026 theo mẫu. Bảng K của ví dụ còn ghi lịch sử, chưa theo hướng dẫn mới của mục K.
