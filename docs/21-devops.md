# 21 · Build, triển khai và khôi phục

## Trạng thái các môi trường

| Môi trường | Đầu vào | Quyền tối đa |
|---|---|---|
| Local | Fixture tổng hợp | CLI không cần VM cho tra cứu |
| CI | Checkout sạch, không có bí mật thật | Chạy kiểm tra, không cấp máy ảo cá nhân |
| Pilot | Ảnh VM có digest, nguồn đã duyệt | Một worker, mạng giới hạn, không production |
| Phát hành | Binary đã kiểm chứng theo target | Chỉ cấu hình có bằng chứng AT-13 |

## Xây dựng

[Workflow hiện tại](../.github/workflows/check.yml) chạy kiểm tra hồ sơ và Rust test trên Linux. Không tự triển khai. Từ checkout sạch có Python 3.9+ và Rust, thực hiện

```sh
python3 tools/check.py
cargo test --offline
cargo build --release --offline
./target/release/virtual-qa DEMO_A r1 login
python3 tools/check.py --zip
```

Lệnh cuối tạo gói tài liệu và source ở thư mục cha, không kèm binary, dữ liệu cá nhân hay ổ VM. Khi có dependency mới, chuẩn bị cache và lockfile trước khi chạy offline. Đối với bản phát hành, lưu target, phiên bản toolchain, revision Git, checksum binary và kết quả kiểm thử. Tách gói production khỏi gói tài liệu.

## Trình tự pilot đề xuất

Sao lưu dữ liệu, kiểm tra khả năng khôi phục và quyền lưu trữ. Chạy migration trên bản sao. Dừng cấp job, đợi worker rảnh, triển khai một phiên bản thử. Xác minh quyền, truy xuất nguồn, tạo run, cancel và cleanup trước mở hàng đợi. Không gửi tài liệu lên dịch vụ ngoài.

Nếu lỗi, ngừng nhận job, cách ly worker chưa kết thúc, khôi phục binary cùng bản sao kho tương thích và dựng lại cache. Đối soát run dang dở trước khi mở lại. Ghi người thực hiện và thời gian phục hồi. Tình huống sự cố xem [05](05-quality-ops.md).
