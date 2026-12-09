# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · **Tiếng Việt** · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC là ứng dụng máy tính tạo phụ đề có mã thời gian. Bạn có thể mở trực tiếp hoặc từ trình chỉnh sửa hay trình phát tương thích. Sau khi tải mô hình, các tệp cục bộ được xử lý trên thiết bị.

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/vi/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/vi/macos.html) · [OpenCC 1.3.0 Hướng dẫn sử dụng](https://lindazhang1220-rgb.github.io/OpenCC/vi/)

## Tăng tốc bằng CPU trên Windows

Tốc độ xử lý ngoại tuyến tính theo bội số thời gian thực. **35,5×** nghĩa là xử lý 35,5 giây âm thanh trong một giây suy luận gốc. Windows dùng i7-14700KF và RTX 4090. Mac dùng Apple M5.

### Nhận dạng giọng nói

| | Qwen3-ASR 0.6B | Qwen3-ASR 1.7B | Orukeet | Whisper large-v3 | Whisper large-v3-turbo |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **12,6×†** | **9,2×†** | **67,2×†** | **2,3×†** | **8,6×†** |
| Windows CUDA | 47,8×† | 34,9×† | 77,7×† | 21,3×† | 39,4×† |
| Mac Metal | 23,2×† | 11,8×† | 78,9×† | 8,1×† | 23,3×† |

| | Canary 1B v2 | Cohere general | Cohere Arabic | SenseVoice-Small | GigaAM v3 |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **27,4×†** | **20,2×†** | **14,7×†** | **99,2×†** | **90,0×†** |
| Windows CUDA | 27,8×† | 23,1×† | 33,1×† | — | 82,5×† |
| Mac Metal | 36,8×† | 46,6×† | 41,9×† | — | 207,4×† |

| | Fun-ASR-Nano | Parakeet TDT 0.6B v3 | Rumble-2-Flash 0.5B | Fluid Speech Pro | Hojo ASR v1.5 |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **11,4×†** | **56,9×†** | **35,5×** | **28,4×** | **2,4×** |
| Windows CUDA | — | 82,4×† | 139,2× | 322,0× | 42,6× |
| Mac Metal | — | 65,8×† | 64,7× | 220,5× | 6,1× |

### Dịch giọng nói trực tiếp

| | Index-Echo S2TT 2B | Index-Echo S2TT 9B |
| --- | ---: | ---: |
| **Windows CPU** | **3,0×** | **0,82×** |
| Windows CUDA | 39,1× | 12,6× |
| Mac Metal | 6,4× | 2,0× |

### Dịch phụ đề

| | Index-Translate 2B | Index-Translate 9B | Hy-MT2 1.8B | Hy-MT2 7B | TranslateGemma 4B | TranslateGemma 12B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **6,0×†** | **1,9×†** | **6,6×†** | **1,2×†** | — | — |
| Windows CUDA | 45,6×† | 30,6×† | 46,9×† | 22,9×† | 33,0×† | 21,4×† |
| Mac Metal | 18,7×† | 7,3×† | 19,7×† | 5,3×† | 9,2×† | 4,3×† |

| | Hy-MT3 1.8B | Hy-MT3 7B | PLaMo 3 Translate 0.8B | PLaMo 3 Translate 2B | Index-NativeLong 9B v1.1 |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **7,0×** | **1,9×** | **17,7×** | **5,7×** | **1,2×** |
| Windows CUDA | 65,4× | 29,5× | 145,7× | 74,8× | 24,9× |
| Mac Metal | 15,1× | 4,2× | 35,1× | 12,7× | 3,2× |

### Tách các rãnh âm thanh

| | B400 | B62 | BS-Karaoke + BS-SW |
| --- | ---: | ---: | ---: |
| **Windows CPU** | **7,9×** | **2,5×** | **0,94×** |
| Windows CUDA | — | — | — |
| Mac Metal | 8,4× | — | — |

† chỉ kết quả gọi suy luận gốc lưu trữ từ OpenCC 1.0.0. — nghĩa là chưa có số đo công khai. Dịch phụ đề lấy khoảng thời gian của phụ đề gốc làm mốc.

[Đầu vào, phương pháp đo và so sánh bộ máy](../benchmarks.md#offline-throughput)

<table>
  <tbody>
    <tr>
      <td align="center" width="116"><a href="https://github.com/tmoroney/auto-subs"><img src="../host-icons/autosubs.png" width="44" height="44" alt=""><br>AutoSubs</a></td>
      <td align="center" width="116"><a href="https://github.com/SubtitleEdit/subtitleedit"><img src="../host-icons/subtitle-edit.png" width="44" height="44" alt=""><br>Subtitle&nbsp;Edit</a></td>
      <td align="center" width="116"><a href="https://github.com/chidiwilliams/buzz"><img src="../host-icons/buzz.png" width="44" height="44" alt=""><br>Buzz</a></td>
    </tr>
    <tr>
      <td align="center" width="116"><a href="https://github.com/TypesettingTools/Aegisub"><img src="../host-icons/aegisub.png" width="44" height="44" alt=""><br>Aegisub</a></td>
      <td align="center" width="116"><a href="https://www.videolan.org/vlc/"><img src="../host-icons/vlc.png" width="44" height="44" alt=""><br>VLC</a></td>
      <td align="center" width="116"><a href="https://potplayer.tv/"><img src="../host-icons/potplayer.png" width="44" height="44" alt=""><br>PotPlayer</a></td>
    </tr>
    <tr>
      <td align="center" width="116"><a href="https://github.com/iina/iina"><img src="../host-icons/iina.png" width="44" height="44" alt=""><br>IINA</a></td>
      <td align="center" width="116"><a href="https://github.com/stemdeckapp/stemdeck"><img src="../host-icons/stemdeck.png" width="44" height="44" alt=""><br>StemDeck</a></td>
      <td align="center" width="116"><a href="https://github.com/audacity/audacity"><img src="../host-icons/audacity.png" width="44" height="44" alt=""><br>Audacity</a></td>
    </tr>
  </tbody>
</table>

## Tải xuống

[OpenCC 1.3.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.3.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

## Cài đặt

Khi mở trình cài đặt OpenCC, hãy chọn ngôn ngữ cài đặt. Ngôn ngữ hệ thống được chọn sẵn nếu có hỗ trợ.

### Windows x64

Chạy EXE trên Windows x64. Sau khi cài đặt, mở OpenCC từ menu Start hoặc từ ứng dụng tương thích.

### macOS 26 · Apple Silicon

Trên Mac dùng chip Apple và macOS 26, mở DMG arm64 rồi mở OpenCC Setup. Sau khi cài đặt, mở OpenCC từ Applications.

**Open Anyway**

Trước hết, thử mở ứng dụng. Nếu macOS chặn, bấm Done để đóng cảnh báo. Mở menu Apple → System Settings → Privacy & Security và cuộn xuống Security. Bấm Open Anyway cạnh OpenCC Setup hoặc OpenCC, rồi xác nhận. Nếu hệ thống yêu cầu, nhập mật khẩu đăng nhập Mac trong hộp thoại macOS và bấm OK. Nếu nút không xuất hiện, hãy thử mở lại ứng dụng.

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## Tạo phụ đề

Độ chính xác và tốc độ được chấm từ 0 đến 5. Điểm hiển thị hai chữ số thập phân.

Chọn tệp cục bộ hay dán URL được hỗ trợ. Kiểm tra ngôn ngữ nói, mô hình đề xuất và sao chất lượng, tốc độ rồi bấm Generate. Tiến trình hiển thị tài nguyên đang tải. Khi đủ tài nguyên, tệp cục bộ có thể xử lý ngoại tuyến.

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## Gửi và lưu

Chọn Receiving window phía trên danh sách, rồi bấm Send to host. Nếu mở từ ứng dụng, cửa sổ gốc được chọn trước. Nếu mở trực tiếp, ứng dụng đích phải mở đúng đường dẫn tệp, kể cả bản gốc tải từ URL. Dùng Save as a new subtitle file để lưu SRT riêng. Khi dùng URL, hãy sao chép đường dẫn của tệp đã tải trong mục phương tiện đầu vào và mở chính tệp đó trong ứng dụng nhận.

![OpenCC · Xem trước nội dung và thời gian](../screenshots/opencc-1.1.0-result-preview.png)

**Tìm hiểu OpenCC 1.3.0 trong 61 giây**

https://github.com/user-attachments/assets/7d721958-1e18-471e-bf84-3e7bb7f31aa7

## Tin mới

**[1.3.0](../RELEASE-v1.3.0.md)** · **Dịch giọng nói trực tiếp**

Mở tệp hoặc URL được hỗ trợ. Chọn chép lời và dịch, đặt ngôn ngữ nguồn là tiếng Trung và chọn mô hình chép lời Index-Echo S2TT 2B hoặc 9B. Chọn tiếng Anh, Nhật hoặc Tây Ban Nha. Echo làm cả hai việc nên mục chọn mô hình dịch sẽ ẩn đi.

Chọn phụ đề song ngữ rồi bắt đầu. Kiểm tra từng cặp trước khi lưu SRT hoặc gửi đến ứng dụng đích. Hai dòng có cùng thời điểm bắt đầu và kết thúc.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/vi/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/vi/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **Phụ đề song ngữ**. Chọn chép lời và dịch, sau đó chọn phụ đề song ngữ trong phần nội dung kết quả. Mỗi câu gốc và bản dịch dùng chung mốc thời gian. Gửi kết quả tới cửa sổ đã chọn hoặc lưu thành tệp SRT mới.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Phụ đề song ngữ">

**[1.2.1](../RELEASE-v1.2.1.md)** Tách âm thanh từ tệp cục bộ hoặc URL được hỗ trợ thành bảy rãnh bằng B400, B62 hoặc Ensemble. Xuất các rãnh đã chọn sang WAV hoặc gửi tới StemDeck hay Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/vi/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/vi/macos.html#stem-separation)

## Dùng trong ứng dụng khác

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/vi/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/vi/macos.html#autosubs)

Mở nội dung và bấm OpenCC trên thanh trên cùng. Gửi về cửa sổ gốc, lưu và mở lại từ lịch sử.

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/vi/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/vi/macos.html#subtitle-edit)

Mở video rồi chọn lệnh OpenCC ở menu trên cùng. Gửi về tài liệu, kiểm tra các dòng, lưu và mở lại SRT.

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/vi/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/vi/macos.html#buzz)

Bấm OpenCC trên thanh công cụ và chọn tệp nếu cần. Gửi và lưu vào lịch sử Buzz. Nhấp đúp bản ghi để mở hoặc xuất SRT.

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/vi/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/vi/macos.html#aegisub)

Mở video qua Video → Open Video rồi dùng menu OpenCC. Gửi về tài liệu hiện tại, lưu và mở lại ASS.

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/vi/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/vi/macos.html#vlc)

Dùng menu OpenCC và xem phụ đề trong lúc phát sau khi gửi. Khi mở lại, tải SRT đã lưu bằng menu phụ đề nếu cần.

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/vi/windows.html#potplayer)

Nhấp chuột phải và chọn Subtitles → Subtitle Searching → Search Subtitles on OpenCC. Gửi, kiểm tra khi phát và mở lại cùng tệp SRT.

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/vi/macos.html#iina)

Dùng menu OpenCC, gửi rồi kiểm tra phụ đề khi phát. Mở lại cùng video để khôi phục rãnh hoặc xuất SRT riêng.

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/vi/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/vi/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/vi/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/vi/macos.html#stem-separation)

## Cài đặt OpenCC

Chọn biểu tượng bánh răng ở góc trên bên phải. Tiêu đề cài đặt hiển thị OpenCC 1.3.0.

- Chọn ngôn ngữ giao diện hoặc dùng ngôn ngữ của ứng dụng chủ hay hệ thống. Giao diện theo chủ đề hệ thống.
- Chọn Tự động, Hugging Face hoặc ModelScope. Mỗi thư mục mô hình lưu nguồn riêng. Thư mục mới dùng Tự động.
- Chọn thư mục mô hình rồi mở lại OpenCC. Tệp hiện có vẫn ở vị trí cũ. Thư mục trống có thể cần tải lại mô hình và công cụ đa phương tiện.
- Chọn thư mục mở đầu khi lưu tệp phụ đề mới. Thay đổi có hiệu lực ngay. Bạn có thể khôi phục thư mục mặc định.

Trong phần cài đặt, bạn có thể đổi hoặc mở trực tiếp thư mục tải xuống tệp âm thanh và video.

## Khắc phục sự cố

Nếu thiếu cửa sổ, kiểm tra kết nối và đường dẫn. Để gửi tới Buzz, hãy mở cửa sổ lịch sử của Buzz. Có thể xuất SRT hoặc tạo kết quả mới cho cửa sổ khác.

## Mô hình và hiệu năng

- **Nhận dạng giọng nói** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **Dịch phụ đề** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64 hỗ trợ CPU và NVIDIA CUDA. Apple Silicon dùng Metal. Bảng ghi cấu hình của từng mô hình, công cụ suy luận gốc, dữ liệu đầu vào, thời gian và lệnh tái tạo phép đo. [Mô hình và kết quả đo](../benchmarks.md)

Trọng số mô hình có thể được tải khi sử dụng lần đầu.

| Mô hình và hiệu năng · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
| --- | :---: | :---: | :---: |
| Qwen3-ASR 0.6B | ✓ | ✓ | ✓ |
| Qwen3-ASR 1.7B | ✓ | ✓ | ✓ |
| Orukeet | ✓ | ✓ | ✓ |
| Whisper large-v3 | ✓ | ✓ | ✓ |
| Whisper large-v3-turbo | ✓ | ✓ | ✓ |
| Canary 1B v2 | ✓ | ✓ | ✓ |
| Cohere general | ✓ | ✓ | ✓ |
| Cohere Arabic | ✓ | ✓ | ✓ |
| SenseVoice-Small | ✓ | — | — |
| GigaAM v3 | ✓ | ✓ | ✓ |
| Fun-ASR-Nano | ✓ | — | — |
| Parakeet TDT 0.6B v3 | ✓ | ✓ | ✓ |
| Rumble-2-Flash 0.5B | ✓ | ✓ | ✓ |
| Fluid Speech Pro | ✓ | ✓ | ✓ |
| Hojo ASR v1.5 | ✓ | ✓ | ✓ |
| Index-Translate 2B | ✓ | ✓ | ✓ |
| Index-Translate 9B | ✓ | ✓ | ✓ |
| HY-MT2 1.8B | ✓ | ✓ | ✓ |
| HY-MT2 7B | ✓ | ✓ | ✓ |
| TranslateGemma 4B | — | ✓ | ✓ |
| TranslateGemma 12B | — | ✓ | ✓ |
| Hy-MT3 1.8B | ✓ | ✓ | ✓ |
| Hy-MT3 7B | ✓ | ✓ | ✓ |
| PLaMo 3 Translate 0.8B | ✓ | ✓ | ✓ |
| PLaMo 3 Translate 2B | ✓ | ✓ | ✓ |
| Index-NativeLong 9B v1.1 | ✓ | ✓ | ✓ |
| Index-Echo S2TT 2B | ✓ | ✓ | ✓ |
| Index-Echo S2TT 9B | ✓ | ✓ | ✓ |

| Windows | macOS |
| --- | --- |
| ![Windows](../user-manual/assets/windows-echo-130.png) | ![macOS](../user-manual/assets/macos-echo-130.png) |

[Kết quả đầy đủ và phương pháp đo](../benchmarks.md)

### BS-RoFormer do chúng tôi huấn luyện để tách bảy rãnh

Chúng tôi huấn luyện B400 để tách giọng chính, bè, guitar, trống, bass, piano và các nhạc cụ khác trong một lượt. Đang kiểm tra lại số đo của các phiên bản trước bằng công cụ gốc không dùng Python. [Kết quả đo tốc độ tách](../benchmarks.md#stem-separation)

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/)

## Mã nguồn và giấy phép

Mã nguồn do OpenCC phát triển dùng giấy phép Apache-2.0. Ứng dụng chủ, các thành phần phụ thuộc và trọng số mô hình tuân theo điều khoản riêng. [Hướng dẫn biên dịch](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Thông báo bên thứ ba](../../THIRD_PARTY_NOTICES.md) · [Điều khoản mô hình](../../MODEL-WEIGHTS.md)
