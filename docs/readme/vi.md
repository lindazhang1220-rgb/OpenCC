# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · **Tiếng Việt** · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**Tăng tốc nhận dạng giọng nói và dịch phụ đề cục bộ bằng CPU trên Windows.**

OpenCC tích hợp mô hình cục bộ vào AutoSubs, Subtitle Edit và Buzz. Bạn có thể tạo và dịch phụ đề trên máy Windows không có GPU rời.

OpenCC chép lời từ tệp đa phương tiện và dịch phụ đề ngay trên thiết bị. Bản xem trước hiển thị 20 mục phụ đề mỗi trang và cho phép chuyển thẳng đến một mã thời gian. Từ trang bất kỳ, bạn có thể gửi hoặc lưu toàn bộ rãnh phụ đề đã chọn.

## Tăng tốc bằng CPU trên Windows

Trên cùng Intel Core i7-14700KF, OpenCC giảm RTF suy luận gốc từ 47,20% đến 70,83% ở mười cấu hình nhận dạng giọng nói đã tối ưu so với các bộ máy gốc. Khi dịch bằng CPU, RTF giảm 22,89% với HY-MT2 1.8B và 21,87% với Index-Translate 2B.

| Mô hình | Backend | Bộ máy gốc | RTF gốc | RTF OpenCC | Mức cải thiện RTF |
| --- | --- | --- | ---: | ---: | ---: |
| Qwen3-ASR 1.7B | CPU | audio.cpp | 0.373154 | 0.108864 | +70.83% |
| GigaAM v3 | CPU | transcribe.cpp | 0.035065 | 0.011162 | +68.17% |
| Orukeet | CPU | NeMo-Speech.cpp | 0.044012 | 0.015038 | +65.83% |
| Qwen3-ASR 0.6B | CPU | audio.cpp | 0.232670 | 0.080140 | +65.56% |
| Whisper large-v3-turbo | CPU | whisper.cpp | 0.329879 | 0.118263 | +64.15% |
| Fun-ASR-Nano | CPU | audio.cpp | 0.244341 | 0.089762 | +63.26% |
| Cohere general | CPU | transcribe.cpp | 0.119428 | 0.049544 | +58.52% |
| Canary 1B v2 | CPU | transcribe.cpp | 0.071845 | 0.036601 | +49.06% |
| SenseVoice-Small | CPU | audio.cpp | 0.020381 | 0.010436 | +48.80% |
| Cohere Arabic | CPU | transcribe.cpp | 0.130701 | 0.069014 | +47.20% |
| HY-MT2 1.8B | CPU | llama.cpp | 0.201076 | 0.155043 | +22.89% |
| Index-Translate 2B | CPU | llama.cpp | 0.224440 | 0.175348 | +21.87% |

Với cùng dữ liệu đầu vào, RTF thấp hơn nghĩa là suy luận nhanh hơn. Thời gian nạp mô hình được đo riêng. [Kết quả đầy đủ và phương pháp đo](../benchmarks.md)

## Tải xuống

Hãy cài ứng dụng chủ từ nhà phát hành trước. Sau đó tải trình cài đặt OpenCC để thêm plugin. Trình cài đặt chỉ chứa các thành phần của OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · Hãy cài ứng dụng Buzz chính thức trước, rồi thiết lập kết nối OpenCC cục bộ.

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[Bản phát hành để tải xuống](https://github.com/lindazhang1220-rgb/OpenCC/releases) · Giá trị kiểm tra SHA-256 của bộ cài nằm trên trang phát hành.

## Cài đặt và sử dụng

1. Thoát ứng dụng chủ, mở trình cài đặt OpenCC rồi làm theo hướng dẫn.
2. Chọn tệp, bắt đầu xử lý rồi xem trước kết quả. Trong Subtitle Edit, gửi kết quả đến trình chỉnh sửa đang mở để có thể hoàn tác hoặc lưu thành tệp riêng. Trong AutoSubs, gửi về cửa sổ ban đầu hoặc lịch sử chép lời.
3. Để gỡ phần bổ trợ, khôi phục ứng dụng chủ bằng công cụ bảo trì OpenCC trên Windows hoặc trình cài đặt trên macOS. Phụ đề và bộ nhớ đệm mô hình được giữ lại.

Trong Buzz 1.4.5, hãy mở OpenCC từ thanh công cụ rồi lưu kết quả vào lịch sử Buzz. Buzz 1.4.3–1.4.4 dùng kết nối cục bộ. [Buzz](../../integrations/buzz-local/)

## Ảnh chụp màn hình

![Cài đặt nhận dạng và dịch](../screenshots/opencc-model-selection.png)

![Xem trước phụ đề](../screenshots/opencc-subtitle-preview.png)

## Mô hình và hiệu năng

- **Nhận dạng giọng nói** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Dịch phụ đề** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 hỗ trợ CPU và NVIDIA CUDA. Apple Silicon dùng Metal. Bảng ghi cấu hình của từng mô hình, công cụ suy luận gốc, dữ liệu đầu vào, thời gian và lệnh tái tạo phép đo. [Mô hình và kết quả đo](../benchmarks.md)

Trọng số mô hình có thể được tải khi sử dụng lần đầu.

## Biên dịch giao diện

Biên dịch giao diện OpenCC trên nền tảng tương ứng. Bộ máy suy luận được cung cấp dưới dạng thư viện SDK đã biên dịch.

```sh
npm ci --no-audit --no-fund
node build/current.mjs --component list
```

**Windows x64**

```powershell
node build/current.mjs --component windows-ui --execute
```

**Apple Silicon macOS**

```sh
node build/current.mjs --component macos-ui --execute
```

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [Tiếng Việt](../releases/v1.0.0/vi.md)

## Mã nguồn và giấy phép

Mã nguồn do OpenCC phát triển dùng giấy phép Apache-2.0. Ứng dụng chủ, các thành phần phụ thuộc và trọng số mô hình tuân theo điều khoản riêng. [Hướng dẫn biên dịch](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Thông báo bên thứ ba](../../THIRD_PARTY_NOTICES.md) · [Điều khoản mô hình](../../MODEL-WEIGHTS.md)
