# OpenCC 1.0.0

OpenCC chép lời từ tệp đa phương tiện và dịch phụ đề ngay trên thiết bị. Bản xem trước hiển thị 20 mục phụ đề mỗi trang và cho phép chuyển thẳng đến một mã thời gian. Từ trang bất kỳ, bạn có thể gửi hoặc lưu toàn bộ rãnh phụ đề đã chọn.

[English](../../../RELEASE-v1.0.0.md)

## Tải xuống

Hãy cài ứng dụng chủ từ nhà phát hành trước. Sau đó tải trình cài đặt OpenCC để thêm plugin. Trình cài đặt chỉ chứa các thành phần của OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- SHA-256 · `SHA256SUMS.txt`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.2–1.4.5 · Hãy cài ứng dụng Buzz chính thức trước, rồi thiết lập kết nối OpenCC cục bộ.

Trình cài đặt cho Apple Silicon cần macOS 15 trở lên. Một số thư viện suy luận tải theo nhu cầu cần macOS 26 trở lên.

## Cài đặt và sử dụng

1. Thoát ứng dụng chủ, mở trình cài đặt OpenCC rồi làm theo hướng dẫn.
2. Chọn tệp, bắt đầu xử lý rồi xem trước kết quả. Trong Subtitle Edit, gửi kết quả đến trình chỉnh sửa đang mở để có thể hoàn tác hoặc lưu thành tệp riêng. Trong AutoSubs, gửi về cửa sổ ban đầu hoặc lịch sử chép lời.
3. Để gỡ phần bổ trợ, khôi phục ứng dụng chủ bằng công cụ bảo trì OpenCC trên Windows hoặc trình cài đặt trên macOS. Phụ đề và bộ nhớ đệm mô hình được giữ lại.

## Mô hình và hiệu năng

- **Nhận dạng giọng nói** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Dịch phụ đề** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 hỗ trợ CPU và NVIDIA CUDA. Apple Silicon dùng Metal. Bảng ghi cấu hình của từng mô hình, công cụ suy luận gốc, dữ liệu đầu vào, thời gian và lệnh tái tạo phép đo. [Mô hình và kết quả đo](../../benchmarks.md)

## Mã nguồn và giấy phép

Mã nguồn do OpenCC phát triển dùng giấy phép Apache-2.0. Ứng dụng chủ, các thành phần phụ thuộc và trọng số mô hình tuân theo điều khoản riêng. [Hướng dẫn biên dịch](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [Thông báo bên thứ ba](../../../THIRD_PARTY_NOTICES.md) · [Điều khoản mô hình](../../../MODEL-WEIGHTS.md)

