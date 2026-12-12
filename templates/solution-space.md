# Solution space: <tên dự án>

Điều mình chọn để đạt problem space. Mỗi dòng có cột Trace chỉ về đúng một chỗ: một mã trong `problem-space.md`, "chủ dự án chọn" (kèm câu hỏi A/B đã hỏi), "đã tra" hoặc "đã đo" (kèm kết quả). Dòng không có gốc thì máy báo đỏ.

File có hai phần, khác loại nhau. Tên hai phần theo Zave và Jackson (specification) và Sommerville (system requirements, design specifications) (Zave và Jackson 1997, mục 3 và 6.3):

| Part | Là gì | Rerun on change | Who edits |
|---|---|---|---|
| Specification | Lời hứa ở cửa: phần mềm nhận gì, trả gì cho thế giới. Chỉ nói thứ nhìn thấy được ở chỗ giáp giữa phần mềm và môi trường | Proof 1 (S, K ⊢ R) và Proof 2 | Agent, nhưng không được làm hỏng Proof 1 |
| Design | Cách làm bên trong máy: đặc tính, mô hình, công nghệ | Chỉ Proof 2 (phần mềm thoả phần Specification) | Agent tự do, miễn phép kiểm của phần Specification vẫn xanh |

Nói gì về bên trong máy ở phần Specification là thiên lệch về cách làm (implementation bias): thiết kế đổi thì lời hứa phải đổi theo, Proof 1 phải làm lại mà không cần.

Không ghi quy ước ở đây. Điều chọn cách nào cũng không đổi kết quả ở problem space (đếm từ 0 hay 1, tên trường, cách cắt khoảng trắng) thì người xây tự chốt và ghim bằng phép kiểm trong `checks/`.

# Specification: lời hứa ở cửa

## 1. System requirements

Phần mềm phải làm gì để thế giới mong muốn xảy ra. Nói cái gì, không nói làm thế nào. Thuật ngữ: Zave và Jackson 1997 (Specification); INCOSE (design input).

Một specification theo Zave và Jackson: chỉ dùng hiện tượng phần mềm thấy được (PH loại "environment-controlled, shared" hoặc "machine-controlled"), không ép môi trường, không nói về tương lai.

| ID | System requirement | Phenomena | Trace | Check |
|---|---|---|---|---|
| SR-1 | | PH-… | R-…, CQ-… | `checks/…` |

### Argument: S, K ⊢ R

Mỗi requirement phải chỉ ra: những SR nào, cộng những sự thật K nào, thì requirement đó đạt.

| Requirement | System requirements | Domain knowledge |
|---|---|---|
| R-1 | SR-… | K-… |

## 2. Known limitations

Điều lời giải này không hứa, đã biết trước. Một R không chứng minh được (thiếu K đúng, hoặc cần ép môi trường) thì ghi ở đây và hỏi chủ dự án, không lặng lẽ bỏ.

| ID | Known limitation | Affects | Trace |
|---|---|---|---|
| KL-1 | | CQ-…, O-… | chủ dự án chọn / để sau |

# Design: bên trong máy

## 3. Architecture characteristics

Chất lượng phải giữ, mỗi đặc tính có ngưỡng và một phép đo máy chạy được. Đặc tính khách thấy được ở cửa (độ đúng, thời gian trả lời) thì ghi thành SR ở phần Specification; ở đây là đặc tính bên trong (dễ sửa, dễ thay, chạy trên máy nào). Thuật ngữ: đặc tính kiến trúc; phép đo là fitness function.

| ID | Architecture characteristic | Threshold | Trace | Fitness function |
|---|---|---|---|---|
| AC-1 | | | O-…, AS-… | `checks/…` |

## 4. Bounded contexts

Ranh giới mô hình. Tách một context mới khi một thuật ngữ mang nghĩa khác. Thuật ngữ: DDD (solution space).

| ID | Bounded context | Responsibility | Subdomain | Trace |
|---|---|---|---|---|
| BC-1 | | | SD-… | |

### Ubiquitous language: BC-1

Thuật ngữ ghi theo SKOS. Khác với Glossary ở problem space: đây là nghĩa trong mô hình, có thể hẹp hơn lời khách.

| prefLabel | altLabel | definition | example | Glossary term |
|---|---|---|---|---|
| | | | | |

## 5. Decisions

Quyết định kiến trúc và công nghệ. Mỗi quyết định ghi các phương án đã cân nhắc. Thuật ngữ: ADR.

Đây là lựa chọn công khai (ô ②, C-52): agent tự quyết, nhưng phương án và đánh đổi phải có nguồn trong reference corpus (C-54, C-66). Cột Sources for options ghi địa chỉ đoạn (`isbn-…` mục N). Không tìm được nguồn thì lựa chọn đó là riêng: chuyển thành một dòng Unknowns ô ④ để hỏi chủ dự án.

| ID | Context | Options | Sources for options | Decision | Trace | Consequences |
|---|---|---|---|---|---|---|
| D-1 | | A; B | | | | |

## 6. Design constraints

Chỗ bắt buộc phải nói cách làm. Mỗi dòng phải có lý do. Thuật ngữ: INCOSE (implementation requirement treated as constraint).

| ID | Design constraint | Rationale | Trace |
|---|---|---|---|
| CO-1 | | | BP-… |

## Machine checks

- Mọi mã trong cột Trace phải tồn tại trong `problem-space.md`.
- Mọi R và CQ trong problem space phải có ít nhất một SR, hoặc một KL nói vì sao không làm.
- Mọi O phải có ít nhất một SR hoặc AC; mọi AS có Potential Impact là Risk phải có ít nhất một AC hoặc KL; mọi BP phải có ít nhất một CO.
- Mọi R phải có một dòng trong bảng Argument (S, K ⊢ R).
- SR chỉ được dùng PH loại "environment-controlled, shared" hoặc "machine-controlled".
- Mọi SR và AC phải có phép kiểm tồn tại trong `checks/`.
- Dòng có Trace là "agent tự chọn" thì đỏ.
- Phần Specification không được nhắc tên của phần Design (mã BC, D, công nghệ). Phần Design được chỉ về phần Specification.
- Phần Specification đổi thì chạy lại cả bảng S, K ⊢ R; chỉ phần Design đổi thì chỉ chạy phép kiểm trong `checks/`.
