# ClipVault 0.3.0 · Windows x64

Thoát bản cũ bằng Exit trên khay hệ thống rồi chạy ClipVault.exe. Nếu đã thiết lập tự khởi động từ thư mục cũ, tắt và bật lại trong Cài đặt để lưu đường dẫn mới. Ứng dụng chưa ký số. Tránh mở lại bản cũ trên cùng cơ sở dữ liệu vì bản cũ không biết các trường mới.

## Cách dùng

- Từ ô nhập, nhấn Alt + V. Dùng ↑ ↓ để chọn mục rồi nhấn F2 hoặc Chi tiết. Esc ẩn cửa sổ khi ô tìm kiếm đang có tiêu điểm.
- Tìm không dấu bằng cách gõ `lich hop` để tìm “Lịch họp”. Áp dụng cho văn bản, đường dẫn, nhãn và nội dung OCR. Có thể tìm cả chữ hoa, chữ thường và các tổ hợp dấu tiếng Việt.
- Trong Chi tiết, nhập tên bộ sưu tập và nhấn Lưu. Mỗi mục có một nhóm. Nhập tên khác để chuyển nhóm, xóa tên rồi lưu để bỏ nhóm. Xem danh sách trong Quy tắc hoặc tìm bằng `#du an`. Nhóm không tự bảo vệ mục khỏi giới hạn lịch sử, hãy ghim mục muốn giữ.
- Với văn bản, đặt từ gõ tắt như `chao` rồi Lưu. Mục này tự được ghim. Từ ứng dụng đích, nhấn Alt + V, nhập `;chao` rồi Enter. Có thể dùng `{{date}}`, `{{time}}` và `{{uuid}}` trong nội dung mẫu. Khi chọn từ lịch sử bình thường, ứng dụng giữ nội dung gốc. Gõ tắt hoạt động trong cửa sổ ClipVault, không thu phím trên toàn Windows. Xóa từ tắt không tự bỏ ghim.
- Ảnh → Chi tiết → Nhận dạng chữ. Nhấp tên ngôn ngữ để chuyển giữa Auto và các gói tiếng Việt hoặc tiếng Anh Windows hỗ trợ trên máy. Nhận dạng chạy cục bộ. Sao chép chữ để lấy kết quả. Kiểm tra các dấu tiếng Việt, tên và số liệu trước khi sử dụng.
- Chi tiết → Chép dưới dạng tệp. Ảnh xuất PNG, JSON hợp lệ xuất .json, văn bản nhiều dòng có dấu phẩy ở mỗi dòng xuất .csv, các nội dung còn lại xuất .txt UTF-8. Danh sách tệp xuất thành danh sách đường dẫn. Chuyển đến thư mục trong Explorer rồi Ctrl + V. Tệp gốc ở %USERPROFILE%\Downloads\ClipVault. Tên được đánh số, không ghi đè. Tệp xuất là bản thường, không mã hóa và không tự xóa khi xóa lịch sử.
- Xem trước mã trong Chi tiết. Tô màu từ khóa phổ biến, chuỗi, số và chú thích theo quy tắc đơn giản, giới hạn 250 dòng và 140 ký tự mỗi dòng. Bản dán vẫn đầy đủ.
- Quy tắc áp dụng cho các mục mới. Ba công tắc mặc định tắt gồm bỏ tham số theo dõi trong URL, định dạng JSON và phân nhóm theo loại. Quy tắc chỉ thay đổi nội dung lưu vào lịch sử, không sửa clipboard nguồn. Định dạng lại JSON có thể thay đổi thứ tự khóa hoặc gộp khóa trùng. Nhóm thủ công được giữ khi sao chép lại cùng nội dung.

## Dữ liệu

Bản này dùng tiếp %LOCALAPPDATA%\ClipVault\history.db, bổ sung bảng details. Tên bộ sưu tập, từ tắt và OCR lưu bằng DPAPI. Tiến trình cùng tài khoản Windows có thể đọc được dữ liệu. Bật Tạm dừng trước khi sao chép thông tin nhạy cảm. Không lưu mật khẩu vào từ tắt.

Xem Phase2.md để biết các phím tắt và giới hạn lưu ảnh, danh sách tệp, hàng đợi, gộp văn bản.
