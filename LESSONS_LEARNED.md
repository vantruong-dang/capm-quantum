# 📚 RÚT KINH NGHIỆM - LESSONS LEARNED

## 🔴 CÁC LỖI ĐÃ XẢY RA VÀ CÁCH XỬ LÝ

### 1. **File Test Trùng Lặp**

**Vấn đề:**
- Tạo file test trong thư mục con (`tests/unit/`, `tests/integration/`, `tests/property/`)
- Sau đó phát hiện Rust không nhận diện các file trong thư mục con
- Tạo lại file ở cấp trên `tests/` để test chạy được
- **QUÊN XÓA** các file cũ → Trùng lặp

**Files bị trùng:**
- `tests/spectral_tests.rs` ↔ `tests/unit/spectral_tests.rs` ✅ Đã xóa
- `tests/invariants.rs` ↔ `tests/property/invariants.rs` ✅ Đã xóa
- `tests/algorithm_1.rs` ↔ `tests/integration/algorithm_1.rs` ✅ Đã xóa
- `tests/three_pillars.rs` ↔ `tests/integration/three_pillars.rs` ✅ Đã xóa

**Bài học:**
- ✅ Luôn kiểm tra `git status` trước khi commit
- ✅ Rust chỉ nhận diện file trực tiếp trong `tests/` làm integration tests
- ✅ Xóa file cũ ngay khi tạo file mới thay thế

### 2. **Cấu Trúc Test Không Đúng**

**Vấn đề:**
- Ban đầu muốn tổ chức test theo cấu trúc: `tests/unit/`, `tests/integration/`, `tests/property/`
- Nhưng Rust **KHÔNG** nhận diện các file trong thư mục con
- Phải đặt tất cả file test ở cấp trên `tests/`

**Giải pháp:**
- Đặt tất cả integration tests trực tiếp trong `tests/`
- Sử dụng naming convention: `*_tests.rs` cho unit tests, `*_integration.rs` cho integration tests
- Hoặc giữ thư mục con chỉ để tổ chức, nhưng không đặt file test trong đó

**Bài học:**
- ✅ Hiểu rõ cách Rust nhận diện test files
- ✅ Kiểm tra `cargo test` ngay sau khi tạo file test
- ✅ Đọc documentation về Rust test structure

### 3. **Dependencies Build Issues**

**Vấn đề:**
- `ndarray-linalg` với feature `openblas` không build được trên Windows
- Lỗi: "Non-vcpkg builds are not supported on Windows"

**Giải pháp:**
- Đổi sang feature `intel-mkl` thay vì `openblas`
- Hoặc sử dụng feature `system` nếu đã cài đặt OpenBLAS system-wide

**Bài học:**
- ✅ Kiểm tra compatibility của dependencies với platform
- ✅ Test build trên target platform trước khi commit
- ✅ Có thể sử dụng conditional features cho cross-platform support

### 4. **Unused Variables Warnings**

**Vấn đề:**
- Nhiều biến không sử dụng trong placeholder code
- Compiler warnings làm nhiễu output

**Giải pháp:**
- Thêm prefix `_` cho unused variables: `_h_pq`, `_e`, `_eta`
- Hoặc sử dụng `#[allow(unused_variables)]` nếu cần

**Bài học:**
- ✅ Fix warnings ngay khi xuất hiện
- ✅ Sử dụng `cargo clippy` để phát hiện warnings sớm
- ✅ Clean code từ đầu, không để warnings tích lũy

### 5. **Cargo.lock trong .gitignore**

**Vấn đề:**
- Đã ignore `Cargo.lock` trong `.gitignore`
- Nhưng thực tế nên commit `Cargo.lock` cho binary projects để đảm bảo reproducible builds

**Giải pháp:**
- Giữ ignore cho library projects (như hiện tại)
- Nếu là binary project, nên commit `Cargo.lock`

**Bài học:**
- ✅ Hiểu rõ khi nào nên commit `Cargo.lock`
- ✅ Library projects: ignore
- ✅ Binary projects: commit

## ✅ CHECKLIST TRƯỚC KHI PUSH LÊN GITHUB

### 1. Kiểm tra Files
- [x] Không có file trùng lặp
- [x] Không có file rác (target/, *.pdb, *.rs.bk)
- [x] Tất cả source code đã được commit
- [x] Documentation đầy đủ

### 2. Kiểm tra Build
- [x] `cargo check` pass
- [x] `cargo test` pass
- [x] Không có warnings nghiêm trọng
- [x] Build trên target platform thành công

### 3. Kiểm tra Git
- [x] `git status` clean (chỉ có files cần thiết)
- [x] `.gitignore` đầy đủ
- [x] Commit message rõ ràng
- [x] Không có sensitive data (API keys, passwords)

### 4. Kiểm tra Documentation
- [x] README.md đầy đủ
- [x] Code comments đầy đủ
- [x] Examples hoạt động
- [x] License file có

## 🎯 BEST PRACTICES
[package]
name = "capm-quantum"
version = "0.3.0"
edition = "2024" # Chúc mừng bạn đã lên Edition mới nhất

[dependencies]
# Nhóm tính toán lõi (Cần cập nhật để tối ưu SIMD)
ndarray = "0.17"
ndarray-linalg = { version = "0.17", features = ["intel-mkl"] }
sprs = "0.11" # sprs cập nhật khá chậm, 0.11 vẫn là bản ổn định nhất
faer = "0.19" # Nâng cấp bắt buộc nếu dùng cho HPC

# Nhóm tiện ích và song song
num-complex = "0.4"
rand = "0.9" # Lưu ý: API 0.9 có thay đổi so với 0.8
rand_chacha = "0.3"
rayon = "1.10" # Cải thiện hiệu năng đa luồng
itertools = "0.14"

# Nhóm Infrastructure
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
csv = "1.3"
thiserror = "1.0"

[dev-dependencies]
approx = "0.5"
proptest = "1.6" # Bản mới hơn hỗ trợ tốt hơn cho Edition 2024

1. **Luôn chạy `cargo test` sau mỗi thay đổi**
2. **Kiểm tra `git status` trước khi commit**
3. **Fix warnings ngay khi xuất hiện**
4. **Test build trên target platform**
5. **Review code trước khi push**
6. **Giữ commit history clean và meaningful**
