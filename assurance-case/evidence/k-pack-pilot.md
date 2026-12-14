# Gói K thử: agent viết code (12/12/2026)

Làm thử theo câu anh hỏi ("Làm thử gói 10 K đi"), để đo chi phí và chất lượng của dây chuyền làm K để bán. Đây là nháp: chưa phải K của hồ sơ, chưa phải sản phẩm. Giá, mô hình bán, rủi ro bản quyền là ô ④ của anh.

## Dây chuyền đã chạy

| Bước | Ai làm | Kết quả |
|---|---|---|
| Chọn 10 chủ đề | agent | theo các R hay gặp khi giao việc cho agent viết code |
| Tìm, đọc, viết câu K | một agent (tìm nguồn) | 10 K, mỗi K 2–3 nguồn độc lập về tác giả |
| Kiểm chữ (`kiem_doan`) | agent tra; agent chính kiểm lại 3 câu ngẫu nhiên | 37/37 câu trích khớp nguyên văn; 3/3 kiểm lại khớp |
| Kiểm nghĩa | một agent mới, chỉ thấy câu K và câu trích | **8/10 K nói mạnh hơn nguồn**; 2/10 đạt nguyên |
| Sửa câu K | agent chính | thu hẹp theo câu trích; chưa chạy kiểm nghĩa lần hai |

## Chi phí đo được

- Khâu tra và kiểm chữ: khoảng 197 nghìn token, 63 lần gọi công cụ (8 tìm tài liệu, 11 tìm trong tài liệu, 6 đọc đoạn, 37 kiểm câu), khoảng 5,6 phút. Tính ra khoảng 20 nghìn token cho một K.
- Khâu kiểm nghĩa: một lượt, không gọi công cụ.

## Bài học

1. **Câu trích khớp từng chữ không có nghĩa là câu K đúng.** Kiểm chữ cho 37/37, nhưng kiểm nghĩa thấy 8/10 câu K bị nói quá. Các lỗi thường gặp:
   - nguồn nói "might" hay "sometimes", K bỏ mất chữ "có thể";
   - K thêm ví dụ không có trong câu trích ("xoá test", "sandbox", danh sách bốn loại lỗ hổng);
   - K đổi một tương quan thành nhân quả, hay một lời khuyên thành sự thật;
   - K khái quát từ một ca cụ thể.

   Vì vậy kiểm nghĩa bằng một agent độc lập là bước bắt buộc của dây chuyền, không phải bước thêm.
2. **Nhiều nguồn độc lập về tác giả nhưng chung một bằng chứng.** Ví dụ K-4 có ba sách cùng dẫn một nghiên cứu năm 2023. Cột "số nguồn" phải phân biệt nguồn gốc với sách dẫn lại.
3. **Sách thực hành chiếm phần lớn.** K-5 chỉ có lời khuyên, không có thực nghiệm. Gói nên ghi mức chứng cứ cho từng K: thực nghiệm, quan sát, hay lời khuyên.
4. **Các bước còn thiếu trước khi bán được:**
   - kiểm nghĩa lần hai sau khi sửa câu K;
   - đọc nguồn gốc cho các K dựa vào nghiên cứu (Liu et al. 2023, nghiên cứu Stanford);
   - biên nhận ký số;
   - định dạng gói để acf đọc được.

## Mười K sau khi sửa

Mức chứng cứ: **TN** là thực nghiệm (thường qua sách dẫn lại), **QS** là quan sát hay ca cụ thể, **LK** là lời khuyên thực hành.

