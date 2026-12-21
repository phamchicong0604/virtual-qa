# 16 · Bộ nhớ và cache

| Vùng | Khóa | Hết hiệu lực | Cách phục hồi |
|---|---|---|---|
| Ngữ cảnh hội thoại | actor, project, session | Đăng xuất, đổi dự án, hết phiên | Chọn lại phạm vi |
| Bộ nhớ làm việc | run_id, step_id, lease | Kết thúc hoặc mất lease | Đọc checkpoint và quan sát lại |
| Cache truy xuất | Phạm vi và revision | Thu hồi quyền, đổi nguồn, đổi skill | Tính lại từ kho chuẩn |
| Vị trí giao diện | VM, cửa sổ, kích thước, frame | Đổi bố cục hoặc mất ảnh | Định vị lại trước click |
| Tri thức dài hạn | project, node, version | Ngừng hiệu lực hoặc chính sách lưu | Đọc bản lịch sử nếu được phép |
| Bằng chứng | project, run, artifact | expires_at | Ghi rõ đã hết hạn, không tạo lại ảnh giả |

## Đọc và ghi nhất quán

Xác thực trước khi dùng cache. Khóa truy vấn gồm project, release, actor, revision quyền, revision kiến thức, skill, intent và hash truy vấn đã chuẩn hóa. Tính cả ngữ cảnh đã phân giải cho câu hỏi tiếp nối. Kiểm tra lại revision trước khi trả kết quả nếu có cập nhật đồng thời. Khi không xác định được quyền, từ chối cả cache nóng.

Mặc định pilot dùng cache trong RAM theo giới hạn byte, loại mục ít dùng nhất khi đầy. Không ghi prompt thô, bí mật, ảnh chưa che hoặc nội dung clipboard. Không giữ kết quả thiếu nguồn sau khi phát hành revision mới. Bộ nhớ tạm không quyết định trạng thái giao dịch.

## Kiểm thử

Hâm nóng cache bằng DEMO_A r1. Chuyển DEMO_B r1 với cùng query, đổi sang r2 rồi thu hồi quyền. Từng lần đọc phải xác minh phạm vi. Tắt giữa bước Submit, khôi phục checkpoint và xác nhận không phát lại. Đo hit rate và byte theo workspace, không đưa query thô vào nhãn metric.
