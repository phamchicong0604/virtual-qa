# 13 · Chuyển tài liệu thành tri thức

## Hợp đồng nguồn

M0 nhận văn bản UTF-8 và Markdown. Các adapter cho PDF, bảng tính và tài liệu quét là phần mở rộng. Adapter phải trả doc_id, version, digest nội dung gốc, đoạn văn bản, vị trí và cảnh báo trích xuất. Giữ số trang hoặc tên sheet và vùng ô nếu định dạng hỗ trợ. Dữ liệu không đọc được chuyển sang hàng chờ xử lý.

## Quy trình nhập

| Bước | Biến đổi | Trường hợp dừng |
|---|---|---|
| Tiếp nhận | Xác thực, giới hạn kích thước, tạo digest | Không quyền, định dạng chưa hỗ trợ |
| Tách đoạn | Giữ tiêu đề, điều kiện, bảng và ngoại lệ cùng nguồn | Thiếu vị trí hoặc đoạn bị cắt mất nghĩa |
| Trích xuất | Nhận diện thực thể, điều kiện, kết quả, ngoại lệ | Đánh dấu unknown khi không có căn cứ |
| Liên kết | Tạo cạnh theo ID trong cùng workspace | Đích mơ hồ cần review |
| Đối chiếu | So cùng đối tượng, trường, điều kiện và khoảng hiệu lực | Hai kết quả khác nhau tạo conflict |
| Phát hành | Người được phân quyền duyệt, tăng revision và dựng chỉ mục | Từ chối nếu base revision cũ |

Giữ riêng nội dung nguồn và phần diễn giải. Ví dụ fixture-a#1 có thể tạo node R1 với điều kiện “sai mật khẩu” và kết quả “hiển thị Invalid credentials”. Không gắn giới hạn số lần thử khi tài liệu không đề cập.

## Thay đổi nguồn

Nhập lại cùng digest trả tham chiếu cũ. Nội dung mới với cùng doc_id và version bị từ chối. Bản mới chưa duyệt không thay thế bản đang dùng. Khi phát hành, duyệt ngược quan hệ tới plan, báo QA những ca cần review. Muốn gỡ tài liệu đang được tham chiếu, ngừng dùng cho kế hoạch mới và xử lý lưu trữ theo chính sách dự án. AT-02 và AT-03 kiểm tra khả năng tái hiện quyết định.