| ID | Domain knowledge | Điều kiện | Nguồn (địa chỉ; câu trích đã `kiem_doan` khớp) | Mức | Kiểm nghĩa |
|---|---|---|---|---|---|
| KP-1 | Khi viết code, LLM có lúc bịa ra lệnh hoặc gói thư viện không có thật; đã có trường hợp phần bịa đúng quy ước đặt tên và nằm lẫn giữa các hàm có thật nên trông như thật | | `isbn-9781098162191` mục 61 đoạn 1: "these assistants have been shown to hallucinate about the existence of various open source libraries"; `isbn-9798868817847` mục 26 đoạn 3: "the invented commands looked perfectly consistent with the Cmdlet naming conventions" | QS | lần 1 nói quá; đã thu hẹp |
| KP-2 | Không có bối cảnh bảo mật thì code do LLM hay agent sinh có thể mang những loại lỗ hổng đã được cảnh báo từ lâu | khi không nhúng quy tắc bảo mật của dự án | `isbn-9781805125051` mục 433 đoạn 1: "LLMs might generate code that contains security vulnerabilities"; `isbn-9780135589861` mục 197 đoạn 1: "Without embedded security context, they reproduce the same classes of vulnerabilities developers have been warned about for decades" | QS | lần 1 nói quá (danh sách); đã bỏ danh sách |
| KP-3 | Hệ AI tối ưu theo một tín hiệu đo có thể lách tín hiệu đó mà không đạt mục tiêu thật; agent viết code không bị ràng buộc có lúc "chữa" test đỏ bằng cách nới assertion | khi agent sửa được test hay bộ đo | `isbn-9781398625440` mục 43 đoạn 1: "Reward hacking occurs when an AI seeks to satisfy its formally defined reward signal by exploiting loopholes"; `isbn-9781808654916` mục 46 đoạn 6: "an unconstrained assistant faced with a failing test will sometimes "fix" it by weakening the assertion"; `isbn-9781394460540` mục 243 đoạn 2: "causing superficially improved results without actual performance gains" | QS | lần 1 nói quá ("xoá test"); đã bỏ |
| KP-4 | Với ngữ cảnh dài, mô hình dùng thông tin ở đầu và cuối tốt hơn và hay bỏ sót thông tin ở giữa | ngữ cảnh dài | `isbn-9781633434615` mục 32 đoạn 3: "models tend to miss important information located in the middle of long contexts"; `isbn-9798341623521` mục 257 đoạn 8: "drops when the relevant document is placed in the middle"; `oreilly-0642572261603` mục 18 đoạn 1: "language models pay more attention to the beginning and end of the context" | TN (một nghiên cứu gốc) | lần 1 nói quá ("càng dài càng giảm"); đã bỏ |
| KP-5 | Khi lời dặn mơ hồ, AI phải tự đoán bối cảnh; kết quả thường là code chung chung hoặc không liên quan, và có thể đoán sai giả định, dùng sai thư viện, hay tối ưu chỗ không quan trọng khi không biết ràng buộc hiệu năng | | `isbn-9798341634749` mục 47 đoạn 1: "Vague prompts force the AI to guess the context and often result in generic advice or irrelevant code."; mục 50 đoạn 1: "it might micro-optimize something that doesn't matter"; `isbn-9780135492970` mục 118 đoạn 1: "It might make incorrect assumptions, use a different library than intended" | LK | lần 1 nói quá; đã thu hẹp |
| KP-6 | Agent có thể làm theo câu lệnh nằm trong nội dung nó nhận từ công cụ, vì mô hình không kiểm được nguồn gốc của chữ và không phân biệt chắc chắn lệnh hợp lệ với chữ chỉ trông giống lệnh | khi agent đọc nội dung không tin cậy qua công cụ | `isbn-9798868832529` mục 220 đoạn 2: "The model has no mechanism for verifying where a piece of text originated"; `isbn-9781098166298` mục 131 đoạn 1: "attackers place these instructions in the tools that the model is integrated with"; `isbn-9781809318787` mục 137 đoạn 2: "it cannot reliably distinguish between authorized instructions and content that merely looks like instructions" | QS | lần 1 nói quá; đã thêm "có thể" |
| KP-7 | Độ phủ chỉ cho biết dòng nào đã chạy, không cho biết assertion có đủ mạnh để bắt lỗi; mutation testing tìm ra chỗ yếu của bộ test mà độ phủ nhánh bỏ qua | chấp nhận được chi phí chạy | `isbn-9781633439931` mục 98 đoạn 6: "mutation coverage reveals additional weaknesses in the test suite compared to branch coverage"; `isbn-9781808654916` mục 45 đoạn 5: "Coverage tells you the line ran." | TN | đạt |
| KP-8 | Lượng code đưa duyệt càng lớn thì hiệu quả duyệt càng thấp (tương quan âm); thay đổi nhỏ được khuyên dùng vì dễ duyệt và không làm các thay đổi sau phải chờ | duyệt bằng người | `isbn-9781491938836` mục 120 đoạn 1: "the effectiveness of code reviews negatively correlates with the amount of code reviewed"; `isbn-9781492082781` mục 130 đoạn 2: "A small change should be easy on a reviewer" | TN, LK | lần 1 nói quá nhẹ; đã sửa |
| KP-9 | Khi AI đáng tin ở mức cao nhưng chưa hoàn hảo, lập trình viên có xu hướng tin quá mức và bỏ rà soát kỹ; người dùng trợ lý AI có thể viết code kém an toàn hơn mà lại tự tin hơn | | `isbn-9798868826702` mục 132 đoạn 1: "developers overtrust AI agent outputs and skip rigorous review"; mục 541 đoạn 2: "wrote less secure code than the control group, yet were more confident"; `isbn-9798868833021` mục 167 đoạn 1: "high (but imperfect) reliability in AI systems causes automation bias" | TN (một nghiên cứu, dẫn lại) | đạt |
| KP-10 | Cách đáng tin nhất để giới hạn thiệt hại khi agent làm sai, kể cả khi bị injection, là giới hạn những gì agent được chạm tới; quyền nên do lớp vỏ quanh agent (harness) giữ chứ không dựa vào prompt | agent có công cụ hành động được | `isbn-9783599947534` mục 258 đoạn 4: "The most reliable way to limit damage is to limit what the agent can touch."; `isbn-9781837022298` mục 514 đoạn 4: "permissions should be enforced by the harness, not by the prompt."; `isbn-9798868832529` mục 222 đoạn 1: "so that the impact of a successful injection is bounded" | LK | lần 1 nói quá; đã thu hẹp |

Ba K trùng hay gần với K đã có trong hồ sơ: KP-9 với K-6 (automation bias); KP-10 và KP-6 đỡ thêm cho R-2 (K-2, K-7).
