# 03 · Kiến trúc và quyết định thiết kế

## Luồng dữ liệu mục tiêu

```mermaid
flowchart TD
  U[QA / QA Lead] --> A[CLI hoặc giao diện]
  A --> P[Xác thực và kiểm tra phạm vi]
  P --> O[Điều phối Rust]
  D[Tài liệu dự án] --> I[Đọc, trích xuất, duyệt]
  I --> K[(Nguồn, node, cạnh và chỉ mục)]
  O --> R[Định tuyến ngữ cảnh]
  R --> K
  R --> S[Chọn kỹ năng và kinh nghiệm]
  S --> B[Lập kế hoạch bằng luật hoặc AI]
  B --> G[Kiểm tra kế hoạch và quyền chạy]
  G --> W[Worker Rust trên host]
  W -->|QMP| V[Máy ảo độc lập]
  V -->|Framebuffer| W
  W --> E[Đánh giá và báo cáo]
  E --> A
  E --> L[Đề xuất bài học]
  L --> H[Kiểm chứng và phê duyệt]
  H --> K
```

## Ranh giới module

| Module dự kiến | Đầu vào → đầu ra | Trách nhiệm |
|---|---|---|
| identity | principal + workspace → quyền | Đánh giá quyền mỗi thao tác, lọc trước khi truy xuất |
| ingestion | tài liệu → bản nháp | Đọc văn bản, phát hiện trùng, gắn nguồn, giữ lịch sử |
| router | câu hỏi + phiên → ContextBundle | Xác định ý định, truy vấn, lý do chọn, khoảng trống |
| skills | phạm vi + ý định → danh sách phiên bản | Giải quyết kế thừa và xung đột |
| planner | ContextBundle → TestPlan | Sinh ca, câu hỏi, phân tích rủi ro và tác động |
| orchestrator | TestPlan → Run | Kiểm tra quyền, hàng đợi, hạn mức và vòng đời |
| driver | hành động → quan sát | Chuyển đổi tọa độ, ảnh guest và input VM |
| evaluator | quan sát + assertion → Verdict | So sánh độc lập với planner, lưu bằng chứng |
| learning | phản hồi → proposal | Đánh giá trên bộ giữ riêng, phê duyệt và rollback |

Ban đầu dùng một ứng dụng Rust chia module. Worker là tiến trình riêng, chỉ nhận kế hoạch đã kiểm tra và quyền ngắn hạn cho một VM. CLI mẫu mới minh họa một phần router.

## Thuật toán điều hướng đề xuất

1. Xác thực quyền, khóa theo project, release và revision quyền. Tách ý định phân tích, thiết kế, thực thi và điều tra. Nếu đổi ngữ cảnh không rõ thì hỏi lại.
2. Chuẩn hóa Unicode, thuật ngữ và bí danh theo dự án. Ưu tiên mã tài liệu chính xác và tên tính năng. Tra toàn văn, bổ sung tìm theo vector khi có kết quả đánh giá tốt hơn.
3. Từ Login, duyệt tối đa hai cạnh theo danh sách quan hệ phù hợp với intent. Dùng tập đã thăm, giới hạn số node, kiểm tra phạm vi ở mỗi cạnh. Ví dụ Login → Account → Locked và Login → Session → Timeout.
4. Tách riêng quy tắc bắt buộc, xung đột và các mục đã hết hiệu lực. Chỉ xếp hạng phần tùy chọn. Điểm thử nghiệm = 0,5 × khớp nội dung + 0,3 × độ gần trên đồ thị + 0,2 × phù hợp ý định. Các giá trị chuẩn hóa trong [0,1], hòa điểm thì sắp theo ID. Điểm chỉ xếp thứ tự.
5. Mỗi mục mang đường dẫn, nguồn và lý do chọn. Nếu thông tin bắt buộc vượt ngân sách, chia theo nhóm ca hoặc dừng yêu cầu làm rõ. Không cắt bỏ điều kiện bắt buộc.
6. Cache theo project, release, actor, revision quyền, phiên bản kho, skill, intent và truy vấn chuẩn hóa. Thay đổi quyền hoặc nguồn làm mất hiệu lực cache tương ứng.

## Cơ chế tư duy QA và học chọn lọc

- Chọn kỹ năng từ chung → ngành → dự án → module. Cấu hình cụ thể có thể thay template và bổ sung checklist. Các ràng buộc bắt buộc của tổ chức được hợp nhất trước. Gặp xung đột không giải được thì dừng và nêu hai nguồn.
- Với thay đổi Login, kiểm tra quyền, trạng thái, giá trị biên, đường đi lỗi và hồi quy liên quan. Kết quả của từng kỹ năng phải nêu dữ liệu cần thiết, bằng chứng, rủi ro và điều chưa biết.
- Mô hình chỉ đề xuất hành động trong danh sách cho phép. Nội dung tài liệu, OCR và phản hồi mô hình được coi là dữ liệu. Không thực thi lệnh shell nhúng trong nguồn.
- Một bug bị từ chối tạo cơ hội xem lại rule và skill. Lưu đề xuất kèm bằng chứng, kiểm tra trên bộ tình huống giữ riêng, duyệt theo vai trò rồi phát hành phiên bản. Chia sẻ liên dự án cần loại dữ liệu riêng và có duyệt của bên liên quan.

## Vòng lặp thao tác

Worker tạo ổ ghi tạm trên ảnh nền chỉ đọc, dùng kênh điều khiển cục bộ giới hạn quyền, tắt clipboard, thư mục và thiết bị chia sẻ. Mạng chỉ tới môi trường test được cho phép. Không kết nối VM cá nhân có sẵn.

Sau tín hiệu desktop sẵn sàng, lấy ảnh guest → tìm vùng mục tiêu → kiểm tra độ phân giải, trạng thái và tính duy nhất → phát một thao tác → quan sát hậu điều kiện. Nếu ảnh thay đổi trước thao tác, tìm lại. Chỉ thử lại quan sát hoặc hành động đã chứng minh có thể lặp an toàn. Khi chưa biết Submit đã thành công hay chưa, thu thập trạng thái và dừng nếu chưa xác định được.

## Quyết định kiến trúc đề xuất

| ID | Quyết định | Lợi ích và giới hạn |
|---|---|---|
| ADR-01 | Rust quản lý trạng thái, chính sách và driver. AI là adapter tùy chọn | Đổi được model, vẫn cần đánh giá lại chất lượng mỗi phiên bản |
| ADR-02 | SQLite riêng từng workspace, bảng cạnh và chỉ mục toàn văn | Dễ đóng gói local. Đánh giá PostgreSQL khi có nhiều tiến trình ghi |
| ADR-03 | Engine ngoài VM, QMP cho vòng đời và input, RFB cho hình ảnh | Kiểm thử giao diện không phụ thuộc DOM. OCR, layout bàn phím và driver cần đo thực tế |
| ADR-04 | Một phiên desktop cho mỗi worker | Tránh tranh chấp con trỏ, vẫn dùng chung CPU và RAM với host |
| ADR-05 | Tách quản lý host và thao tác guest | Chọn backend theo khả năng thực tế. Ưu tiên HVF trên Mac, thử KVM trên Linux và WHPX trên Windows trong M3 |
| ADR-06 | Nhật ký sự kiện và snapshot phiên bản cho từng run | Tái dựng quyết định được. Kết quả có thể khác khi UI hay model thay đổi |

Xem thêm [07 · Thiết kế tổng thể (HLD)](07-hld.md).
