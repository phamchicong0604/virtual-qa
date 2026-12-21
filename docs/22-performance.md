# 22 · Thiết kế hiệu năng và benchmark

## Kịch bản chuẩn cho AT-14

1. Dùng seed cố định 42 tạo 10.000 node gồm hai workspace, hai release, tên tính năng trùng, cạnh vòng, tài liệu hết hiệu lực và quy tắc bắt buộc. Lưu tập câu hỏi và nhãn nguồn đúng độc lập với thuật toán xếp hạng.
2. Tạo 200 truy vấn gồm 50 theo mã, 50 theo bí danh, 50 theo quan hệ, 50 thiếu căn cứ. Ghi CPU, RAM, OS, target, commit, kích thước chỉ mục, mức đồng thời và model nếu có.
3. Đo cache ứng dụng lạnh bằng cách xóa cache trước mỗi truy vấn. Báo rõ cache đĩa do OS quản lý. Chạy một vòng làm nóng rồi đo 200 truy vấn với cache nóng, tuần tự. Lặp ba lần, báo từng vòng.
4. Đo từ khi nhận truy vấn có phạm vi đến khi trả ContextBundle, tách thời gian embedding và model. Ghi thêm số liệu đầu cuối gồm cả hai. Sắp xếp tăng dần, p95 là phần tử thứ 190 trong 200 số. NFR-02 đặt mục tiêu p95 nóng ≤ 250 ms.

## Đánh giá chất lượng

| Chỉ số | Cách tính | Điều kiện |
|---|---|---|
| Độ bao phủ nguồn bắt buộc | Số nguồn bắt buộc tìm đúng / tổng số đã gắn nhãn | Không mất nguồn bắt buộc |
| Rò phạm vi | Số kết quả ngoài quyền | Bằng 0 kể cả cache nóng |
| Xử lý thiếu căn cứ | Số truy vấn bị chặn đúng / tổng truy vấn thiếu căn cứ | Báo riêng trường hợp trả lời sai |
| Chi phí | CPU, RAM cực đại, byte đọc và độ dài context | So sánh trên cùng phần cứng |

Không lấy trung bình các percentile để kết luận. So sánh phiên bản thêm vector với bản toàn văn bằng cùng fixture. Giữ phương án đơn giản nếu không tăng chất lượng hoặc vượt ngân sách.

## Ảnh hưởng lên host

AT-15 dùng hai lượt 30 phút trên cùng máy với cùng công việc giả. Lượt đầu tắt VM, lượt sau một worker. Lấy mẫu CPU, RAM và I/O mỗi 5 giây. Ghi độ trễ thao tác bằng ứng dụng thử, không ghi phím thật. Nếu có tranh chấp focus hoặc clipboard, dừng thử và ghi lỗi. Giới hạn tài nguyên cần vận hành xác nhận sau số đo. Chưa có số benchmark thực tế.
