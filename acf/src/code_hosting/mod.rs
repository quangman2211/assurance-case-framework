//! Code hosting (SD-8, BC-2, D-31): adapter cho từng nền tảng lưu mã. Mỗi adapter dịch từ
//! của nền tảng (pull request, review, CODEOWNERS) sang từ của BC-1 (change proposal, owner
//! approval, code owner) qua port ở `crate::choice::owner_approval` (C-156).

pub mod github;
