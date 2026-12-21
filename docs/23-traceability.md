# 23 · Ma trận truy xuất

Đọc cùng [backlog](../BACKLOG.md), [yêu cầu](02-srs.md) và [nghiệm thu](05-quality-ops.md). Mã US dẫn tới toàn bộ task và subtask cùng tiền tố. Các module là đích triển khai. Chưa có AT nào được xác nhận chạy trên hệ thống đầy đủ.

| Epic | Story | Yêu cầu | Thiết kế | Module dự kiến | Ca | Hiện trạng |
|---|---|---|---|---|---|---|
| E01 | US-01.01 | FR-01 NFR-01 | [Bảo mật và cô lập](18-security.md) | [identity](../src/identity.rs), [router](../src/router.rs), [test](../tests/identity.rs) | AT-01 | Đang triển khai trên `feat/US-01.01-workspace-identity`, chưa chạy `cargo test` |
| E02 | US-02.01 | FR-02 | [Chuyển tài liệu thành tri thức](13-knowledge.md) | [ingestion](../src/ingestion.rs), [test](../tests/ingestion.rs) | AT-02 | Đang triển khai trên `feat/US-02.01-document-ingestion`, chờ chạy CI/review |
| E02 | US-02.02 | FR-03 | [Chuyển tài liệu thành tri thức](13-knowledge.md) | approval | AT-03 | Thiết kế |
| E03 | US-03.01 | FR-04 | [Điều hướng tri thức](12-router.md) | session | AT-04 | Thiết kế |
| E03 | US-03.02 | FR-05 | [Điều hướng tri thức](12-router.md) | router | AT-05 | Mẫu [route](../src/main.rs), [test](../tests/router.rs) chưa chạy |
| E04 | US-04.01 | FR-06 | [Khung kỹ năng Senior QA](15-skills.md) | skills | AT-06 | Thiết kế |
| E05 | US-05.01 | FR-07 | [Suy luận và lập kế hoạch](11-brain.md) | planner | AT-07 | Thiết kế |
| E06 | US-06.01 | FR-08 | [Máy tính ảo chạy nền](17-vm.md) | vm | AT-08 | Thiết kế |
| E06 | US-06.02 | NFR-03 | [Máy tính ảo chạy nền](17-vm.md) | isolation | AT-15 | Thiết kế |
| E07 | US-07.01 | FR-09 | [Máy tính ảo chạy nền](17-vm.md) | driver | AT-09 | Thiết kế |
| E08 | US-08.01 | FR-10 NFR-05 | [Thiết kế module (LLD)](08-lld.md) | orchestrator | AT-10 | Thiết kế |
| E08 | US-08.02 | FR-11 NFR-04 | [Giao diện và luồng thao tác](19-ux.md) | evaluator | AT-11 | Thiết kế |
| E08 | US-08.03 | NFR-06 | [Thiết kế cơ sở dữ liệu](09-database.md) | history | AT-16 | Thiết kế |
| E09 | US-09.01 | FR-12 | [Học hỏi có chọn lọc](14-learning.md) | learning | AT-12 | Thiết kế |
| E10 | US-10.01 | FR-13 | [Build, triển khai và khôi phục](21-devops.md) | platform | AT-13 | Thiết kế |
| E10 | US-10.02 | NFR-02 | [Thiết kế hiệu năng và benchmark](22-performance.md) | benchmark | AT-14 | Thiết kế |

## Quy tắc cập nhật

Khi có mã, thay tên module dự kiến bằng đường dẫn file và test cụ thể. Ghi revision, phiên bản fixture, môi trường, kết quả và đường dẫn evidence đã lọc. Nếu một AT thất bại, mở lại story và ghi các ca phụ thuộc cần chạy lại. Kiểm tra tự động chỉ xác minh liên kết và cấu trúc.
