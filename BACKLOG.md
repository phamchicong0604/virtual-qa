# Backlog · Virtual QA

Mỗi Epic có các User Story (US). Mỗi US có hai Task (T), mỗi Task có hai Subtask (ST). ID phân cấp giữ nguyên khi chuyển sprint. Tất cả đang ở trạng thái đề xuất. M0–M2 ưu tiên P0, M3 ưu tiên P1. Phụ thuộc bên dưới là phụ thuộc giữa các Epic. Trong cùng Epic thực hiện theo thứ tự US, trừ khi nhóm xác nhận có thể tách độc lập.

**Ready** khi có nguồn mẫu, quyền cần thiết, đầu vào và điều kiện nghiệm thu. **Done** khi mã được review, test tự động đạt, ca nghiệm thu có bằng chứng và tài liệu cập nhật. Hoàn thành task con chưa đủ để đóng US.

[Yêu cầu](docs/02-srs.md) · [Bộ nghiệm thu](docs/05-quality-ops.md) · [Mốc giao hàng](docs/01-product.md) · [Ma trận](docs/23-traceability.md)

## Bàn giao theo mốc

- M0 bàn giao quyền truy cập, dữ liệu nguồn và truy xuất theo [BRD](docs/06-brd.md).
- M1 bàn giao ca có nguồn, màn hình review theo [UX](docs/19-ux.md) và hợp đồng [API](docs/10-api.md).
- M2 bàn giao chạy nền và thử khôi phục theo [vận hành](docs/21-devops.md).
- M3 bàn giao kết quả đánh giá kỹ năng và benchmark. Mỗi mốc áp dụng [quy chuẩn Rust](docs/20-rust.md) và kiểm tra bảo mật.

## E01 · Phân vùng dự án · M0

Có thể bắt đầu ngay.

### US-01.01 · Cấp quyền theo workspace để bảo vệ tài liệu

Là Quản trị, tôi muốn cấp quyền theo workspace để bảo vệ tài liệu.

**Thiết kế** · [Bảo mật và cô lập](docs/18-security.md) · Module dự kiến `identity`

**Truy vết** · FR-01 NFR-01 → AT-01

**Nghiệm thu** · Không lộ nội dung, cache cũ bị từ chối ngay ở yêu cầu kế tiếp

- [ ] T-01.01.1 · Xây danh mục workspace
  - [ ] ST-01.01.1.1 · Định nghĩa membership và revision
  - [ ] ST-01.01.1.2 · Tạo hai project trùng tên tính năng
- [ ] T-01.01.2 · Thực thi kiểm tra quyền
  - [ ] ST-01.01.2.1 · Chặn trước truy vấn và tải ảnh
  - [ ] ST-01.01.2.2 · Thử thu hồi quyền giữa phiên

## E02 · Tài liệu và tri thức · M0

Phụ thuộc vào E01.

### US-02.01 · Nhập đặc tả để tra được đoạn gốc

Là QA, tôi muốn nhập đặc tả để tra được đoạn gốc.

**Thiết kế** · [Chuyển tài liệu thành tri thức](docs/13-knowledge.md) · Module dự kiến `ingestion`

**Truy vết** · FR-02 → AT-02

**Nghiệm thu** · Một bản cho mỗi digest, giữ vị trí trích dẫn và không phát hành động

- [ ] T-02.01.1 · Nhập Markdown và văn bản
  - [ ] ST-02.01.1.1 · Tính digest và nhận diện phiên bản
  - [ ] ST-02.01.1.2 · Lưu đoạn và vị trí trích dẫn
- [ ] T-02.01.2 · Tạo bản nháp
  - [ ] ST-02.01.2.1 · Trích rule và workflow
  - [ ] ST-02.01.2.2 · Thử tài liệu trùng và nội dung gây nhiễu

### US-02.02 · Giải quyết mâu thuẫn để tránh sai expected

Là PO, tôi muốn giải quyết mâu thuẫn để tránh sai expected.

**Thiết kế** · [Chuyển tài liệu thành tri thức](docs/13-knowledge.md) · Module dự kiến `approval`

**Truy vết** · FR-03 → AT-03

**Nghiệm thu** · Ca liên quan bị chặn, có câu hỏi và cả hai nguồn. PO chốt xong mới lập lại kế hoạch

- [ ] T-02.02.1 · So sánh nguồn
  - [ ] ST-02.02.1.1 · Lọc release và trạng thái
  - [ ] ST-02.02.1.2 · Đánh dấu quy tắc trái nhau
