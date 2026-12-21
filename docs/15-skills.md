# 15 · Khung kỹ năng Senior QA

## Cấu trúc gói

Mỗi gói có mô tả, manifest, quy trình, tình huống kiểm chứng và lịch sử phiên bản. Kỹ năng được diễn giải bằng luật, không chạy mã tùy ý từ tài liệu. Mẫu tối thiểu cho dữ liệu giả là

```json
{
  "skill_id":"negative","version":1,"scope":"project",
  "trigger":{"feature":"login","intent":"design"},
  "requires":["approved_rule","test_account"],
  "checks":["invalid_input","explicit_error"],
  "outputs":["cases","unknowns"],
  "policy":{"may_change_expected":false}
}
```

## Chọn kỹ thuật theo rủi ro

| Dấu hiệu | Kỹ thuật | Đầu ra để QA review |
|---|---|---|
| Min, max, độ dài | Giá trị biên và phân vùng | Biên, ngay trước và ngay sau theo đơn vị nhỏ nhất |
| Nhiều điều kiện và vai trò | Bảng quyết định | Mỗi tổ hợp khả thi và ngoại lệ |
| Quy trình duyệt | Chuyển trạng thái | Trạng thái đầu, sự kiện, quyền và trạng thái cuối |
| Ghi dữ liệu | Nhất quán và đồng thời | Hai phiên thử độc lập, cách đối soát và dọn dữ liệu |
| Sửa chức năng | Phân tích tác động | Nguồn thay đổi, chức năng phụ thuộc và regression |

## Kế thừa

Áp dụng lần lượt chung, ngành, dự án và module. Hợp nhất checks theo ID. Cho phép thay ngôn ngữ và template đầu ra. Cấm ghi đè yêu cầu nguồn, quyền, điều kiện dừng hoặc hạ mức kiểm tra bắt buộc. Nếu hai phiên bản cùng độ ưu tiên xung đột, trả Conflict kèm hai nguồn. Lưu phiên bản đã chọn trong plan.

Kiểm tra với một cấu hình dự án bổ sung kiểm tra trạng thái khóa, một dự án giữ mặc định và một cấu hình cố xóa assertion. Hai cấu hình đầu phải tách biệt, cấu hình cuối phải bị chặn. AT-06 kiểm tra kế thừa, AT-07 kiểm tra căn cứ.
