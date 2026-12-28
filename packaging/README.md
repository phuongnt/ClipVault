# Phát hành ClipVault cho Windows x64

[Windows CI](https://github.com/phuongnt/ClipVault/actions/workflows/windows.yml) kiểm tra mã Rust và tạo gói thử nghiệm. Bản tải công khai v0.4.0 chưa có chữ ký. Dự án chưa được SignPath Foundation cấp chứng chỉ hoặc Microsoft Store chứng nhận.

## Code signing policy

- [phuongnt](https://github.com/phuongnt) là chủ repo và đầu mối duyệt mã, bản dựng và yêu cầu ký. Người đóng góp gửi pull request. Quyền ký thực tế phụ thuộc cấu hình tài khoản SignPath sau xét duyệt.
- Chỉ yêu cầu ký EXE do workflow dựng từ mã ClipVault khi đẩy tag khớp phiên bản Cargo. Đối chiếu thay đổi, nguồn build và phiên bản trước khi phê duyệt thủ công. PR và thao tác chạy thủ công chỉ tạo gói kiểm thử.
- Job phát hành phụ thuộc vào xác minh Authenticode, tên chủ thể chứng chỉ và dấu thời gian. Khi thiếu cấu hình hoặc không xác minh được, quy trình dừng. Không có bước phát hành thay thế bằng EXE chưa ký.
- [Quyền riêng tư](../README.md#dữ-liệu-và-quyền-riêng-tư) · Lịch sử và OCR xử lý cục bộ. Thử kết nối gửi câu mẫu. Khi người dùng bấm Gửi, nội dung và chỉ dẫn được chuyển đến dịch vụ đã chọn. Xem chính sách [OpenAI](https://openai.com/policies/privacy-policy/), [Google](https://policies.google.com/privacy), [OpenRouter](https://openrouter.ai/privacy) hoặc nhà cung cấp đã cấu hình trước khi gửi. Dịch vụ local có thể có cấu hình mạng riêng.
- Mã ClipVault dùng [GPL-3.0-only](../LICENSE). Các thư viện giữ giấy phép riêng.

## Kiểm thử bản dựng

Dùng PowerShell 7 tại thư mục gốc, Rust stable MSVC x64, Visual Studio Build Tools C++ và Windows SDK.

```powershell
cargo fmt --check
cargo test --release --locked
cargo clippy --release --locked --all-features --no-deps -- -D warnings
cargo build --release --locked
./packaging/package.ps1
Get-Content dist/0.4.1/SHA256SUMS
Get-FileHash dist/0.4.1/ClipVault.exe,dist/0.4.1/*.msix
```

Đối chiếu từng SHA-256 với danh sách cùng bản dựng. MakeAppx kiểm tra manifest, đóng gói, giải nén và so sánh EXE. Script từ chối bản preview, sai phiên bản hoặc sai tên sản phẩm. CI lưu gói chưa ký trong artifact **windows-x64-unsigned**. Không dùng checksum của gói này cho EXE đã ký.

## SignPath

1. [Đăng ký SignPath Foundation](https://signpath.org/apply.html) và xem [điều kiện](https://signpath.org/terms.html). Sau khi được duyệt, cập nhật thông tin đơn vị cấp chữ ký trên trang này theo yêu cầu của chương trình. Xác nhận vai trò và bật MFA.
2. Kết nối GitHub và giới hạn quyền ứng dụng SignPath cho repo ClipVault. Dùng [signpath.xml](signpath.xml) làm cấu hình artifact ZIP có một tệp clipvault.exe. Kiểm tra cấu hình trên SignPath trước lần ký đầu. Giới hạn nguồn cho workflow Windows của repo này và tag phát hành được bảo vệ. Yêu cầu phê duyệt thủ công.
3. Trong Settings → Secrets and variables → Actions, đặt **secret** `SIGNPATH_API_TOKEN` cho tài khoản dịch vụ chỉ được gửi yêu cầu ký. Không dán token vào issue, log, chat hay tệp mã nguồn.
4. Đặt các **variables** sau theo thông tin do SignPath cấp.

| Biến | Giá trị |
|---|---|
| SIGNPATH_ORGANIZATION_ID | ID tổ chức |
| SIGNPATH_PROJECT_SLUG | Slug dự án |
| SIGNPATH_POLICY | Slug chính sách phát hành |
| SIGNPATH_ARTIFACT | Slug cấu hình artifact |
| SIGNPATH_SUBJECT | Toàn bộ Subject của chứng chỉ đã xác minh với nhà cung cấp |

5. Sau khi xác nhận CI, cấu hình và quyền, đẩy tag dạng `vX.Y.Z` tương ứng Cargo.toml. Theo dõi job sign, duyệt trong SignPath rồi kiểm tra release và SHA256SUMS. Không dùng lại tag cũ. Chữ ký không bảo đảm SmartScreen bỏ cảnh báo ngay.

## MSIX và Microsoft Store

Gói mặc định có identity ClipVault.Local, Windows 10 build 19041 trở lên, x64. Gói chưa ký không dùng để cài trực tiếp cho khách hàng. Developer Mode cho phép kiểm thử bằng cách đăng ký AppxManifest.xml trong thư mục giải nén mà script in ra. Thoát bản portable trước. Bản đóng gói dùng StartupTask thay cho khóa Run. Dữ liệu có thể được Windows chuyển hướng theo gói, nên hãy sao lưu lịch sử trước khi chuyển kênh hoặc gỡ cài đặt.

Đặt trước tên ứng dụng tại Partner Center. Sao chép chính xác Package/Identity/Name, Publisher và PublisherDisplayName vào các biến STORE_NAME, STORE_PUBLISHER và STORE_DISPLAY. Với CI, đặt ở GitHub Actions Variables rồi chạy workflow thủ công. Với PowerShell, đặt biến môi trường tương ứng và chạy `./packaging/package.ps1 -Store`. Chữ số cuối phiên bản gói luôn là 0.

Đối chiếu thông tin nhà phát hành, kiểm thử trên Windows sạch, chuẩn bị chính sách riêng tư, ảnh chụp và giải trình runFullTrust cho ứng dụng desktop truy cập clipboard, phím tắt và khay hệ thống. Nộp gói đúng identity cho Partner Center xét duyệt. Microsoft ký gói khi phân phối qua Store. Luồng này độc lập với ký EXE portable.
