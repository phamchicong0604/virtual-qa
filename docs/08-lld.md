# 08 · Thiết kế module (LLD)

Các tên dưới đây là giao diện Rust dự kiến. CLI hiện tại chỉ có hàm route trong [main.rs](../src/main.rs).

| Module và thao tác | Đầu vào | Đầu ra hoặc lỗi | Bất biến |
|---|---|---|---|
| identity.authorize | Actor, ProjectId, Action | Scope hoặc Denied | Scope đóng gói quyền và revision |
| ingestion.stage | Scope, Reader, Metadata | Draft hoặc InvalidDocument | Không ghi vào chỉ mục active |
| router.resolve | Scope, Session, Query | ContextBundle hoặc Clarification | Cùng phạm vi cho từng cạnh |
| skills.select | Scope, ContextBundle | SkillSet hoặc Conflict | Có phiên bản và lý do |
| planner.build | ContextBundle, SkillSet | PlanDraft hoặc MissingEvidence | Chỉ nhận hành động có schema |
| approval.freeze | Scope, PlanDraft, Revision | ApprovedPlan hoặc Stale | Không cho phép sửa bản đã khóa |
| queue.claim | WorkerId, Capabilities | Lease hoặc Busy | Một chủ sở hữu hợp lệ |
| driver.observe | Lease, Deadline | Frame hoặc Disconnected | Ảnh có thế hệ và kích thước |
| driver.act | Lease, FrameId, Action | Receipt hoặc Uncertain | Kiểm tra lại lease và frame |
| evaluator.check | Assertion, Observations | Verdict, EvidenceRef | Không sửa assertion |
| learning.publish | Scope, Proposal, Revision | NewRevision hoặc Stale | Không tự duyệt |

## Trình tự gửi một bước

1. Đọc trạng thái run, quyền, lease và deadline. Nếu hủy hoặc hết hạn, bỏ bước chưa gửi.
2. Chụp frame, định vị mục tiêu, xác nhận đúng cửa sổ và kích thước. Khi không chắc chắn, chỉ quan sát lại trong thời hạn.
3. Ghi sự kiện intent với step_id duy nhất và commit. Thực hiện I/O ngoài giao dịch. Ghi receipt nếu driver trả về.
4. Thu thập hậu điều kiện và evidence đã che, ghi verdict và checkpoint cùng giao dịch. Nếu mất kết nối sau intent, đối soát theo hậu điều kiện trước khi quyết định bước tiếp.
5. Đóng tài nguyên theo thứ tự input → framebuffer → VM → ổ tạm. Ghi lỗi cleanup riêng, giữ trạng thái cách ly nếu tài nguyên còn sống.

## Cạnh tranh và thử lại

CAS theo revision khi duyệt, theo sequence khi chuyển trạng thái. Hủy thắng resume nếu cùng revision. Dùng cancellation token truyền xuống driver và đồng hồ đơn điệu cho thời hạn. Chỉ retry thao tác đọc, có trần thời gian. Khi driver trả Uncertain sau thao tác ghi, không gửi lại tự động. Kiểm thử bằng fake clock và driver trả lỗi trước, trong và sau lần gửi.
