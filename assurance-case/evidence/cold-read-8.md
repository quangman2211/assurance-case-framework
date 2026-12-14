# Cold read lần 8: lát SL-2d (14/12/2026)

Một agent mới chỉ đọc các tệp trong `checks/cold-read-allow.txt` cùng code liên quan (`config.rs`, `scaffold.rs`, `trace.rs`, `slices.rs`, `bin/acf.rs`, `bin/guard/`), rồi xét SR-44 tới SR-53, C-95 tới C-121, K-27 tới K-31. Có 53 điểm. Mười điểm thuộc ô ④, ghi vào Unknowns để chủ dự án trả lời từng câu. Các điểm ô ② agent sửa trong Specification ở PR sau, khi các câu ④ đã có trả lời, vì nhiều câu chữ phụ thuộc vào đó.

| # | Điểm | Cách xử lý |
|---|---|---|
| 1, 2 | SR-29 chưa nhận khoá `partitioning_*`; SR-27, SR-31 chưa liệt kê luật mới | ②: thêm khoá vào SR-29; thêm luật vào SR-27, SR-31 |
| 3 | SR-47: `acf/src/bin/` (Cargo ép) không là bounded context hay prefLabel; câu miễn dựa vào SR-17 không áp được dưới `partitioning_roots` | ④ (Unknowns) |
| 4, 5 | SR-53: "code mà `acf check` chạy" không định nghĩa được; luật nằm ở đâu; PC-1 có Old không phải đường dẫn | ②: SR-53 là test của repo, không phải luật của `acf check`; Old là danh sách đường dẫn, khớp tiền tố Đã sửa SR-53, SR-52; PC-1 ở Unknowns. |
| 6 | SR-52 lách được: xoá dòng `open`, đổi `Closes with`, đổi tên Old | ②: với `--base`, đổi hay bỏ dòng `open` cần `Choice: C-n`; thêm KL |
| 7 | Lời tự nêu của chủ dự án nằm ở sổ lời, nhưng SR-4 và `Choice:` vẫn đòi dòng C | ④ (Unknowns) |
| 8 | Chuyển C-12 sang sổ lời làm gãy Rationale (SR-6) và chuỗi truy SR-7 | ②: giữ mã C-n, ô Choice ghi `moved to ST-m`; SR-6, SR-7 được đi qua ST Không làm: C-123 cho dòng có ST `approval` được một phương án, nên không phải chuyển C-12 sang sổ lời. |
| 9 | Hai lối thoát không có mốc (SR-45 "owner-stated", SR-49 "có từ trước") | ②: chỉ áp cho dòng đã có ở nhánh đích |
| 10 | SR-51 chuyển gốc tin cậy sang `acf.toml` mà không khoá nó | ②: guard ghi cứng `acf.toml`, `.github/`, thư mục guard; thêm `/acf.toml` vào CODEOWNERS (PR khoá) Đã sửa SR-51 (phần Specification); dòng CODEOWNERS làm ở PR khoá của SL-2e. |
| 11 | SR-48 "tệp khoá" không có cơ chế; đưa vào `owner_files` thì thành vòng tròn với SR-49 | ②: theo mẫu SR-42, khoá bằng CODEOWNERS, không vào `owner_files` Đã sửa SR-48. |
| 12 | Sổ lời chỉ-thêm, không có đường gỡ lời lỡ chứa điều riêng | ④ (Unknowns) |
| 13 | SR-46 chặn cả việc đã lên lịch (dời thư mục, viết bù D-n); chỉ giữ ô Decision; nhánh đích là gì | ②: so theo mã ở merge-base; giữ cả Status `superseded by`; đổi được khi có `Choice: C-n` Đã sửa SR-46. |
| 14 | Mức chặn và miễn của SR-44 tới 49, 52 không nói | ②: mỗi SR một câu về mức (RED, NOTE, MARK) và miễn Đã sửa: câu chung ở SR-44. |
| 15 | SR-44 nhận bảng theo cột Decision mà lại đỏ khi thiếu cột Decision | ②: nhận bảng theo cột `ID` cùng một trong các cột đặc trưng, hoặc theo dòng `D-n` |
| 16 | Hồ sơ cũ đỏ hàng loạt khi nâng bản; `acf init` chưa hứa sinh sổ lời, cột Statement, các bảng mới | ②: sửa SR-50, nói rõ cách xử lý khi thiếu tệp, bảng Đã sửa SR-50. |
| 17 | `acf init` luôn ghi `acf.toml`, nên SR-7 bật mặc định cho mọi dự án mới | ④ (Unknowns) |
| 18 | SR-26, SR-34, README còn tả bố cục cũ; `init` lần hai trên bố cục cũ sinh hồ sơ rỗng thứ hai | ②: sửa SR-26, SR-34, SR-50 Đã sửa SR-26, SR-50; SR-34 dẫn SR-26 nên theo luôn; README sửa ở điểm 51. |
| 19 | SR-47: thêm dòng vào bảng Bounded contexts (không khoá) là hợp thức hoá `utils/` | ②: với `--base`, đổi bảng cần `Choice: C-n` Đã sửa SR-47. |
| 20 | Cột Requirements của SL-2d thiếu R-2, R-7 mà SR-50, SR-51 truy về | ④ (Unknowns) |
| 21 | Chữ của R-3, R-4 không chứa điều SR-44, 46, 52, 53 giữ | ④ (Unknowns) |
| 22 | Tên cột, giá trị, tên bảng mới chưa có dòng C; "statement" mang hai nghĩa | ④ (Unknowns) |
| 23 | Proof 2 của SL-2d không chạy trên hồ sơ repo này trước SL-2e | ②: CI chạy thêm `acf check --base` từ SL-2d (PR khoá) Không cần PR khoá: luật của SL-2d (SR-44 tới SR-46, SR-48, SR-49, SR-52, SR-53) đã chạy trên repo qua `checks proof1` và `checks sr4` (job proof1), phần `--base` qua `sr4` (#110 tới #117). SR-47 chỉ ở `acf check`, chạy khi repo khai `partitioning_*` (SL-2e). |
| 24 | SR-45 hẹp hơn C-98 (dòng C không có Context, Compliance) mà lại rộng hơn (mọi Type) | ④ (Unknowns) |
| 25 | SR-51, SR-53 nói về bên trong máy | ②: chuyển thành dòng D-n, Compliance là check Chưa làm: R-11 đứng tên SR-53 trong Argument, chuyển sang D-n thì Proof 1 mất chỗ dựa; xét lại ở SL-2e cùng SR-51. Đã sửa theo C-141: SR-53 thành luật `acf check --base` cho mọi dự án; phần riêng của repo thành D-28; SR-51 thành D-29. |
| 26 tới 44 | Chỗ mơ hồ: đếm phương án, ô trống, Trace, Compliance, Status, `manual:`, dạng khoá `partitioning_*`, thư mục nào được xét, so tên, `feature`, `--base`, một bộ luật cho mọi gốc, biên của sổ lời, Kind, "nguyên văn", nhiều bảng của `choices.md`, Statement trong SR-4, gốc tính đường dẫn, vế đỏ thiếu của SR-52, hai cách đếm tên ở gốc | ②: sửa từng SR theo đề xuất của lần đọc; thêm KL cho `manual:` và cho một bộ luật mọi gốc Đã sửa: 31 (KL-46), 32, 33, 37 (KL-48) ở SR-47; 36 ở SR-44; 38 ở SR-48; 39, 41, 42 đã xong ở C-123, C-129, SR-49. |
| 45 | Hai nguồn cho tên module (SR-14 Glossary, SR-47 thêm bảng Bounded contexts); README tách ubiquitous language khỏi Glossary | ②: ubiquitous language của một bounded context là Glossary; sửa README Đã sửa README. |
| 46 | TC-2 nói agent đặt tên module; C-121 nói chủ dự án chốt | ④ (Unknowns) |
| 47 | Lý do xếp ô ④ của C-99 dựa vào tên ở gốc, nay không còn | ②: ghi lý do mới ở SR-47 (đổi cách chia khó đảo, C-98) |
| 48 | Thứ tự làm: bảng D, PC, Bounded contexts phải có trước check | ②: ghi thứ tự vào Unknowns Đã ghi vào Unknowns. |
| 49 | `choices.md`, `architecture-characteristics.md`, `vocabulary.md`, `sources.md` ở gốc hay vào `assurance-case/` | ④ (Unknowns) |
| 50 | SR và README vẫn nói `drafts/` sau C-115 | ②: đổi khi dời thư mục Đã sửa: SR-7, SR-16, SR-41 (D-27), README và CLAUDE.md (#138, #139). |
| 51 | README trái lát này (Design "freely", Who edits what, lệnh cài, liên kết) | ②: PR không khoá sau khi tên chốt Đã sửa: bảng Who edits what (Specification theo SR-21, Design theo SR-44, SR-46, sổ lời theo SR-48), bỏ "freely", liên kết sau khi dời thư mục. Lệnh cài vẫn trỏ tag `v0.4.0` (gói `checks`), đúng với bản đó. |
| 52 | Thuật ngữ thiếu hay hai nghĩa (stakeholder statement, partitioning, dossier, "assurance case", "domain", "Status") | ②: thêm dòng với tên đã chốt; ④ cho tên chưa chốt (điểm 22) Đã thêm `partitioning`, `stakeholder statement` (C-129); `dossier`, `domain`, `Status` đã sửa ở C-143 (`dossier` là hiddenLabel của `assurance case`). |
| 53 | Bảng Argument thiếu dẫn KL và tiền đề | ②: thêm KL vào cột Tình trạng; thêm vế khoá `acf.toml` vào SR-51 Đã sửa: KL vào cột Tình trạng của R-3, R-5; vế khoá ở SR-51. |
