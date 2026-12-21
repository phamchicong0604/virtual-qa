# 02 · Đặc tả yêu cầu hệ thống

Các mã FR và NFR là tiêu chí thiết kế. [Backlog](../BACKLOG.md) nối từng yêu cầu với công việc và [bài kiểm tra](05-quality-ops.md). Tất cả mục tiêu đo lường bên dưới cần được xác nhận qua pilot.

## Yêu cầu chức năng

| ID | Hành vi bắt buộc |
|---|---|
| FR-01 | Xác định người dùng, workspace, release và quyền trước khi tìm kiếm, chạy, tải bằng chứng hoặc duyệt thay đổi. Từ chối mặc định khi thiếu quyền. |
| FR-02 | Nhập tài liệu, giữ bản gốc, mã băm, phiên bản, vị trí trích dẫn. Trích xuất quy tắc, thuật ngữ và workflow thành bản nháp có nguồn. |
| FR-03 | Phân biệt đặc tả đã duyệt, quan sát thực tế, giả thuyết và lịch sử. Khi hai nguồn có hiệu lực mâu thuẫn, chặn riêng kết luận bị ảnh hưởng và tạo câu hỏi. |
| FR-04 | Nhận diện project, release, feature, intent và tham chiếu thời gian. Giữ ngữ cảnh hội thoại khi rõ nghĩa, hỏi lại khi có nhiều cách hiểu. |
| FR-05 | Tìm theo mã, từ đồng nghĩa, nội dung và quan hệ có hướng. Trả về lý do, nguồn và phiên bản. Luôn đưa quy tắc bắt buộc vào trước khi giới hạn độ dài. |
| FR-06 | Chọn kỹ năng QA theo tầng chung, ngành, dự án, module. Ghi lại phiên bản và lý do chọn, cho phép cấu hình riêng. |
| FR-07 | Lập kế hoạch gồm rủi ro, tiền điều kiện, test data, hành động, expected result và nguồn. Kiểm tra trùng lặp, chặn ca chưa có căn cứ. |
| FR-08 | Tạo, khởi động, theo dõi, dừng và phục hồi máy ảo từ ảnh sạch. Phân biệt VM đang chạy với desktop sẵn sàng. |
| FR-09 | Quan sát framebuffer của guest, tìm chữ hoặc hình, ánh xạ tọa độ rồi gửi chuột, phím vào guest. Dừng nếu mục tiêu mơ hồ. |
| FR-10 | Chạy kế hoạch đã duyệt, cho phép theo dõi, tạm dừng, tiếp tục và hủy. Giới hạn thời gian, số bước và lần thử lại. |
| FR-11 | Đối chiếu biểu hiện quan sát được với expected result cố định. Báo cáo kết quả, thời lượng, phiên bản và bằng chứng đã che dữ liệu. |
| FR-12 | Từ feedback tạo bài học có phạm vi, nguồn, đánh giá so sánh, người duyệt và khả năng quay lui. |
| FR-13 | Công bố khả năng theo tổ hợp host, guest, CPU và driver sau khi thử thực tế. Từ chối cấu hình chưa hỗ trợ trước khi khởi động. |

## Yêu cầu phi chức năng

| ID | Mục tiêu nghiệm thu đề xuất |
|---|---|
| NFR-01 | Không trả về bất kỳ node, trích đoạn, cache hoặc artifact thuộc dự án không được cấp quyền. Thu hồi quyền có hiệu lực với yêu cầu kế tiếp. |
| NFR-02 | Tra cứu local p95 ≤ 250 ms trên 10.000 node, 200 truy vấn đã làm nóng cache, loại thời gian sinh embedding và gọi AI. Báo riêng kết quả cache lạnh và cấu hình máy. |
| NFR-03 | Không phát input lên host, không đọc desktop, đổi focus, clipboard hoặc profile cá nhân. Một VM mặc định. Ghi CPU, RAM, I/O và độ trễ tác vụ host khi có và không có VM. |
| NFR-04 | Toàn bộ kết luận PASS hoặc FAIL có expected result, nguồn áp dụng và bằng chứng. Không có bí mật thô trong log, cache học tập hay báo cáo. |
| NFR-05 | Sau yêu cầu hủy, ngừng cấp bước mới ngay, thu hồi worker trong 30 giây ở pilot hoặc cách ly và phát cảnh báo. Không phát lại Submit khi chưa biết kết quả. |
| NFR-06 | Mỗi lần chạy ghim phiên bản plan, tài liệu, skill, model nếu dùng và ảnh VM. Mọi thay đổi ảnh hưởng quyết định đều có nhật ký và phiên bản trước. |

## Quy tắc nghiệp vụ của Virtual QA

- Thiếu release có thể dùng release đã chọn trong phiên nếu người dùng nhìn thấy giá trị đó. “Hôm qua” phải đổi thành khoảng ngày theo múi giờ workspace, ghi rõ nguồn thay đổi đã kiểm tra. Thiếu lịch sử thì thông báo giới hạn.
- Không suy ra quy tắc từ việc ứng dụng chạy thành công. Bug từng gặp chỉ gợi ý vùng rủi ro. Chỉ nguồn đã duyệt đúng hiệu lực được dùng để phán định.
- Khi đổi dự án, xóa dữ liệu tạm của ngữ cảnh cũ. So sánh liên dự án đòi hỏi quyền ở cả hai và truy vấn tách biệt.
- Phân tích được phép trả về kế hoạch một phần, kèm danh sách điểm bị chặn. Lệnh phân tích không tự chuyển thành lệnh chạy.
- Với yêu cầu kiểm tra đăng nhập bị từ chối, PASS đòi hỏi quan sát đủ các dấu hiệu đã quy định. Lỗi hạ tầng hoặc OCR không rõ không chứng minh ứng dụng sai.

Xem thêm [23 · Ma trận truy xuất](23-traceability.md).