- [ ] T-02.02.2 · Duyệt thay đổi
  - [ ] ST-02.02.2.1 · Tạo câu hỏi kèm hai nguồn
  - [ ] ST-02.02.2.2 · Tăng revision và vô hiệu cache

## E03 · Điều hướng nhận thức · M0

Phụ thuộc vào E02.

### US-03.01 · Hỏi tiếp về Login để giữ đúng ngữ cảnh

Là QA, tôi muốn hỏi tiếp về Login để giữ đúng ngữ cảnh.

**Thiết kế** · [Điều hướng tri thức](docs/12-router.md) · Module dự kiến `session`

**Truy vết** · FR-04 → AT-04

**Nghiệm thu** · Giữ đúng ngữ cảnh câu thứ hai, bỏ ngữ cảnh DEMO_A khi đổi dự án

- [ ] T-03.01.1 · Phân tích yêu cầu
  - [ ] ST-03.01.1.1 · Chuẩn hóa bí danh theo dự án
  - [ ] ST-03.01.1.2 · Tách intent và mốc thời gian
- [ ] T-03.01.2 · Quản lý phiên
  - [ ] ST-03.01.2.1 · Lưu feature và release đã chọn
  - [ ] ST-03.01.2.2 · Xóa ngữ cảnh khi đổi dự án

### US-03.02 · Xem các vấn đề liên quan cùng căn cứ để chọn phạm vi

Là QA, tôi muốn xem các vấn đề liên quan cùng căn cứ để chọn phạm vi.

**Thiết kế** · [Điều hướng tri thức](docs/12-router.md) · Module dự kiến `router`

**Truy vết** · FR-05 → AT-05

**Nghiệm thu** · Kết thúc hữu hạn, đúng đường dẫn, đủ quy tắc, không trùng node

- [ ] T-03.02.1 · Xây chỉ mục
  - [ ] ST-03.02.1.1 · Lập chỉ mục mã và toàn văn
  - [ ] ST-03.02.1.2 · Tạo cạnh Login tới Session và Account
- [ ] T-03.02.2 · Xếp hạng kết quả
  - [ ] ST-03.02.2.1 · Chặn chu trình và giữ mục bắt buộc
  - [ ] ST-03.02.2.2 · Trả lý do và nguồn từng mục

## E04 · Kỹ năng Senior QA · M1

Phụ thuộc vào E03.

### US-04.01 · Tùy chỉnh kỹ năng từng dự án để giữ chuẩn kiểm thử

Là QA Lead, tôi muốn tùy chỉnh kỹ năng từng dự án để giữ chuẩn kiểm thử.

**Thiết kế** · [Khung kỹ năng Senior QA](docs/15-skills.md) · Module dự kiến `skills`

**Truy vết** · FR-06 → AT-06

**Nghiệm thu** · DEMO_A nhận checklist đúng phiên bản, DEMO_B giữ cấu hình ban đầu

- [ ] T-04.01.1 · Định nghĩa gói skill
  - [ ] ST-04.01.1.1 · Khai báo trigger và checklist
  - [ ] ST-04.01.1.2 · Tạo mẫu state transition và boundary
- [ ] T-04.01.2 · Giải quyết kế thừa
  - [ ] ST-04.01.2.1 · Hợp nhất checklist bắt buộc
  - [ ] ST-04.01.2.2 · Kiểm tra override độc lập DEMO_A và DEMO_B

## E05 · Lập kế hoạch kiểm thử · M1

Phụ thuộc vào E04.

### US-05.01 · Sinh ca có căn cứ để nhận biết lỗi thật

Là QA, tôi muốn sinh ca có căn cứ để nhận biết lỗi thật.

**Thiết kế** · [Suy luận và lập kế hoạch](docs/11-brain.md) · Module dự kiến `planner`

**Truy vết** · FR-07 → AT-07

**Nghiệm thu** · Khi đủ nguồn có ca âm đúng. Thiếu nguồn phải chặn duyệt ca đó

- [ ] T-05.01.1 · Phân tích thay đổi
  - [ ] ST-05.01.1.1 · Liệt kê rủi ro và liên kết bug cũ
  - [ ] ST-05.01.1.2 · Sinh ca đúng, ca âm và câu hỏi
- [ ] T-05.01.2 · Khóa TestPlan
  - [ ] ST-05.01.2.1 · Loại trùng và kiểm tra nguồn
  - [ ] ST-05.01.2.2 · Yêu cầu duyệt lại khi đổi plan

## E06 · Máy tính ảo chạy nền · M2

Phụ thuộc vào E01.

### US-06.01 · Cấp một desktop sạch để tách phiên kiểm thử

