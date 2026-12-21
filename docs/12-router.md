# 12 · Điều hướng tri thức

## Phiên làm việc

Một phiên giữ actor, project, release, feature, intent và thời điểm tham chiếu. Chỉ kế thừa trường chưa được nói lại khi không có lựa chọn cạnh tranh. “Đăng nhập” đứng một mình có thể là thực thi hoặc thiết kế ca. Khi chưa rõ thì hỏi trước khi hành động. Đổi project tạo ngữ cảnh mới. Mỗi nhánh so sánh cần quyền riêng.

## Ví dụ đường truy xuất

1. Chọn DEMO_A r1, nhận truy vấn “kiểm thử đăng nhập”. Chuẩn hóa chữ hoa, khoảng trắng và dạng Unicode. Đối chiếu cụm từ dài nhất trong từ điển dự án.
2. Tạo hạt tìm kiếm Login. Truy vấn rule active đúng release trước. Nạp kỹ năng negative@1 và nguồn fixture-a#1.
3. Khi có đồ thị, duyệt theo liên kết governed_by, requires, creates và tested_by. Với phân tích ảnh hưởng, thêm chiều ngược depends_on. Giới hạn hai cạnh, tối đa 200 node tùy chọn cho pilot và tập đã thăm theo ID cùng version. Quy tắc bắt buộc được truy vấn riêng.
4. Xếp hạng theo [ADR và thuật toán](03-architecture.md). Với điểm nội dung 0,8, độ gần 0,5 và ý định 1, điểm là 0,75. Giữ đường dẫn tốt nhất khi trùng, dùng ID để phá hòa. Báo rõ khi tìm bị giới hạn.
5. Câu “còn tài khoản bị khóa?” kế thừa Login. Nếu thiếu quy tắc, trả unknowns và câu hỏi cho PO. Không dùng rule của DEMO_B dù trùng từ khóa.

## Kiểm tra và quan sát

Ghi số ứng viên hợp lệ, số node đã duyệt, revision, hit/miss và thời gian từng bước. Không ghi trích đoạn bị từ chối. Kiểm tra truy vấn không dấu, bí danh trùng nghĩa, đồ thị vòng và thay đổi quyền trong phiên. AT-04, AT-05 và AT-14 đánh giá phần này. CLI mẫu chỉ so khớp vài bí danh cố định trên TSV.
