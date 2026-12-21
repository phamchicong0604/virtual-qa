# 14 · Học hỏi có chọn lọc

## Quyền cập nhật theo loại tín hiệu

| Tín hiệu | Được tự lưu | Cần quyết định |
|---|---|---|
| Thời gian phản hồi | Thống kê tổng hợp trong dự án | Thay ngưỡng kiểm thử cần QA Lead |
| QA sửa một ca | Diff đã lọc và căn cứ | QA Lead duyệt thay đổi kỹ năng |
| Ứng dụng khác đặc tả | Bằng chứng và nghi vấn | PO xác nhận rule, QA đánh giá bug |
| Hình ảnh đổi vị trí | Cache theo phiên sau khi xác minh | Thay selector lâu dài qua proposal |
| AI đề xuất quy tắc | Giả thuyết | PO kiểm chứng nguồn và hiệu lực |

## Vòng đời của bài học

Draft → evaluated → approved → published. Có thể reject kèm lý do. Mỗi proposal lưu tác giả, phiên bản nền, phạm vi, nội dung trước và sau, tập bằng chứng, chỉ số so sánh và người duyệt. Từ chối tác giả tự duyệt. Khóa revision khi phát hành. Hai đề xuất cùng sửa một skill phải đánh giá lại bản đến sau.

Ví dụ QA thường bổ sung ca ngày cuối tháng. Tạo đề xuất thêm kỹ thuật chọn dữ liệu ngày biên vào skill ngày tháng. Không sao chép quy tắc nghiệp vụ hay dữ liệu người dùng sang skill chung.

## Điều kiện phát hành

Chạy bản cũ và bản mới trên cùng tập ẩn. So số lỗi phát hiện, báo sai, ca thiếu kết luận, ca bắt buộc bị mất và chi phí. Chặn nếu mất ca bắt buộc, lộ dữ liệu hoặc tự làm yếu assertion. Người duyệt xem chênh lệch trước khi chấp nhận. Khi rollback, phát hành revision mới với nội dung bản ổn định, xóa cache phù hợp, giữ run lịch sử và đánh dấu plan bị tác động. AT-12 kiểm tra cả đường từ chối.

Dữ liệu hết hạn bị loại khỏi truy xuất. Không dùng phản hồi chưa xác minh để huấn luyện lại model. Đề xuất dùng chung phải được tổng quát hóa, rà soát nhận diện và duyệt riêng ở dự án nhận.
