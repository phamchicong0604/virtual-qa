# Virtual QA · Hồ sơ dự án và nguyên mẫu Rust

Virtual QA nhận yêu cầu của QA, chọn kiến thức đúng dự án và phiên bản, đề xuất kịch bản có căn cứ, rồi điều phối kiểm thử trong máy ảo độc lập. QA Lead kiểm soát những gì hệ thống được phép học và dùng lại.

**Trạng thái 0.1.0** · Bản thiết kế đề xuất và mã mẫu CLI cho bước tra cứu. Chưa có sản phẩm chạy kiểm thử tự động. DEMO_A và DEMO_B ở đây dùng dữ liệu mô phỏng. Chưa kết nối ứng dụng, tài liệu hay tài khoản thật.

| Khi cần | Đọc |
|---|---|
| Chốt phạm vi, giá trị và quyết định còn mở | [01 · Sản phẩm](docs/01-product.md) |
| Phân tích yêu cầu và điều kiện nghiệm thu | [02 · Đặc tả hệ thống](docs/02-srs.md) |
| Chia module Rust và xác định ranh giới tin cậy | [03 · Kiến trúc và quyết định](docs/03-architecture.md) |
| Thiết kế dữ liệu, API và vòng đời tác vụ | [04 · Hợp đồng kỹ thuật](docs/04-contracts.md) |
| Chuẩn bị kiểm thử, triển khai và xử lý sự cố | [05 · Kiểm thử và vận hành](docs/05-quality-ops.md) |
| Phân công, theo dõi phụ thuộc và nghiệm thu | [Backlog duy nhất](BACKLOG.md) |

## Chỉ mục thiết kế chi tiết

Hồ sơ có 26 tài liệu Markdown. Số thứ tự trong docs dành riêng cho 23 tài liệu chuyên môn. Ba tệp ở thư mục gốc là README, BACKLOG và [hướng dẫn phát triển](AGENTS.md).

- [06 · Yêu cầu nghiệp vụ (BRD)](docs/06-brd.md)
- [07 · Thiết kế tổng thể (HLD)](docs/07-hld.md)
- [08 · Thiết kế module (LLD)](docs/08-lld.md)
- [09 · Thiết kế cơ sở dữ liệu](docs/09-database.md)
- [10 · Đặc tả API](docs/10-api.md)
- [11 · Suy luận và lập kế hoạch](docs/11-brain.md)
- [12 · Điều hướng tri thức](docs/12-router.md)
- [13 · Chuyển tài liệu thành tri thức](docs/13-knowledge.md)
- [14 · Học hỏi có chọn lọc](docs/14-learning.md)
- [15 · Khung kỹ năng Senior QA](docs/15-skills.md)
- [16 · Bộ nhớ và cache](docs/16-memory.md)
- [17 · Máy tính ảo chạy nền](docs/17-vm.md)
- [18 · Bảo mật và cô lập](docs/18-security.md)
- [19 · Giao diện và luồng thao tác](docs/19-ux.md)
- [20 · Quy chuẩn lập trình Rust](docs/20-rust.md)
- [21 · Build, triển khai và khôi phục](docs/21-devops.md)
- [22 · Thiết kế hiệu năng và benchmark](docs/22-performance.md)
- [23 · Ma trận truy xuất](docs/23-traceability.md)

Tệp kỹ thuật đi kèm gồm [DDL SQLite](contracts/schema.sql) và [OpenAPI JSON](contracts/openapi.json). Các hợp đồng mô tả thiết kế đích. Chưa có API đang chạy.

## Quy tắc bảo mật

Không đưa tên hay mã nhận diện dự án khác vào tài liệu, backlog, mã nguồn, dữ liệu mẫu, kiểm thử, lịch sử Git hoặc bản phát hành. Chỉ dùng mã giả như `DEMO_A` và `DEMO_B`. Kiểm tra cả tên tệp và nội dung trước khi chia sẻ.

## Thử luồng đầu tiên

Chạy từ thư mục gốc với Python 3.9+ và Rust stable có Cargo. Mã Rust chỉ dùng thư viện chuẩn.

```sh
python3 tools/check.py
cargo test --offline
cargo run --offline -- DEMO_A r1 "kiểm thử đăng nhập"
cargo run --offline -- DEMO_B r1 login
cargo run --offline -- DEMO_A r2 login
```

Lệnh đầu kiểm tra hồ sơ và dữ liệu. Với DEMO_A r1, CLI dự kiến trả về quy tắc và kỹ năng liên quan đến Login kèm nguồn. DEMO_B r1 có quy tắc riêng. DEMO_A r2 phải trả về BLOCKED vì thiếu quy tắc đã duyệt. Mã thoát 0 là tìm được ngữ cảnh, 2 là thiếu ngữ cảnh, 1 là lỗi đầu vào hoặc dữ liệu. Đây chưa phải kết quả PASS của ứng dụng.

CLI đọc [dữ liệu mẫu](examples/knowledge.tsv) khi biên dịch. Thay đổi dữ liệu cần biên dịch lại. Đối số dự án chỉ là bộ lọc cho demo, chưa có xác thực. [Kiểm thử CLI](tests/router.rs) và [CI](.github/workflows/check.yml) mô tả cách kiểm tra khi có Rust.

## Bắt đầu phát triển

Chọn E01 → E02 → E03 để hoàn tất luồng truy xuất có phân quyền trước khi cấp khả năng thao tác. Dùng ID từ backlog trong nhánh, PR và biên bản nghiệm thu. Khi thay đổi hành vi, cập nhật đồng thời yêu cầu, hợp đồng, ca kiểm thử và story. Không đưa tài liệu khách hàng, bí mật, ảnh màn hình thật hay ổ đĩa VM vào Git.
