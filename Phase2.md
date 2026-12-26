# ClipVault 0.2.0 cho Windows x64

## Cài đặt và sử dụng

Thoát phiên bản cũ bằng Exit ở khay hệ thống. Chạy ClipVault.exe. Nếu đã bật tự khởi động cho phiên bản cũ, tắt rồi bật lại trong Cài đặt để cập nhật đường dẫn. Ứng dụng chưa ký số.

Dữ liệu cũ được giữ trong %LOCALAPPDATA%\ClipVault\history.db. Bản mới thêm bảng media và options khi mở. Sau khi đã dùng bản mới, tránh mở lại bản cũ vì bản đó chỉ hiểu mô tả văn bản của ảnh và tệp.

| Thao tác | Cách dùng |
|---|---|
| Lịch sử | Alt + V ở ứng dụng đích. Tìm kiếm, chọn bằng ↑ ↓, Enter để dán. Esc để ẩn |
| Chỉ lấy chữ | Alt + Shift + V cho văn bản Unicode hiện có trên clipboard. Shift + Enter cho mục trong lịch sử. Với tệp, lấy đường dẫn |
| Biến đổi | Nhấp phải vào dòng hoặc dùng Tab. Khi thanh công cụ mở, nhấp trái để chọn dòng rồi chọn phép biến đổi. Dữ liệu gốc không bị sửa |
| Ghim và xóa | ★ hoặc Ctrl + P để ghim. × hoặc Delete khi ô tìm kiếm trống để xóa |
| Tạo hàng đợi | Nhấn + theo thứ tự mong muốn. Số bên cạnh là thứ tự đã chọn. Nhấn lại để bỏ một mục, Bỏ chọn để làm trống hàng đợi |
| Dán tuần tự | Quay về ứng dụng đích, Ctrl + Alt + V mỗi lần dán một mục. Nếu chọn FIFO, mục thêm đầu tiên được dán trước. LIFO lấy mục cuối trước |
| Gộp thủ công | Chọn nhiều mục chữ bằng + rồi bấm Gộp. Ctrl + V để dán kết quả. Có thể chọn xuống dòng, dấu phẩy, khoảng trắng hoặc mảng JSON |
| Gom khi copy | Alt + Shift + C để bắt đầu. Sao chép lần lượt các đoạn văn bản. Nhấn lại để gộp vào clipboard, hoặc dùng Ctrl + Alt + V để lấy từng mục. Dùng chung hàng đợi với nút + |
| Cài đặt | Đổi ngôn ngữ, tự khởi động, bật tắt lưu ảnh và tệp, FIFO/LIFO, dấu phân cách. Hàng đợi và trạng thái tạm dừng chỉ tồn tại trong phiên |

Khi mở từ khay hoặc mở lần đầu, chọn mục sẽ chép vào clipboard. Để dán trực tiếp, mở bằng Alt + V từ ô nhập liệu. Nếu có thông báo xung đột phím tắt, thao tác tương ứng vẫn dùng được từ giao diện. Phím tắt hiện cố định.

## Phạm vi

- Nhận diện URL, HEX, JSON, email, đường dẫn và một số cú pháp mã nguồn theo quy tắc. Không tải URL lên mạng. Clean URL bỏ utm_*, fbclid và gclid.
- Biến đổi chữ hoa/thường, cắt khoảng trắng đầu cuối mỗi dòng, lọc dòng trùng, sắp xếp, format và minify JSON. Khi xử lý JSON, thứ tự khóa có thể đổi và khóa trùng có thể bị gộp.
- Ảnh DIB hoặc PNG tối đa 16 MiB theo từng định dạng và 16.777.216 pixel. Thumbnail 48 × 48. Khi có nhiều định dạng, ClipVault ưu tiên danh sách tệp, sau đó Unicode text, sau đó ảnh DIB hoặc PNG. Không lưu rich text. Ứng dụng đích phải hiểu định dạng được dán.
- Tệp dùng CF_HDROP, tối đa 512 đường dẫn mỗi lần. Không sao chép nội dung tệp vào lịch sử. Đổi tên, di chuyển hoặc xóa tệp có thể khiến việc dán không hoạt động. Không lưu thao tác Cut.
- Lưu 500 mục chưa ghim và các mục ghim. Không có hạn mức tổng dung lượng theo byte. Nhiều ảnh lớn có thể tốn vài GB đĩa. Ảnh và tệp mặc định được ghi nhận. Tắt trong Cài đặt nếu cần. Thay đổi chỉ áp dụng cho các lần sao chép mới.
- DPAPI bảo vệ nội dung và thumbnail trên đĩa. Loại mục, ID, trạng thái ghim và lựa chọn cài đặt không mã hóa. Tạm dừng trước khi sao chép dữ liệu nhạy cảm. Không tự nhận diện hết mật khẩu hoặc OTP. Clipboard Windows và phần mềm khác có thể lưu bản sao riêng.
