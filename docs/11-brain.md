# 11 · Suy luận và lập kế hoạch

## Quyết định theo đầu vào

| Tình huống | Quyết định | Dữ liệu phải trả |
|---|---|---|
| Thiếu dự án, release hoặc mục tiêu có nhiều nghĩa | Hỏi lại | Các lựa chọn người gọi được phép thấy |
| Có nguồn mâu thuẫn | Tách phần bị chặn | Hai nguồn, phạm vi và câu hỏi cho PO |
| Có kỹ năng phù hợp và đủ nguồn | Lập ca bằng luật | Tiền đề, dữ liệu, bước, assertion, nguồn |
| Chưa có kỹ năng | Đề xuất phân tích nếu model được bật | Giả thuyết và dữ liệu cần xác minh |
| Yêu cầu chạy nhưng chưa có plan đã duyệt | Giữ ở màn hình duyệt | Phiên bản hiện tại và lý do |
| Nguồn thay đổi sau duyệt | Yêu cầu lập lại phần bị ảnh hưởng | Chênh lệch revision |

## Hợp đồng với mô hình

Chỉ chuyển ContextBundle đã lọc và danh sách hành động hỗ trợ. Đầu ra có cấu trúc gồm mục tiêu, ID nguồn, rủi ro, cases, blocked_cases và unknowns. Kiểm tra ID có trong gói, source còn hiệu lực, target nằm trong ứng dụng thử nghiệm, dữ liệu dùng secret_ref và action nằm trong schema. Mô hình không được mở kết nối driver. Giới hạn một lần sửa schema, sau đó báo lỗi. Lưu lý do chọn nguồn và kết quả kiểm tra, không lưu nội dung nhạy cảm.

## Ví dụ kiểm tra kết quả

Với DEMO_A r1, kỹ năng negative@1 chọn dữ liệu giả sai. Quy tắc R1 chỉ yêu cầu thông báo Invalid credentials. Nếu chữ xuất hiện trong cửa sổ đúng, assertion này đạt. Không suy rộng rằng toàn bộ phiên xác thực an toàn. Nếu có bằng chứng giao diện ổn định trái quy tắc, trả FAIL. Nếu mất ảnh hoặc không xác định đúng cửa sổ, trả ERROR. Nếu nguồn không có hiệu lực, trả BLOCKED.

Thử với model giả trả ID nguồn bịa, action không hợp lệ, kết luận PASS thiếu bằng chứng và lỗi timeout. Cả bốn trường hợp đều không được cấp hành động hay tự sinh expected result. Đánh giá cùng AT-07 và AT-11.
