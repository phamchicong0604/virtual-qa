# Hướng dẫn phát triển Virtual QA

Áp dụng trong thư mục này. Đọc [README](README.md), [backlog](BACKLOG.md) và [ma trận](docs/23-traceability.md) trước khi chọn công việc. Tôn trọng thay đổi đang có của người dùng.

## Phạm vi và bảo mật

- Chỉ dùng DEMO_A, DEMO_B và fixture giả trong ví dụ. Không lấy tên, tài liệu, tài khoản hoặc dữ liệu từ dự án khác. Không đưa bí mật vào mã, ảnh, prompt hoặc nhật ký.
- Tài liệu thiết kế mô tả đích phát triển. Kiểm tra mã và bằng chứng trước khi tuyên bố một tính năng đã hoạt động.
- Không gửi input đến desktop host. Dùng fake driver hoặc máy ảo thử nghiệm đã cấp riêng. Giữ hành động trong phạm vi người dùng yêu cầu.
- Không tự thay expected, bỏ assertion, nâng quyền hoặc duyệt bài học để test đạt.

## Khi sửa

1. Xác định story, yêu cầu và bài nghiệm thu. Theo [quy chuẩn Rust](docs/20-rust.md). Cập nhật hợp đồng và ma trận nếu đổi hành vi.
2. Dùng dữ liệu giả, kiểm tra cả đường thành công, từ chối, mất quyền và lỗi hạ tầng có liên quan. Không chạy giao dịch ngoài môi trường thử.
3. Chạy `python3 tools/check.py` và các lệnh Rust phù hợp khi có toolchain. Nêu rõ phần chưa chạy. Chỉ đánh dấu Done khi đủ bằng chứng.
4. Khi được yêu cầu đóng gói, dùng `python3 tools/check.py --zip` và kiểm tra danh sách file. Không tự xuất bản, gửi dữ liệu hoặc triển khai bên ngoài.
