# 07 · Thiết kế tổng thể (HLD)

[Kiến trúc](03-architecture.md) ghi các quyết định. Tài liệu này xác định thành phần triển khai và cách xử lý khi chúng hỏng.

```mermaid
flowchart LR
  User[QA] --> UI[CLI hoặc giao diện]
  UI --> API[Điều phối Rust]
  API --> ACL[Kiểm tra quyền]
  API --> DB[(Kho riêng theo dự án)]
  API --> Index[Chỉ mục theo revision]
  API --> Model[Adapter AI tùy chọn]
  API --> Queue[(Hàng đợi bền vững)]
  Queue --> Worker[Worker tách tiến trình]
  Worker --> VM[Guest thử nghiệm]
  Worker --> Filter[Lọc bằng chứng]
  Filter --> DB
```

## Ranh giới triển khai

| Vùng | Dữ liệu có thể đọc | Khi lỗi |
|---|---|---|
| Giao diện | Context và báo cáo đã lọc theo vai trò | Kết nối lại bằng run_id, không tự gửi lệnh chạy lần hai |
| Điều phối | Kho dự án đã xác thực, kế hoạch và quyền | Khôi phục hàng đợi từ kho, đối soát lease trước cấp lại |
| Chỉ mục | Bản đã duyệt theo revision | Khi chỉ mục cũ, dùng truy vấn có phạm vi hoặc báo chưa sẵn sàng |
| Bộ suy luận | Gói kiến thức tối thiểu đã lọc | Chuyển sang kỹ năng có luật khi đủ nguồn hoặc ghi BLOCKED |
| Worker | Một plan, một VM, bí mật ngắn hạn | Khi mất heartbeat thì thu hồi lease và cách ly VM |
| Guest | Dữ liệu thử và đích trong danh sách cho phép | Hủy lớp ghi tạm khi kết thúc |

## Đường đi của nhiệm vụ

Tra cứu đồng bộ kết thúc khi trả ContextBundle. Lập kế hoạch chốt revision riêng. Lệnh chạy bất đồng bộ trả run_id sau khi giao dịch thêm hàng đợi đã commit. Worker nhận lease gồm run_id, thế hệ và thời hạn. Điều phối từ chối sự kiện thế hệ cũ. Không cấp worker thứ hai khi chưa chắc worker cũ ngừng điều khiển VM.

M0 và M1 chạy local, tắt mạng tới model mặc định. M2 thêm một tiến trình worker trên host và guest riêng. M3 chỉ cân nhắc worker từ xa sau khi kiểm tra xác thực hai chiều, mất kết nối và cách ly dữ liệu. Hỗ trợ hệ điều hành dựa trên AT-13.
