# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · **Tiếng Việt** · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC là ứng dụng máy tính tạo phụ đề có mã thời gian. Bạn có thể mở trực tiếp hoặc từ trình chỉnh sửa hay trình phát tương thích. Sau khi tải mô hình, các tệp cục bộ được xử lý trên thiết bị.

<table>
  <tbody>
    <tr>
      <td align="center" width="116"><a href="https://github.com/tmoroney/auto-subs"><img src="../host-icons/autosubs.png" width="44" height="44" alt=""><br>AutoSubs</a></td>
      <td align="center" width="116"><a href="https://github.com/SubtitleEdit/subtitleedit"><img src="../host-icons/subtitle-edit.png" width="44" height="44" alt=""><br>Subtitle&nbsp;Edit</a></td>
      <td align="center" width="116"><a href="https://github.com/chidiwilliams/buzz"><img src="../host-icons/buzz.png" width="44" height="44" alt=""><br>Buzz</a></td>
      <td align="center" width="116"><a href="https://github.com/TypesettingTools/Aegisub"><img src="../host-icons/aegisub.png" width="44" height="44" alt=""><br>Aegisub</a></td>
    </tr>
    <tr>
      <td align="center" width="116"><a href="https://www.videolan.org/vlc/"><img src="../host-icons/vlc.png" width="44" height="44" alt=""><br>VLC</a></td>
      <td align="center" width="116"><a href="https://potplayer.tv/"><img src="../host-icons/potplayer.png" width="44" height="44" alt=""><br>PotPlayer</a></td>
      <td align="center" width="116"><a href="https://github.com/iina/iina"><img src="../host-icons/iina.png" width="44" height="44" alt=""><br>IINA</a></td>
      <td></td>
    </tr>
  </tbody>
</table>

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

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## Cài đặt

### Windows x64

Chạy EXE trên Windows x64. Sau khi cài đặt, mở OpenCC từ menu Start hoặc từ ứng dụng tương thích.

### macOS 26 · Apple Silicon

Trên Mac dùng chip Apple và macOS 26, mở DMG arm64 rồi mở OpenCC Setup. Sau khi cài đặt, mở OpenCC từ Applications.

Trình cài đặt tự phát hiện ứng dụng đã cài. Lưu công việc và đóng ứng dụng khi được nhắc. Nếu cài thêm ứng dụng sau này, chọn Scan for hosts.

**Open Anyway** · Trước hết, thử mở ứng dụng. Nếu macOS chặn, bấm Done để đóng cảnh báo. Mở menu Apple → System Settings → Privacy & Security và cuộn xuống Security. Bấm Open Anyway cạnh OpenCC Setup hoặc OpenCC, rồi xác nhận. Nếu hệ thống yêu cầu, nhập mật khẩu đăng nhập Mac trong hộp thoại macOS và bấm OK. Nếu nút không xuất hiện, hãy thử mở lại ứng dụng. [Apple Support](https://support.apple.com/en-us/102445)

## Tạo phụ đề

Chọn tệp cục bộ hay dán URL được hỗ trợ. Kiểm tra ngôn ngữ nói, mô hình đề xuất và sao chất lượng, tốc độ rồi bấm Generate. Tiến trình hiển thị tài nguyên đang tải. Khi đủ tài nguyên, tệp cục bộ có thể xử lý ngoại tuyến.

## Gửi và lưu

Chọn Receiving window phía trên danh sách, rồi bấm Send to host. Nếu mở từ ứng dụng, cửa sổ gốc được chọn trước. Nếu mở trực tiếp, ứng dụng đích phải mở đúng đường dẫn tệp, kể cả bản gốc tải từ URL. Dùng Save as a new subtitle file để lưu SRT riêng. Khi dùng URL, hãy sao chép đường dẫn của tệp đã tải trong mục phương tiện đầu vào và mở chính tệp đó trong ứng dụng nhận.

![OpenCC 1.1.0 · Xem trước nội dung và thời gian](../screenshots/opencc-1.1.0-result-preview.png)

## Dùng trong ứng dụng khác

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[Hướng dẫn sử dụng · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## Khắc phục sự cố

Nếu thiếu cửa sổ, kiểm tra kết nối và đường dẫn. Để gửi tới Buzz, hãy mở cửa sổ lịch sử của Buzz. Có thể xuất SRT hoặc tạo kết quả mới cho cửa sổ khác.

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