Là Quản trị, tôi muốn cấp một desktop sạch để tách phiên kiểm thử.

**Thiết kế** · [Máy tính ảo chạy nền](docs/17-vm.md) · Module dự kiến `vm`

**Truy vết** · FR-08 → AT-08

**Nghiệm thu** · Không còn thay đổi cũ, ảnh gốc giữ nguyên digest, desktop được kiểm tra sẵn sàng

- [ ] T-06.01.1 · Chuẩn bị máy ảo
  - [ ] ST-06.01.1.1 · Kiểm tra digest ảnh Linux
  - [ ] ST-06.01.1.2 · Khởi động QEMU với ổ ghi tạm
- [ ] T-06.01.2 · Quản lý vòng đời
  - [ ] ST-06.01.2.1 · Chờ desktop sẵn sàng qua ảnh
  - [ ] ST-06.01.2.2 · Dọn ổ tạm rồi xác minh lần chạy mới

### US-06.02 · Tiếp tục dùng desktop cá nhân khi máy ảo chạy

Là QA, tôi muốn tiếp tục dùng desktop cá nhân khi máy ảo chạy.

**Thiết kế** · [Máy tính ảo chạy nền](docs/17-vm.md) · Module dự kiến `isolation`

**Truy vết** · NFR-03 → AT-15

**Nghiệm thu** · Không tranh chấp input, focus hoặc clipboard. Có so sánh tài nguyên với mốc không VM

- [ ] T-06.02.1 · Cách ly thiết bị
  - [ ] ST-06.02.1.1 · Tắt chia sẻ clipboard và thư mục
  - [ ] ST-06.02.1.2 · Giới hạn kết nối vào môi trường thử
- [ ] T-06.02.2 · Đo mức ảnh hưởng
  - [ ] ST-06.02.2.1 · Đo tài nguyên host khi VM tắt
  - [ ] ST-06.02.2.2 · Lặp lại với VM và ghi nhận focus

## E07 · Quan sát và điều khiển guest · M2

Phụ thuộc vào E06.

### US-07.01 · Thao tác đúng phần tử qua hình ảnh để chạy trên UI thật

Là QA, tôi muốn thao tác đúng phần tử qua hình ảnh để chạy trên UI thật.

**Thiết kế** · [Máy tính ảo chạy nền](docs/17-vm.md) · Module dự kiến `driver`

**Truy vết** · FR-09 → AT-09

**Nghiệm thu** · Click đúng khi duy nhất, không click khi mơ hồ hoặc ảnh cũ

- [ ] T-07.01.1 · Đọc framebuffer
  - [ ] ST-07.01.1.1 · Nhận vùng ảnh qua RFB
  - [ ] ST-07.01.1.2 · Tìm chữ và hình mẫu trên ảnh giả
- [ ] T-07.01.2 · Điều khiển qua QMP
  - [ ] ST-07.01.2.1 · Ánh xạ tọa độ và layout phím
  - [ ] ST-07.01.2.2 · Chặn mục tiêu trùng hoặc khung hình cũ

## E08 · Điều phối và báo cáo · M2

Phụ thuộc vào E05, E07.

### US-08.01 · Theo dõi và dừng test để kiểm soát thao tác

Là QA, tôi muốn theo dõi và dừng test để kiểm soát thao tác.

**Thiết kế** · [Thiết kế module (LLD)](docs/08-lld.md) · Module dự kiến `orchestrator`

**Truy vết** · FR-10 NFR-05 → AT-10

**Nghiệm thu** · Một run, không Submit lại, không cấp bước mới sau hủy, thu hồi hoặc cách ly worker

- [ ] T-08.01.1 · Xây hàng đợi
  - [ ] ST-08.01.1.1 · Khử trùng theo request key
  - [ ] ST-08.01.1.2 · Lưu trạng thái từng bước
- [ ] T-08.01.2 · Dừng an toàn
  - [ ] ST-08.01.2.1 · Thêm pause, resume, cancel và deadline
  - [ ] ST-08.01.2.2 · Mô phỏng timeout sau Submit

### US-08.02 · Xem bằng chứng để phân biệt bug với lỗi máy ảo

Là QA, tôi muốn xem bằng chứng để phân biệt bug với lỗi máy ảo.

**Thiết kế** · [Giao diện và luồng thao tác](docs/19-ux.md) · Module dự kiến `evaluator`

**Truy vết** · FR-11 NFR-04 → AT-11

**Nghiệm thu** · Lần lượt PASS, FAIL có bằng chứng và ERROR. Không lộ chuỗi bí mật mồi trong artifact

