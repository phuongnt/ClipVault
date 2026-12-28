# ClipVault

**Trình quản lý clipboard cho Windows x64 · Giao diện tiếng Việt và tiếng Anh**

[![Windows](https://github.com/phuongnt/ClipVault/actions/workflows/windows.yml/badge.svg)](https://github.com/phuongnt/ClipVault/actions/workflows/windows.yml) · [GPL-3.0-only](LICENSE) · [Code signing policy](packaging/README.md)

**Bản phát hành v0.4.0** · Mã nguồn trên main đã cập nhật lên 0.4.1. Gói MSIX trong CI dành cho kiểm thử và chưa được Microsoft Store ký.

**[Tải trực tiếp ClipVault.exe cho Windows x64 (15,23 MiB)](https://github.com/phuongnt/ClipVault/releases/download/v0.4.0/ClipVault.exe)** · [Ghi chú phát hành và SHA-256](https://github.com/phuongnt/ClipVault/releases/tag/v0.4.0)

Tải và chạy `ClipVault.exe`. Nếu đang dùng bản cũ, chọn **Exit** ở khay hệ thống trước. Bản EXE chưa ký số nên Windows có thể hiện cảnh báo.

Nhấn **Alt + V** ngay trong ô đang soạn để tìm lại văn bản, ảnh hoặc tệp đã sao chép. ClipVault hỗ trợ tìm tiếng Việt không dấu, dán nhiều mục theo thứ tự, nhận dạng chữ trên ảnh và xử lý văn bản bằng AI tùy chọn.

| Lịch sử và hàng đợi | Dịch sang tiếng Việt |
|---|---|
| ![Lịch sử clipboard với hai mục đã chọn](docs/screenshots/history.png) | ![Bản dịch mẫu](docs/screenshots/ai-result.png) |

Ảnh chụp từ giao diện ClipVault trên Windows với dữ liệu mẫu. Hai màn hình AI có nhãn Custom dùng máy chủ thử nghiệm trên máy và phản hồi mô phỏng. Địa chỉ trong ảnh chỉ dùng khi kiểm thử.

## Cài đặt từ mã nguồn

Cần Windows x64, [Rust stable](https://rustup.rs/) với toolchain MSVC, Visual Studio Build Tools có **Desktop development with C++** và Windows SDK có `rc.exe`. Mở PowerShell và chạy các lệnh sau.

```powershell
git clone https://github.com/phuongnt/ClipVault.git
cd ClipVault
cargo build --release --locked
.\target\release\clipvault.exe
```

Lần đầu Cargo cần mạng để tải thư viện. Bản tự biên dịch chưa ký số. Khi nâng cấp, chọn **Exit** ở khay hệ thống trước khi chạy bản mới. Nếu đổi vị trí EXE, tắt rồi bật lại tùy chọn khởi động cùng Windows. Tránh mở bản cũ trên cơ sở dữ liệu đã nâng cấp.

## Dùng thử trong một phút

1. Sao chép vài đoạn văn bản. Đặt con trỏ trong Notepad rồi nhấn **Alt + V**.
2. Gõ `lich hop` để tìm “Lịch họp”. Dùng ↑ ↓ và Enter để dán. Khi mở từ khay hệ thống, chọn mục sẽ chép vào clipboard.
3. Nhấn ★ để giữ mục lâu dài. Dùng **+** để xếp nhiều mục vào hàng đợi, sau đó nhấn **Ctrl + Alt + V** mỗi lần cần dán một mục.
4. Muốn gom nhiều đoạn thành một, nhấn **Alt + Shift + C**, sao chép lần lượt rồi nhấn lại tổ hợp đó. Chọn dấu phân cách trong Cài đặt.

| Phím | Tác dụng |
|---|---|
| Alt + V | Mở lịch sử từ ứng dụng đích |
| Esc | Ẩn bảng khi đang ở ô tìm kiếm |
| F2 | Xem chi tiết mục đã chọn |
| Alt + Shift + V | Dán chữ thuần từ clipboard hiện tại |
| Shift + Enter | Lấy chữ thuần hoặc đường dẫn từ mục lịch sử |
| Ctrl + Alt + V | Dán mục tiếp theo trong hàng đợi |
| Alt + Shift + C | Bắt đầu gom hoặc gộp các đoạn đã sao chép |
| Ctrl + Space | Mở AI cho mục đang chọn trong ClipVault |

## Công cụ và quy tắc

| Biến đổi một mục | Quy tắc khi lưu lịch sử |
|---|---|
| ![Công cụ xử lý chữ, JSON và liên kết](docs/screenshots/tools.png) | ![Quy tắc tự động và bộ sưu tập](docs/screenshots/rules.png) |

- Đổi hoa thường, cắt khoảng trắng, lọc dòng trùng, sắp xếp, định dạng hoặc thu gọn JSON. Xử lý JSON có thể đổi thứ tự khóa và gộp khóa trùng.
- Clean URL loại bỏ các tham số theo dõi như `utm_*`, `fbclid` và `gclid`. Có thể bật tự động làm sạch URL, định dạng JSON và phân nhóm theo loại.
- Chọn FIFO để dán mục đầu tiên trước hoặc LIFO để lấy mục mới thêm trước. Hàng đợi và trạng thái tạm dừng chỉ tồn tại trong phiên.

## Bộ sưu tập, mẫu văn bản và xuất tệp

| Gõ tắt và bộ sưu tập | Xem trước mã nguồn |
|---|---|
| ![Gán từ tắt cv cho ghi chú trong nhóm Dự án](docs/screenshots/snippets.png) | ![Xem trước mã nguồn và xuất tệp](docs/screenshots/detail.png) |

Trong **Chi tiết**, lưu tên nhóm rồi tìm bằng `#du an`. Mỗi mục thuộc một nhóm. Hãy ghim mục cần giữ. Với văn bản, lưu từ tắt `cv` rồi gõ `;cv` trong ô tìm kiếm và nhấn Enter. Mục có từ tắt được ghim tự động. Mẫu hỗ trợ `{{date}}`, `{{time}}` và `{{uuid}}` khi gọi bằng từ tắt.

**Chép dưới dạng tệp** tạo PNG, JSON, CSV hoặc TXT tùy nội dung. Mở thư mục đích trong Explorer và nhấn Ctrl + V. Bản xuất tại `%USERPROFILE%\Downloads\ClipVault` không mã hóa và vẫn còn sau khi xóa lịch sử.

## OCR và cài đặt

| Nhận dạng chữ trên ảnh | Tùy chọn ứng dụng |
|---|---|
| ![Chọn ngôn ngữ và chạy OCR](docs/screenshots/ocr.png) | ![Ngôn ngữ, khởi động, lưu ảnh và thứ tự dán](docs/screenshots/settings.png) |

Chọn ảnh → **Chi tiết** → **Nhận dạng chữ**. Windows OCR chạy trên máy với các gói ngôn ngữ đã cài. Dùng Auto hoặc chọn tiếng Việt, tiếng Anh nếu có. Kiểm tra tên riêng và số liệu trước khi sao chép. Có thể tìm lại văn bản OCR hoặc mở nó trong bảng AI.

## AI qua Cloud API hoặc máy cục bộ

| Cấu hình dịch vụ | Xem lại nội dung trước khi gửi |
|---|---|
| ![Cấu hình OpenAI với ô khóa trống](docs/screenshots/ai-settings.png) | ![Các thao tác viết lại và dịch văn bản](docs/screenshots/ai-input.png) |

AI ban đầu tắt. **OpenAI** là lựa chọn mặc định. ClipVault không tải hoặc chạy model và không tự chuyển nhà cung cấp.

1. Mở **Alt + V → AI → Thiết lập**. Chọn OpenAI, Gemini, OpenRouter hoặc dịch vụ cục bộ. Nhập Model ID và API key riêng nếu cần.
2. Với Ollama hoặc LM Studio, khởi động máy chủ và nạp model trước. Địa chỉ mặc định lần lượt là `http://127.0.0.1:11434/v1` và `http://127.0.0.1:1234/v1`. Custom nhận URL gốc tương thích OpenAI Chat Completions.
3. Bật AI, lưu cấu hình và **Thử kết nối**. Thao tác này gửi câu mẫu và có thể tính phí.
4. Chọn thao tác, kiểm tra nội dung và nhà cung cấp rồi bấm **Gửi**. Dịch vụ cloud có thể tính phí và lưu yêu cầu. Nút Dừng không đảm bảo hủy chi phí.

| Phím toàn hệ thống | Thao tác mặc định |
|---|---|
| Ctrl + Alt + E | Viết lại bằng tiếng Anh |
| Ctrl + Alt + T | Dịch sang tiếng Việt |
| Ctrl + Alt + G | Sửa ngữ pháp |
| Ctrl + Alt + S | Tóm tắt |
| Ctrl + Alt + Space | Mở AI ở chế độ viết lại |

Các phím này thử sao chép vùng chọn bằng Ctrl + C, làm thay đổi clipboard Windows và mở bản xem trước. Nhập `-----` trong thiết lập để tắt cả năm phím. Bảng AI còn hỗ trợ dịch sang tiếng Anh và chỉ dẫn tùy chỉnh. Giới hạn đầu vào 64 KiB, chỉ dẫn 4 KiB và kết quả 256 KiB.

## Dữ liệu và quyền riêng tư

- SQLite lưu lịch sử tại `%LOCALAPPDATA%\ClipVault\history.db`. Windows DPAPI bảo vệ nội dung, ảnh thu nhỏ, nhãn, OCR và khóa API. Tiến trình cùng tài khoản Windows có thể giải mã. Một số metadata như loại mục và trạng thái ghim vẫn đọc được.
- Giữ tối đa 500 mục chưa ghim cùng các mục đã ghim. Ảnh tối đa 16 MiB mỗi định dạng và 16.777.216 pixel. Nhiều ảnh có thể tốn vài GB. Tắt lưu ảnh hoặc danh sách tệp trong Cài đặt để áp dụng cho các lần sao chép mới.
- Danh sách tệp lưu tối đa 512 đường dẫn, không lưu nội dung tệp hay thao tác Cut. Di chuyển tệp gốc có thể làm thao tác dán thất bại. Văn bản không giữ định dạng rich text.
- **Tạm dừng trước khi sao chép mật khẩu, OTP hoặc khóa API.** Windows và ứng dụng khác có thể lưu bản sao. Kiểm tra nội dung trước khi gửi AI vì cảnh báo tự động có thể bỏ sót bí mật.

## Kiểm thử và phát triển

ClipVault dùng Rust, Slint, SQLite và API Windows. WinHTTP xử lý yêu cầu AI. Chạy kiểm tra từ thư mục dự án trên Windows.

```powershell
cargo fmt --check
cargo test --release --locked
cargo clippy --release --locked --all-features --no-deps -- -D warnings
cargo run --release --locked --features preview -- --preview
```

Lệnh cuối tạo ảnh giao diện bằng cơ sở dữ liệu mẫu trong RAM. Ảnh xuất ra `preview.png` và `target/`. Thêm `--ai-test` sau `--preview` để chạy kịch bản AI mô phỏng.

## Hướng dẫn chi tiết

- [Build Windows, đóng gói MSIX và cấu hình SignPath](packaging/README.md)

- [Lịch sử, định dạng và hàng đợi](Phase2.md)
- [Bộ sưu tập, gõ tắt, OCR và xuất tệp](Phase3.md)
- [Cấu hình AI, quản lý khóa và xử lý lỗi API](Phase4.md)
