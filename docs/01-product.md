# 01 · Định nghĩa sản phẩm

**Chủ đề thử nghiệm** là Login của DEMO_A. Ví dụ DEMO_B dùng để kiểm tra khả năng tách dự án. Tất cả quy tắc, phiên bản và mã tài liệu mẫu đều giả định. Các quyết định trong hồ sơ đang chờ nhóm triển khai xác nhận.

## Vấn đề và giá trị

Khi một thay đổi ảnh hưởng đăng nhập, QA mất thời gian xác định đặc tả nào còn hiệu lực, lỗi nào có thể tái phát và cần chạy lại những gì. Sau khi tìm được câu trả lời, QA cần một môi trường thực thi riêng để tiếp tục sử dụng desktop cá nhân.

**Kết quả mong muốn** là một báo cáo cho từng yêu cầu, nối được từ nguồn nghiệp vụ đến bước kiểm thử, kết quả, bằng chứng và bài học được duyệt. QA có thể giải thích tại sao hệ thống chọn một ca kiểm thử hoặc dừng vì thiếu thông tin.

| Vai trò | Công việc chính | Quyết định |
|---|---|---|
| QA | Chọn dự án, giao nhiệm vụ, xem nguồn, chạy hoặc dừng test | Phạm vi chạy trong môi trường được cấp |
| QA Lead | Chọn kỹ năng, đánh giá chất lượng, duyệt bài học | Phiên bản kỹ năng và bộ đánh giá |
| BA hoặc PO | Giải quyết mâu thuẫn đặc tả | Quy tắc nghiệp vụ và kết quả mong đợi |
| Quản trị | Cấp quyền, cấu hình VM và giới hạn tài nguyên | Môi trường, vòng đời dữ liệu, thu hồi quyền |

## Hành trình nghiệm thu

1. QA chọn DEMO_A, release r1, yêu cầu kiểm thử đăng nhập. Giao diện hiển thị project, release, mục tiêu, nguồn đã chọn và lý do chọn.
2. QA hỏi tiếp “còn tài khoản bị khóa?”. Hệ thống giữ ngữ cảnh DEMO_A, đọc các quan hệ trạng thái tài khoản và liệt kê câu hỏi thiếu căn cứ.
3. QA Lead xem đề xuất ca kiểm thử. Chỉ ca có điều kiện, dữ liệu thử và kết quả mong đợi đã xác minh mới được gửi sang máy ảo.
4. QA chạy trong nền, tiếp tục gõ trong ứng dụng cá nhân, mở màn hình giám sát nếu cần. Dừng tác vụ phải giải phóng worker.
5. QA xem kết quả theo từng bước. Phản hồi của QA tạo một đề xuất cải thiện có thể kiểm chứng và hoàn tác.

## Mốc giao hàng đề xuất

| Mốc | Phạm vi | Điều kiện chuyển mốc |
|---|---|---|
| M0 · Tra cứu | E01–E03 | Hai dự án có Login trùng tên được tách đúng, nguồn và lý do có thể kiểm tra |
| M1 · Thiết kế | E04–E05 | Một kế hoạch có truy xuất nguồn, phát hiện thiếu hoặc xung đột và giữ nguyên expected result |
| M2 · MVP | E06–E08 | Chạy được kịch bản mẫu trong VM Linux nền, có bằng chứng, dừng và thu hồi tài nguyên |
| M3 · Phát triển | E09–E10 | Duyệt và hoàn tác kỹ năng, kiểm chứng từng cấu hình nền tảng và tối ưu truy xuất |

Đích M2 dự kiến là macOS Apple Silicon với Linux ARM64. Cần xác nhận phần cứng trước khi chọn ảnh. Windows, Linux host, guest bổ sung, worker từ xa và dashboard nâng cao là lộ trình mở rộng. Chưa cam kết hỗ trợ mọi tổ hợp hệ điều hành. Tự lên lịch công việc hằng ngày, gửi bug ra ngoài, chạy production và tự huấn luyện mô hình nằm ngoài MVP.

## Quyết định cần chốt trước pilot

| Vấn đề | Người chốt | Mặc định trong khi chờ |
|---|---|---|
| Nguồn chuẩn và release DEMO_A | PO | Chỉ dùng fixture |
| Quyền xử lý tài liệu, thời hạn lưu ảnh và log | Quản trị dự án | Chỉ dữ liệu giả, xóa ảnh tạm sau phiên |
| Có gửi dữ liệu tới AI bên ngoài hay không | Chủ dữ liệu | Tắt, dùng luật cục bộ |
| Ngân sách CPU, RAM, dung lượng và thời gian | Vận hành | Một worker, đo trước khi tăng |
| Ai duyệt skill dùng chung | QA Lead từng dự án | Giữ cục bộ, không tự chia sẻ |

Chưa ước lượng lịch hay nhân lực khi chưa có số liệu từ pilot. Đo thời gian từ yêu cầu đến kế hoạch được QA chấp nhận, số lần QA phải sửa và tỷ lệ lỗi đã biết được phát hiện. So sánh trên cùng bộ tình huống với quy trình thủ công.

Xem thêm [06 · Yêu cầu nghiệp vụ (BRD)](06-brd.md).
