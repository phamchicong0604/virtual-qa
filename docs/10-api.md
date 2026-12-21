# 10 · Đặc tả API

[OpenAPI JSON](../contracts/openapi.json) mô tả hợp đồng v1 đề xuất cho các thao tác trong [04](04-contracts.md). Chưa có dịch vụ HTTP chạy. Tiền tố chung là `/v1/projects/{project}`. Token nhận diện người gọi, quyền được đánh giá lại tại server cho từng tài nguyên.

## Luồng client

1. POST documents gửi nội dung văn bản mẫu và phiên bản. 202 chỉ xác nhận tiếp nhận. Chờ bước duyệt nguồn trước khi sử dụng. Bản đầu xử lý duyệt nguồn nội bộ.
2. POST contexts trả context_id, revision, items, skills và unknowns. Nếu thiếu ngữ cảnh, hiển thị câu hỏi trước khi tạo plan.
3. POST plans với context_id và knowledge_revision. Hiển thị các ca khả dụng tách khỏi blocked_cases. POST plans/{id}/approve với version để khóa các ca đủ điều kiện.
4. POST runs với plan_id, version và Idempotency-Key mới cho mỗi ý định chạy. Mất phản hồi thì gửi cùng key và payload. GET runs/{id} cho tới trạng thái cuối. Pause, resume và cancel trả 202, cần đọc lại trạng thái thực.
5. Chỉ tải artifact sau khi server kiểm tra quyền, hạn lưu và liên kết run. Phê duyệt bài học dùng base_revision để tránh ghi đè cập nhật đồng thời.

## Ví dụ tạo run

```json
{"plan_id":"plan-demo","version":1}
```

Khi phiên bản stale, client tải lại plan và trình bày phần chênh lệch cho QA. Không tự động duyệt lại.

```json
{"code":"STALE_VERSION","request_id":"req-demo","message":"Phiên bản đã thay đổi"}
```

## Quy ước lỗi

Mỗi lỗi có request_id dùng để đối soát. 400 và 422 yêu cầu sửa đầu vào hoặc tiền đề. 401 yêu cầu xác thực lại. 403 từ chối tác vụ. 404 tránh tiết lộ tài nguyên ngoài phạm vi. 409 yêu cầu đọc trạng thái mới. 503 chỉ retry có giới hạn với thao tác đọc hoặc cùng khóa tạo run. Không ghi token hoặc nội dung nhạy cảm vào lỗi.