- [ ] T-08.02.1 · Xây bộ đánh giá
  - [ ] ST-08.02.1.1 · Đối chiếu assertion bất biến
  - [ ] ST-08.02.1.2 · Phân biệt FAIL, ERROR và BLOCKED
- [ ] T-08.02.2 · Xuất báo cáo
  - [ ] ST-08.02.2.1 · Che bí mật trước lưu
  - [ ] ST-08.02.2.2 · Kiểm tra JSON và HTML với chuỗi mồi

### US-08.03 · Dựng lại quyết định để đối soát kết quả cũ

Là QA Lead, tôi muốn dựng lại quyết định để đối soát kết quả cũ.

**Thiết kế** · [Thiết kế cơ sở dữ liệu](docs/09-database.md) · Module dự kiến `history`

**Truy vết** · NFR-06 → AT-16

**Nghiệm thu** · Báo cáo giữ đúng phiên bản cũ và chuỗi bằng chứng ban đầu

- [ ] T-08.03.1 · Ghim phiên bản
  - [ ] ST-08.03.1.1 · Băm plan và danh sách nguồn
  - [ ] ST-08.03.1.2 · Ghi digest ảnh và phiên bản model
- [ ] T-08.03.2 · Dựng lại báo cáo
  - [ ] ST-08.03.2.1 · Đọc sự kiện theo sequence
  - [ ] ST-08.03.2.2 · So sánh trước và sau thay đổi rule

## E09 · Học có chọn lọc · M3

Phụ thuộc vào E08.

### US-09.01 · Duyệt và hoàn tác bài học để tránh học sai

Là QA Lead, tôi muốn duyệt và hoàn tác bài học để tránh học sai.

**Thiết kế** · [Học hỏi có chọn lọc](docs/14-learning.md) · Module dự kiến `learning`

**Truy vết** · FR-12 → AT-12

**Nghiệm thu** · Không đổi bản active trước duyệt, rollback phục hồi nội dung, giữ lịch sử

- [ ] T-09.01.1 · Tạo proposal
  - [ ] ST-09.01.1.1 · Tách dữ liệu riêng khỏi bài học
  - [ ] ST-09.01.1.2 · Liên kết feedback với phiên bản gốc
- [ ] T-09.01.2 · Đánh giá và phát hành
  - [ ] ST-09.01.2.1 · So sánh hai bản trên tập giữ riêng
  - [ ] ST-09.01.2.2 · Chặn tự duyệt và thử rollback

## E10 · Khả năng tương thích và hiệu năng · M3

Phụ thuộc vào E08.

### US-10.01 · Xác định nền tảng phù hợp để tránh chạy sai backend

Là Quản trị, tôi muốn xác định nền tảng phù hợp để tránh chạy sai backend.

**Thiết kế** · [Build, triển khai và khôi phục](docs/21-devops.md) · Module dự kiến `platform`

**Truy vết** · FR-13 → AT-13

**Nghiệm thu** · Ghi OS, CPU, driver và kết quả. Cấu hình thiếu dừng trước khi tạo VM

- [ ] T-10.01.1 · Khai báo adapter
  - [ ] ST-10.01.1.1 · Thu thập host, CPU và guest
  - [ ] ST-10.01.1.2 · Kiểm tra backend trước khi boot
- [ ] T-10.01.2 · Lập ma trận hỗ trợ
  - [ ] ST-10.01.2.1 · Chạy smoke test theo tổ hợp
  - [ ] ST-10.01.2.2 · Công bố kèm log và giới hạn

### US-10.02 · Tra cứu nhanh khi kho kiến thức tăng

Là QA, tôi muốn tra cứu nhanh khi kho kiến thức tăng.

**Thiết kế** · [Thiết kế hiệu năng và benchmark](docs/22-performance.md) · Module dự kiến `benchmark`

**Truy vết** · NFR-02 → AT-14

**Nghiệm thu** · Báo p50, p95, tỷ lệ chọn đúng nguồn, cache nóng và lạnh riêng

- [ ] T-10.02.1 · Chuẩn bị benchmark
  - [ ] ST-10.02.1.1 · Sinh 10000 node có nhãn chuẩn
  - [ ] ST-10.02.1.2 · Tạo 200 truy vấn cố định
- [ ] T-10.02.2 · Đánh giá tối ưu
  - [ ] ST-10.02.2.1 · Đo cache nóng và lạnh
  - [ ] ST-10.02.2.2 · Đối chiếu tốc độ và độ chính xác khi thêm vector
