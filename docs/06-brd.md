# 06 · Yêu cầu nghiệp vụ (BRD)

## Từ yêu cầu đến quyết định

QA nhận một thay đổi, cần biết phạm vi ảnh hưởng, căn cứ để đánh giá và phần còn chưa rõ. Sản phẩm phải cho phép người khác kiểm tra lại cùng một quyết định sau khi tài liệu đã đổi phiên bản.

| Nhu cầu | Người chịu trách nhiệm | Đầu ra để bàn giao | Cách nghiệm thu |
|---|---|---|---|
| BR-01 · Tiếp nhận dự án | Quản trị và PO | Workspace, bản phát hành và nguồn được duyệt | AT-01 đến AT-03 |
| BR-02 · Đánh giá tác động | QA | Danh sách rủi ro, nguồn, câu hỏi | AT-04, AT-05 |
| BR-03 · Chuẩn hóa thiết kế ca | QA Lead | Plan có phiên bản và checklist | AT-06, AT-07 |
| BR-04 · Kiểm thử độc lập | QA và vận hành | Kết quả từng ca, ảnh đã lọc, lịch sử chạy | AT-08 đến AT-11, AT-15, AT-16 |
| BR-05 · Cải tiến có kiểm soát | QA Lead | Bài học được kiểm chứng và có thể hoàn tác | AT-12 |
| BR-06 · Mở rộng có bằng chứng | Vận hành | Ma trận máy và báo cáo tốc độ | AT-13, AT-14 |

## Ví dụ quyết định nghiệp vụ

QA yêu cầu kiểm thử đăng nhập trên DEMO_A r1. Nguồn fixture-a#1 mô tả thông báo khi sai mật khẩu. Hệ thống được phép lập ca đối chiếu thông báo này. Nếu QA hỏi tài khoản có bị khóa sau nhiều lần thử, dữ liệu mẫu không có quy định. Tạo câu hỏi cho PO về số lần, thời gian và cách mở khóa. Không chạy thử hàng loạt để suy ra chính sách.

Nếu PO thay quy tắc cho r2, các ca đang chờ của r2 phải được đánh giá lại. Báo cáo r1 giữ nguyên căn cứ ban đầu. QA Lead quyết định phạm vi chạy lại và ký duyệt plan mới. Quản trị cấp môi trường, không thay PO quyết định nghiệp vụ.

## Kết quả pilot

Ghi thời gian từ lúc nhận yêu cầu đến lúc QA Lead chấp nhận plan, số ca phải sửa và số kết luận thiếu nguồn. So sánh cùng bộ nhiệm vụ và mức kinh nghiệm của người tham gia. Dừng pilot nếu lộ dữ liệu hoặc tác động tới input của host. PO quyết định triển khai tiếp sau khi xem số liệu và các điểm còn bị chặn.
