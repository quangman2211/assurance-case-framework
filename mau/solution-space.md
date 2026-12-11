# Solution space: <tên dự án>

Điều mình chọn để đạt problem space. Mỗi dòng có cột Gốc chỉ về đúng một chỗ: một mã trong `problem-space.md`, "chủ dự án chọn" (kèm câu hỏi A/B đã hỏi), "đã tra" hoặc "đã đo" (kèm kết quả). Dòng không có gốc thì máy báo đỏ.

File có hai phần, khác loại nhau. Tên hai phần theo Zave và Jackson (specification) và Sommerville (system requirements, design specifications) (Zave và Jackson 1997, mục 3 và 6.3):

| Phần | Là gì | Đổi thì phải chạy lại | Ai được đổi |
|---|---|---|---|
| Specification | Lời hứa ở cửa: phần mềm nhận gì, trả gì cho thế giới. Chỉ nói thứ nhìn thấy được ở chỗ giáp giữa phần mềm và môi trường | Chứng minh 1 (S, K ⊢ R) và chứng minh 2 | Agent, nhưng không được làm hỏng chứng minh 1 |
| Design | Cách làm bên trong máy: đặc tính, mô hình, công nghệ | Chỉ chứng minh 2 (phần mềm thoả phần Specification) | Agent tự do, miễn phép kiểm của phần Specification vẫn xanh |

Nói gì về bên trong máy ở phần Specification là thiên lệch về cách làm (implementation bias): thiết kế đổi thì lời hứa phải đổi theo, chứng minh 1 phải làm lại mà không cần.

Không ghi quy ước ở đây. Điều chọn cách nào cũng không đổi kết quả ở problem space (đếm từ 0 hay 1, tên trường, cách cắt khoảng trắng) thì người xây tự chốt và ghim bằng phép kiểm trong `kiem/`.

# Specification: lời hứa ở cửa

## 1. System requirements

Phần mềm phải làm gì để thế giới mong muốn xảy ra. Nói cái gì, không nói làm thế nào. Thuật ngữ: Zave và Jackson 1997 (Specification); INCOSE (design input).

Một specification theo Zave và Jackson: chỉ dùng hiện tượng phần mềm thấy được (PH loại "phần mềm thấy" hoặc "phần mềm điều khiển"), không ép môi trường, không nói về tương lai.

| Mã | Phần mềm phải | Hiện tượng dùng | Gốc | Phép kiểm |
|---|---|---|---|---|
| SR-1 | | PH-… | R-…, CQ-… | `kiem/…` |

### Lập luận S, K ⊢ R

Mỗi requirement phải chỉ ra: những SR nào, cộng những sự thật K nào, thì requirement đó đạt.

| Requirement | Nhờ SR | Cộng với K |
|---|---|---|
| R-1 | SR-… | K-… |

## 2. Known limits

Điều lời giải này không hứa, đã biết trước. Một R không chứng minh được (thiếu K đúng, hoặc cần ép môi trường) thì ghi ở đây và hỏi chủ dự án, không lặng lẽ bỏ.

| Mã | Giới hạn | Ảnh hưởng tới | Gốc |
|---|---|---|---|
| KL-1 | | CQ-…, O-… | chủ dự án chọn / để sau |

# Design: bên trong máy

## 3. Architecture characteristics

Chất lượng phải giữ, mỗi đặc tính có ngưỡng và một phép đo máy chạy được. Đặc tính khách thấy được ở cửa (độ đúng, thời gian trả lời) thì ghi thành SR ở phần Specification; ở đây là đặc tính bên trong (dễ sửa, dễ thay, chạy trên máy nào). Thuật ngữ: đặc tính kiến trúc; phép đo là fitness function.

| Mã | Đặc tính | Ngưỡng | Gốc | Phép đo |
|---|---|---|---|---|
| AC-1 | | | O-…, AS-… | `kiem/…` |

## 4. Bounded contexts

Ranh giới mô hình. Tách một context mới khi một thuật ngữ mang nghĩa khác. Thuật ngữ: DDD (solution space).

| Mã | Context | Trách nhiệm | Phục vụ miền con | Gốc |
|---|---|---|---|---|
| BC-1 | | | SD-… | |

### Ngôn ngữ chung của BC-1

Thuật ngữ ghi theo SKOS. Khác với Glossary ở problem space: đây là nghĩa trong mô hình, có thể hẹp hơn lời khách.

| Nhãn chính | Tên khác | Định nghĩa | Ví dụ | Từ thuật ngữ nào ở problem space |
|---|---|---|---|---|
| | | | | |

## 5. Decisions

Quyết định kiến trúc và công nghệ. Mỗi quyết định ghi các phương án đã cân nhắc. Thuật ngữ: ADR.

| Mã | Vấn đề | Phương án | Chọn | Gốc | Hệ quả |
|---|---|---|---|---|---|
| D-1 | | A; B | | | |

## 6. Constraints

Chỗ bắt buộc phải nói cách làm. Mỗi dòng phải có lý do. Thuật ngữ: INCOSE (implementation requirement treated as constraint).

| Mã | Bắt buộc | Lý do | Gốc |
|---|---|---|---|
| CO-1 | | | BP-… |

## Kiểm bằng máy

- Mọi mã trong cột Gốc phải tồn tại trong `problem-space.md`.
- Mọi R và CQ trong problem space phải có ít nhất một SR, hoặc một KL nói vì sao không làm.
- Mọi O phải có ít nhất một SR hoặc AC; mọi AS có Potential Impact là Risk phải có ít nhất một AC hoặc KL; mọi BP phải có ít nhất một CO.
- Mọi R phải có một dòng trong bảng S, K ⊢ R.
- SR chỉ được dùng PH loại "phần mềm thấy" hoặc "phần mềm điều khiển".
- Mọi SR và AC phải có phép kiểm tồn tại trong `kiem/`.
- Dòng mang Gốc "agent tự chọn" thì đỏ.
- Phần Specification không được nhắc tên của phần Design (mã BC, D, công nghệ). Phần Design được chỉ về phần Specification.
- Phần Specification đổi thì chạy lại cả bảng S, K ⊢ R; chỉ phần Design đổi thì chỉ chạy phép kiểm trong `kiem/`.
