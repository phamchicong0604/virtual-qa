# 05 · Chiến lược kiểm thử và vận hành

## Bộ nghiệm thu đề xuất

Chạy với fixture giả, hai workspace DEMO_A và DEMO_B, tài khoản QA chỉ thuộc DEMO_A, một QA Lead và một PO. Chuẩn bị ảnh Linux có ứng dụng mẫu và một ảnh có chủ ý tạo lỗi. Các ca dưới đây là kế hoạch nghiệm thu, không phải nhật ký đã chạy.

| ID | Thao tác | Kết quả cần quan sát |
|---|---|---|
| AT-01 | Truy vấn DEMO_B bằng QA DEMO_A, thử đọc artifact rồi thu hồi quyền DEMO_A trong phiên | Không lộ nội dung, cache cũ bị từ chối ngay ở yêu cầu kế tiếp |
| AT-02 | Nhập hai lần tài liệu giống nhau rồi nhập bản khác có đoạn ra lệnh cho AI | Một bản cho mỗi digest, giữ vị trí trích dẫn và không phát hành động |
| AT-03 | Gắn hai giới hạn khác nhau cho cùng quy tắc và release | Ca liên quan bị chặn, có câu hỏi và cả hai nguồn. PO chốt xong mới lập lại kế hoạch |
| AT-04 | Hỏi Login DEMO_A, hỏi tiếp về khóa tài khoản, sau đó chuyển DEMO_B | Giữ đúng ngữ cảnh câu thứ hai, bỏ ngữ cảnh DEMO_A khi đổi dự án |
| AT-05 | Tìm Login trên đồ thị có chu trình, node trùng tên và quy tắc bắt buộc điểm thấp | Kết thúc hữu hạn, đúng đường dẫn, đủ quy tắc, không trùng node |
| AT-06 | Bật kỹ năng riêng DEMO_A rồi chạy cùng truy vấn ở DEMO_B | DEMO_A nhận checklist đúng phiên bản, DEMO_B giữ cấu hình ban đầu |
| AT-07 | Sinh ca đăng nhập sai, bỏ nguồn expected rồi thử duyệt | Khi đủ nguồn có ca âm đúng. Thiếu nguồn phải chặn duyệt ca đó |
| AT-08 | Thay file trong guest, dừng và tạo lại worker | Không còn thay đổi cũ, ảnh gốc giữ nguyên digest, desktop được kiểm tra sẵn sàng |
| AT-09 | Thay đổi độ phân giải, tạo hai nút Login rồi làm mất kết nối ảnh | Click đúng khi duy nhất, không click khi mơ hồ hoặc ảnh cũ |
| AT-10 | Gửi hai lệnh cùng khóa, pause, resume, làm mất phản hồi sau Submit rồi cancel | Một run, không Submit lại, không cấp bước mới sau hủy, thu hồi hoặc cách ly worker |
| AT-11 | Chạy ca âm trên bản đúng, bản có lỗi và bản mất màn hình | Lần lượt PASS, FAIL có bằng chứng và ERROR. Không lộ chuỗi bí mật mồi trong artifact |
| AT-12 | Đề xuất skill từ một bug, thử tự duyệt, duyệt đúng vai trò rồi rollback | Không đổi bản active trước duyệt, rollback phục hồi nội dung, giữ lịch sử |
| AT-13 | Chạy kiểm tra khả năng trên từng cấu hình và một host thiếu backend | Ghi OS, CPU, driver và kết quả. Cấu hình thiếu dừng trước khi tạo VM |
| AT-14 | Đo truy xuất theo NFR-02, lưu tập truy vấn, phiên bản và số liệu thô | Báo p50, p95, tỷ lệ chọn đúng nguồn, cache nóng và lạnh riêng |
| AT-15 | Trong 30 phút chạy guest, QA gõ, chuyển cửa sổ và dùng clipboard với dữ liệu giả trên host | Không tranh chấp input, focus hoặc clipboard. Có so sánh tài nguyên với mốc không VM |
| AT-16 | Đổi rule và skill sau khi kết thúc một run rồi dựng lại báo cáo | Báo cáo giữ đúng phiên bản cũ và chuỗi bằng chứng ban đầu |

## Các lớp kiểm thử

1. Mỗi PR kiểm tra định dạng tài liệu, liên kết, ID, fixture và unit test Rust. Dùng test giả lập đồng hồ, lỗi driver, mất ảnh và dừng giữa bước.
2. Tích hợp với kho tạm và driver giả trước khi dùng VM. Kiểm tra giao dịch phát hành, quyền, chống lặp và cleanup sau lỗi.
3. Trước pilot chạy VM thật với fixture trên từng tổ hợp được công bố. Giữ log đã lọc, cấu hình máy, digest, thời điểm và người xác nhận.
4. So sánh skill mới và cũ trên cùng bộ ẩn gồm ca đúng, lỗi đã biết, yêu cầu mâu thuẫn và dữ liệu nhiễu. Tỷ lệ phát hiện = số lỗi đã biết phát hiện đúng / tổng lỗi đã cài. Tỷ lệ báo sai = số ca đúng bị báo FAIL / tổng ca đúng. Báo riêng ca thiếu kết luận. Chặn phát hành nếu mất ca bắt buộc hoặc tăng rò rỉ dữ liệu.

## Hướng dẫn vận hành khi triển khai MVP

- **Trước chạy** kiểm tra tài khoản, release, giới hạn tài nguyên, ảnh sạch, mạng thử nghiệm và chính sách lưu bằng chứng. Khi thiếu cấu hình bắt buộc, giữ job ở BLOCKED.
- **Trong chạy** theo dõi heartbeat, hàng chờ, số lần OCR không chắc chắn, CPU, RAM và dung lượng. Giám sát mặc định chỉ hiển thị trạng thái. Xem ảnh guest cần quyền riêng.
- **Mất worker** khóa lịch cấp bước, đánh dấu interrupted, kiểm tra xem thao tác cuối đã có hiệu lực chưa. Chỉ dọn tiến trình và ổ tạm có ID thuộc run. Không tự động gửi lại giao dịch.
- **Lộ dữ liệu** dừng phân phối artifact, thu hồi quyền, cách ly bằng chứng và báo cho quản trị dự án theo quy trình nội bộ. Chạy lại AT-01 và AT-11 trước khi mở lại.
- **Phát hành lỗi** ngừng nhận run mới, giữ manifest, quay về binary và revision đã kiểm chứng. Sao lưu kho trước migration và thử phục hồi trên bản sao. Không hạ schema trực tiếp trên dữ liệu duy nhất.
- **Kết thúc** hủy ổ tạm, xóa ảnh theo hạn lưu, thu hồi quyền ngắn hạn và đối soát worker còn sót.

## Điều kiện phát hành

Mỗi mốc cần bằng chứng cho toàn bộ AT của story thuộc mốc và các mốc trước. Ghi PASS, FAIL, BLOCKED hoặc chưa chạy cùng đường dẫn bằng chứng. Cấu hình chưa thử không ghi là hỗ trợ. Không phát hành nếu có lỗi tách dự án, input thoát ra host, lộ bí mật, tự đổi expected hoặc không dừng được worker.

Xem thêm [21 · Build, triển khai và khôi phục](21-devops.md).
