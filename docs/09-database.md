# 09 · Thiết kế cơ sở dữ liệu

[DDL SQLite](../contracts/schema.sql) là bản mẫu cho các bảng cốt lõi của [hợp đồng dữ liệu](04-contracts.md). Mỗi workspace có file riêng. Truyền project_id cho mọi truy vấn, bật foreign_keys trên từng kết nối. Registry ánh xạ ID sang file đã đăng ký, không dùng chuỗi do người dùng nhập làm đường dẫn.

```mermaid
erDiagram
  PROJECT ||--o{ MEMBERSHIP : grants
  PROJECT ||--o{ DOCUMENT : owns
  DOCUMENT ||--o{ NODE : supports
  NODE ||--o{ EDGE : source
  NODE ||--o{ EDGE : target
  PROJECT ||--o{ SKILL : pins
  PROJECT ||--o{ PROPOSAL : reviews
  PROJECT ||--o{ PLAN : defines
  PLAN ||--o{ RUN : executes
  RUN ||--o{ EVENT : records
  RUN ||--o{ ARTIFACT : produces
```

## Đường truy vấn và ghi

- Node tra theo project, release, status và kind. Khóa chính cạnh phục vụ duyệt xuôi, chỉ mục đích phục vụ phân tích ảnh hưởng ngược. Không phân trang trước khi lọc quyền.
- Mỗi tài liệu có version và digest. Nếu nội dung giữ nguyên, dùng lại bản gốc và ghi liên kết áp dụng theo release. Mỗi node tham chiếu đúng phiên bản nguồn. Kỹ năng chung được ghim thành bản sao có phiên bản trong từng workspace.
- Trong giao dịch phát hành, so sánh revision, chuyển trạng thái bản cũ, kích hoạt bản mới, tăng revision. Chỉ đọc cache trùng revision đã commit. Các ràng buộc về thẩm quyền, xung đột ngữ nghĩa và trạng thái do tầng dịch vụ thực thi.
- Gửi run trong một giao dịch với request_key và payload_hash. Khi vi phạm unique, so hash để trả run cũ hoặc 409. Sequence sự kiện chỉ tăng theo run. Tệp artifact ở ngoài SQLite, chỉ lưu đường dẫn tương đối đã chuẩn hóa và digest.
- Bản DDL dùng TEXT cho nội dung JSON. Dịch vụ kiểm schema trước ghi. Các bảng chỉ mục vector, phiên trò chuyện và lease phân tán nằm ngoài mẫu này.

## Migration

Ghi user_version sau khi migration thành công. Trước nâng cấp, sao lưu nhất quán bằng SQLite backup, thử trên bản sao, chạy integrity_check và foreign_key_check. Lỗi thì dừng ghi, khôi phục binary và bản sao cùng phiên bản, dựng lại chỉ mục, kiểm tra AT-01 và AT-16.
