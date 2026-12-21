# 04 · Hợp đồng dữ liệu và API đề xuất v1

Các bảng và endpoint dưới đây là thiết kế để triển khai sau CLI. Dùng ID bất biến, thời gian UTC, schema_version cho payload, phiên bản tăng dần cho nội dung đã duyệt. Múi giờ dự án phục vụ diễn giải ngày.

## Mô hình lưu trữ

| Bảng | Khóa và trường chính | Bất biến |
|---|---|---|
| membership | actor_id, project_id, role, revision | Cặp actor và project duy nhất |
| document | project_id, doc_id, version, digest, locator | Nội dung phiên bản bất biến, chống nhập trùng digest |
| node | project_id, node_id, version, kind, text, status, source_ref, release | Rule active phải có nguồn, release và người duyệt |
| edge | project_id, from_id, relation, to_id, source_ref | Hai đầu thuộc cùng dự án, có khóa ngoại theo phiên bản |
| skill | scope, skill_id, version, trigger, checks, policy, evaluation_ref | Bản phát hành chỉ đọc |
| proposal | project_id, proposal_id, base_version, delta, evidence, reviewer, state | Không kích hoạt nếu base_version đã thay đổi |
| plan | project_id, plan_id, version, context_hash, cases, approvals | Mọi sửa đổi tạo phiên bản và duyệt lại |
| run | project_id, run_id, plan_ref, vm_image_digest, state, deadline, request_key | Duy nhất theo project, actor và request_key |
| event | project_id, run_id, sequence, at, kind, redacted_payload | Chỉ ghi nối tiếp, duy nhất theo run và sequence |
| artifact | project_id, run_id, artifact_id, digest, path, expires_at | Kiểm tra quyền khi tải, xóa theo chính sách |

Tham chiếu nguồn gồm document, version, section hoặc sheet và ô. Lưu tách secret_ref với nội dung. Chỉ worker được cấp quyền mới lấy giá trị khi nhập. Loại dữ liệu nhạy cảm trước khi ghi log hoặc lưu ảnh. Nếu chưa che được thì bỏ ảnh và ghi lý do.

## Ví dụ giao tiếp

`POST /v1/projects/DEMO_A/contexts` nhận yêu cầu đã xác thực. Quyền xác định từ phiên, không nhận role từ body.

```json
{"release":"r1","intent":"design","query":"Kiểm thử đăng nhập","session_id":"s1"}
```

Ví dụ ContextBundle rút gọn cho dữ liệu giả.

```json
{
  "context_id":"ctx-demo","project":"DEMO_A","release":"r1","feature":"login","intent":"design",
  "items":[{"id":"R1","source":"fixture-a#1","reason":"login → governed_by → R1"}],
  "skills":["negative@1"],"unknowns":["Quy tắc khóa tài khoản chưa có nguồn"],
  "knowledge_revision":4
}
```

Một ca mẫu trong TestPlan sau khi đã được duyệt.

```json
{
  "case_id":"LOGIN-01","requires":["test_login_screen","demo_account"],
  "actions":[
    {"op":"fill","target":"Username","value":"demo"},
    {"op":"fill_secret","target":"Password","secret_ref":"fixture.invalid"},
    {"op":"click","target":"Login","repeatable":false}
  ],
  "assertions":[{"op":"visible","target":"Invalid credentials","source":"fixture-a#1","timeout_ms":10000}]
}
```

DSL tiếng Việt có thể biên dịch thành cùng TestPlan. Ví dụ `NHẤN "Login"` ánh xạ thành click. Từ khóa lạ, thiếu nguồn, tham số vượt giới hạn hoặc đích ngoài môi trường đã duyệt bị từ chối trước khi cấp worker.

## API theo dự án

Tiền tố chung là `/v1/projects/{project}`. Với tài nguyên con, kiểm tra quyền trên cả project và tài nguyên.

| Phương thức và đường dẫn | Kết quả hợp lệ |
|---|---|
| POST /documents | 202 và ingestion_id, nhập trùng trả bản đã có |
| POST /contexts | 200 và ContextBundle, có thể chứa unknowns |
| POST /plans | 201 và plan_id, version, cases, blocked_cases |
| POST /plans/{id}/approve | 200 và version đã khóa sau kiểm tra quyền |
| POST /runs | 202 và run_id cho plan_ref đã duyệt, yêu cầu Idempotency-Key |
| GET /runs/{id} | 200 và trạng thái, bước cuối, thời lượng, verdict |
| POST /runs/{id}/pause, /resume, /cancel | 202 khi nhận yêu cầu chuyển trạng thái |
| GET /runs/{id}/artifacts/{artifact} | 200 nếu còn hiệu lực và có quyền |
| POST /proposals/{id}/approve, /reject, /rollback | 200 và revision sau hành động |

Dùng 400 cho sai schema, 401 cho thiếu xác thực, 403 cho thiếu quyền, 404 cho ID ngoài phạm vi, 409 cho xung đột phiên bản hoặc trạng thái, 422 cho thiếu điều kiện nghiệp vụ, 503 cho hết worker. Lỗi trả code, request_id và thông điệp đã lọc. Cùng khóa và payload trả lại run cũ, đổi payload với cùng khóa trả 409.

## Vòng đời

- Kiến thức đi từ draft → verified → approved → active → retired. Có thể reject trước active. Phát hành và vô hiệu cache cùng revision. Rollback tạo revision mới trỏ về nội dung đã duyệt trước.
- Run đi từ queued → starting → running → finished. Pause chuyển running → pausing → paused ở ranh giới bước, resume kiểm tra lại quyền và màn hình. Hủy từ trạng thái chưa kết thúc đi qua cancelling → cancelled. Worker mất liên lạc dẫn tới interrupted và cách ly.
- Verdict theo ca gồm PASS khi thỏa mọi assertion, FAIL khi có bằng chứng hợp lệ trái expected, BLOCKED khi thiếu tiền đề, ERROR khi hạ tầng hoặc nhận diện không đủ tin cậy. Ca bị hủy chưa kết luận ghi NOT_RUN. Báo cáo tách số ca theo từng nhóm, không gộp một lượt chạy thiếu ca thành PASS.

Xem thêm [10 · Đặc tả API](10-api.md).
