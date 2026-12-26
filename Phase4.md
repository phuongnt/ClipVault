# ClipVault 0.4.0 · Hybrid AI

Thoát bản cũ bằng Exit ở khay hệ thống rồi chạy ClipVault.exe. Nếu từng bật tự khởi động từ đường dẫn khác, hãy tắt và bật lại tùy chọn đó trong bản mới. Không chạy hai phiên bản cùng lúc.

## Cấu hình lần đầu

1. Alt + V → AI. OpenAI là dịch vụ mặc định. AI ban đầu tắt.
2. Chọn nhà cung cấp, kiểm tra Model ID và nhập API key trực tiếp vào ô che ký tự. Tên model điền sẵn là gợi ý, có thể thay bằng model hỗ trợ Chat Completions mà tài khoản của bạn được dùng.
3. Bấm AI đang tắt để bật, rồi Lưu cấu hình. Muốn dùng AI mà không đăng ký phím tắt toàn hệ thống, nhập ----- vào ô phím.
4. Thử kết nối gửi câu mẫu “Reply with OK”, không gửi văn bản của bạn. Yêu cầu này có thể tính phí. Kiểm tra kết quả và nhà cung cấp trước khi gửi nội dung thật.

| Chế độ | Cách dùng |
|---|---|
| OpenAI, Gemini, OpenRouter | Nhập khóa API riêng cho từng dịch vụ |
| Ollama | Mở dịch vụ local, nhập tên model đã cài. Địa chỉ http://127.0.0.1:11434/v1 |
| LM Studio | Bật local server, nạp model, nhập ID. Địa chỉ http://127.0.0.1:1234/v1 |
| Custom | Nhập API base URL tương thích OpenAI, ví dụ https://example.org/v1. Ứng dụng thêm /chat/completions. Chỉ cho phép HTTP với localhost và 127.0.0.1 |

Không có model đi kèm. Ứng dụng không tải, không khởi chạy và không dừng model. Không tự chuyển sang nhà cung cấp khác khi có lỗi. Chế độ local chỉ kết nối với địa chỉ đã chọn. Cấu hình của dịch vụ local quyết định cách dịch vụ đó xử lý dữ liệu tiếp theo.

## Sử dụng

Chọn một mục bằng ↑ ↓ trong lịch sử và bấm AI hoặc Ctrl + Space. Với ảnh đã OCR, AI nhận văn bản OCR. Danh sách tệp không được đính kèm. Chỉnh lại văn bản trong khung trước khi gửi. Có thể mở bảng trống và dán văn bản trực tiếp.

Chọn Rewrite EN, Dịch Việt, Grammar, Tóm tắt hoặc bấm ‹ › để chọn dịch sang Anh, cải thiện câu chữ, đổi giọng điệu, rút gọn, mở rộng, viết email và giải thích mã. Custom prompt lưu yêu cầu riêng gần nhất khi gửi. Kiểm tra kết quả rồi chọn Sao chép hoặc Dán. Nút Dán chỉ hiện khi có cửa sổ đích.

| Phím mặc định khi AI bật | Thao tác |
|---|---|
| Ctrl + Alt + E | Viết lại bằng tiếng Anh |
| Ctrl + Alt + T | Dịch sang tiếng Việt |
| Ctrl + Alt + G | Sửa ngữ pháp |
| Ctrl + Alt + S | Tóm tắt |
| Ctrl + Alt + Space | Mở AI với thao tác viết lại |

Các phím này thử Ctrl + C trong ứng dụng đang dùng, làm thay đổi clipboard Windows. Chúng chỉ mở bản xem trước. Bấm Gửi để gọi AI. Nếu ứng dụng đích chặn sao chép, hãy điền văn bản thủ công. Tạm dừng ghi lịch sử cũng vô hiệu hóa lấy vùng chọn qua phím tắt. Phím tùy chỉnh là chuỗi 5 ký tự ETGS_ theo thứ tự trên. Dùng A–Z, _ cho Space và - để tắt từng phím. Chọn phím không trùng ứng dụng khác.

## Riêng tư và sử dụng tài nguyên

- Khóa được lưu bằng Windows DPAPI theo tài khoản trong cơ sở dữ liệu ClipVault. Không hiển thị lại khóa. Để trống để giữ khóa trên cùng địa chỉ, dùng Xóa khóa để bỏ. Đổi URL Custom sẽ không chuyển khóa cũ sang URL mới. Không lưu khóa thật trong tệp cấu hình văn bản hay mã nguồn.
- Lịch sử tạm dừng ghi khi mở trang thiết lập AI. Nếu sao chép khóa trước khi mở trang đó, clipboard Windows và ứng dụng khác vẫn có thể lưu nó. Kiểm tra dữ liệu trước khi gửi. Cảnh báo bí mật chỉ dựa trên một số mẫu, không đảm bảo phát hiện mọi thông tin nhạy cảm.
- Gửi chỉ chuyển văn bản trong khung và chỉ dẫn đã chọn đến dịch vụ đã cấu hình. Không tự động gửi toàn bộ lịch sử. Không ghi câu trả lời vào cơ sở dữ liệu AI. Nhà cung cấp có thể lưu yêu cầu theo chính sách riêng.
- Nút Dừng ngừng hiển thị và yêu cầu dừng nhận dữ liệu. Kết nối đang chờ có thể cần thời gian để đóng. Không đảm bảo nhà cung cấp hủy xử lý hoặc ngừng tính phí.
- Giới hạn 64 KiB văn bản và 4 KiB chỉ dẫn. Kết quả tối đa 256 KiB. Số token lấy từ usage.total_tokens, cộng theo nhà cung cấp trong ứng dụng. N/A nghĩa là dịch vụ không trả con số, không có nghĩa là miễn phí.
- HTTP 401/403 thường liên quan đến khóa hoặc quyền, 404 liên quan đến endpoint hoặc model, 429 liên quan đến hạn mức. Khi WinHTTP báo lỗi, kiểm tra mạng và dịch vụ. Các chuyển hướng bị chặn để tránh chuyển khóa sang máy chủ khác.

Bản EXE chưa ký số. Xem thêm Phase2.md và Phase3.md về quản lý lịch sử, gõ tắt và OCR.
