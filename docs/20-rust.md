# 20 · Quy chuẩn lập trình Rust

## Ranh giới mã nguồn

Giữ CLI mỏng. Tách logic miền khỏi I/O bằng trait cho kho dữ liệu, đồng hồ, mô hình và driver. ProjectId, ReleaseId và RunId dùng kiểu riêng. Scope chỉ được tạo sau xác thực. Chỉ ApprovedPlan có thể chuyển thành lệnh chạy. Phân biệt lỗi nghiệp vụ với lỗi hạ tầng để tránh gắn FAIL cho lỗi driver.

```rust
enum Decision<T> {
    Ready(T),
    Clarify(Vec<String>),
    Blocked { reason: String },
}
```

Đưa lỗi có thể xử lý về Result, không dùng unwrap cho dữ liệu bên ngoài. Các test có thể dùng expect hoặc unwrap cho thiết lập. Không dùng Debug mặc định cho kiểu chứa bí mật. Cấm unsafe trong logic miền. Nếu cần tích hợp native, cô lập và ghi rõ điều kiện an toàn cùng kiểm thử.

## Quy ước thay đổi

- Tên hàm là động từ cụ thể, tên kiểu biểu đạt phạm vi. Mỗi thao tác I/O có deadline và đường hủy. Không giữ khóa trong lúc chờ driver.
- Dùng UTC cho sự kiện và đồng hồ đơn điệu cho khoảng thời gian. Sắp theo ID khi điểm bằng nhau để kiểm thử ổn định.
- Commit Cargo.lock cho ứng dụng sau khi tạo bằng toolchain được chọn. Khai báo lý do và giấy phép khi thêm crate.
- Mỗi PR nêu US, FR, AT, rủi ro và cách quay lui. Mỗi lỗi thêm một regression test dùng fixture giả.

## Các lệnh kiểm tra

```sh
python3 tools/check.py
cargo fmt --all -- --check
cargo clippy --all-targets --offline -- -D warnings
cargo test --offline
```

Cần cài rustfmt, clippy và llvm-tools-preview trước khi dùng. Đây là mục tiêu review. Workflow CI chạy kiểm tra Python, rustfmt, clippy, cargo test và báo cáo coverage với cargo-llvm-cov. Báo rõ lệnh chưa chạy khi thiếu công cụ.
