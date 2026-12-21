# 18 · Bảo mật và cô lập

## Ma trận quyền mặc định đề xuất

| Thao tác | QA | QA Lead | PO | Quản trị |
|---|---|---|---|---|
| Xem nguồn trong phạm vi | Có | Có | Có | Cần quyền đọc riêng |
| Tạo plan và chạy test | Có | Có | Không | Không |
| Duyệt plan và skill | Không | Có | Không | Không |
| Xác nhận quy tắc nghiệp vụ | Không | Không | Có | Không |
| Quản lý quyền, VM, hạn lưu | Không | Không | Không | Có |
| Hủy tác vụ | Của mình | Trong phạm vi | Không | Khẩn cấp có nhật ký |

Cần quyền artifact riêng để xem ảnh hoặc live preview. Không cho tác giả tự duyệt bài học. Mọi quyết định dựa trên quyền còn hiệu lực ở server. Tên dự án trong lời nhắc không cấp quyền.

## Rủi ro và biện pháp

| Rủi ro | Kiểm soát | Bằng chứng kiểm tra |
|---|---|---|
| Lẫn dữ liệu qua cache | Lọc trước tìm kiếm, phân vùng theo revision | AT-01 sau khi hâm nóng cache |
| Lệnh nhúng trong tài liệu | Tách chỉ dẫn hệ thống với văn bản nguồn, action có schema | AT-02 không cấp worker |
| Rò bí mật qua ảnh | Che vùng nhạy cảm trong RAM, bỏ ảnh nếu không chắc | AT-11 với chuỗi mồi |
| Mất quyền khi đang chạy | Thu hồi lease, ngừng bước tiếp, kiểm quyền khi resume | Nhật ký từ chối không chứa dữ liệu nguồn |
| Lộ dữ liệu qua phát hành | Danh sách file cố định, fixture giả, so sánh nội dung ZIP | Biên bản kiểm tra trước chia sẻ |
| Model nhận dữ liệu ngoài phạm vi | Tắt model ngoài mặc định, lọc và yêu cầu phê duyệt nguồn dữ liệu | Kiểm thử với adapter giả không có quyền mạng |

## Quản lý dữ liệu

Tách public fixture, tài liệu nội bộ, bằng chứng nhạy cảm và bí mật. Bí mật chỉ tham chiếu bằng ID, cấp theo run và thu hồi sau phiên. Không đưa tên dự án thật vào ví dụ, nhánh, nhật ký công khai hoặc bundle. Hạn lưu cấu hình theo workspace, chưa có chính sách thì chỉ chạy fixture. Mã hóa bản lưu theo chính sách của chủ dữ liệu và giới hạn người khôi phục.

Khi phát hiện rò rỉ, khóa tải và chia sẻ, thu hồi quyền liên quan, bảo toàn log đã lọc, báo quản trị và rà soát phạm vi. Chỉ mở lại sau khi xử lý nguyên nhân, kiểm tra AT-01 và AT-11 và có xác nhận của người phụ trách.
