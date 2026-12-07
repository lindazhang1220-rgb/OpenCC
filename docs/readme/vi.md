# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · **Tiếng Việt** · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC là ứng dụng máy tính tạo phụ đề có mã thời gian. Bạn có thể mở trực tiếp hoặc từ trình chỉnh sửa hay trình phát tương thích. Sau khi tải mô hình, các tệp cục bộ được xử lý trên thiết bị.

**Tìm hiểu OpenCC trong 59 giây**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/vi/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/vi/macos.html) · [OpenCC 1.2.2 Hướng dẫn sử dụng](https://lindazhang1220-rgb.github.io/OpenCC/vi/)

## Tăng tốc bằng CPU trên Windows

Trên cùng Intel Core i7-14700KF, OpenCC giảm RTF suy luận gốc từ 47,20% đến 70,83% ở mười cấu hình nhận dạng giọng nói đã tối ưu so với các bộ máy gốc. Khi dịch bằng CPU, RTF giảm 22,89% với HY-MT2 1.8B và 21,87% với Index-Translate 2B.

| Mô hình | Backend | Bộ máy gốc | RTF gốc | RTF OpenCC | Mức cải thiện RTF |
| --- | --- | --- | ---: | ---: | ---: |
| Qwen3-ASR 1.7B | CPU | audio.cpp | 0.373154 | 0.108864 | 70.83% · 3.43× |
| GigaAM v3 | CPU | transcribe.cpp | 0.035065 | 0.011162 | 68.17% · 3.14× |
| Orukeet | CPU | NeMo-Speech.cpp | 0.044012 | 0.015038 | 65.83% · 2.93× |
| Qwen3-ASR 0.6B | CPU | audio.cpp | 0.232670 | 0.080140 | 65.56% · 2.90× |
| Whisper large-v3-turbo | CPU | whisper.cpp | 0.329879 | 0.118263 | 64.15% · 2.79× |
| Fun-ASR-Nano | CPU | audio.cpp | 0.244341 | 0.089762 | 63.26% · 2.72× |
| Parakeet TDT 0.6B v3 | CPU | audio.cpp | 0.047193 | 0.017946 | 61.97% · 2.63× |
| Cohere general | CPU | transcribe.cpp | 0.119428 | 0.049544 | 58.52% · 2.41× |
| Canary 1B v2 | CPU | transcribe.cpp | 0.071845 | 0.036601 | 49.06% · 1.96× |
| SenseVoice-Small | CPU | audio.cpp | 0.020381 | 0.010436 | 48.80% · 1.95× |
| Cohere Arabic | CPU | transcribe.cpp | 0.130701 | 0.069014 | 47.20% · 1.89× |
| Whisper large-v3 | CPU | whisper.cpp | 0.490913 | 0.433908 | 11.61% · 1.13× |
| Index-Translate 9B | CPU | llama.cpp | 0.928841 | 0.519266 | 44.10% · 1.79× |
| HY-MT2 7B | CPU | llama.cpp | 1.223741 | 0.833086 | 31.92% · 1.47× |
| HY-MT2 1.8B | CPU | llama.cpp | 0.201076 | 0.155043 | 22.89% · 1.30× |
| Index-Translate 2B | CPU | llama.cpp | 0.224440 | 0.175348 | 21.87% · 1.28× |

Với cùng dữ liệu đầu vào, RTF thấp hơn nghĩa là suy luận nhanh hơn. Thời gian nạp mô hình được đo riêng. [Kết quả đầy đủ và phương pháp đo](../benchmarks.md)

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

## Tin mới

**[1.2.2](../RELEASE-v1.2.2.md)** · **Phụ đề song ngữ**. Chọn chép lời và dịch, sau đó chọn phụ đề song ngữ trong phần nội dung kết quả. Mỗi câu gốc và bản dịch dùng chung mốc thời gian. Gửi kết quả tới cửa sổ đã chọn hoặc lưu thành tệp SRT mới.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Phụ đề song ngữ">

**[1.2.1](../RELEASE-v1.2.1.md)** Tách âm thanh từ tệp cục bộ hoặc URL được hỗ trợ thành bảy rãnh bằng B400, B62 hoặc Ensemble. Xuất các rãnh đã chọn sang WAV hoặc gửi tới StemDeck hay Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/vi/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/vi/macos.html#stem-separation)

## Tải xuống

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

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

Chọn biểu tượng bánh răng ở góc trên bên phải. Tiêu đề cài đặt hiển thị OpenCC 1.2.2.

- Chọn ngôn ngữ giao diện hoặc dùng ngôn ngữ của ứng dụng chủ hay hệ thống. Giao diện theo chủ đề hệ thống.
- Chọn Tự động, Hugging Face hoặc ModelScope. Mỗi thư mục mô hình lưu nguồn riêng. Thư mục mới dùng Tự động.
- Chọn thư mục mô hình rồi mở lại OpenCC. Tệp hiện có vẫn ở vị trí cũ. Thư mục trống có thể cần tải lại mô hình và công cụ đa phương tiện.
- Chọn thư mục mở đầu khi lưu tệp phụ đề mới. Thay đổi có hiệu lực ngay. Bạn có thể khôi phục thư mục mặc định.

Trong phần cài đặt, bạn có thể đổi hoặc mở trực tiếp thư mục tải xuống tệp âm thanh và video.

## Khắc phục sự cố

Nếu thiếu cửa sổ, kiểm tra kết nối và đường dẫn. Để gửi tới Buzz, hãy mở cửa sổ lịch sử của Buzz. Có thể xuất SRT hoặc tạo kết quả mới cho cửa sổ khác.

## Mô hình và hiệu năng

- **Nhận dạng giọng nói** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Dịch phụ đề** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 hỗ trợ CPU và NVIDIA CUDA. Apple Silicon dùng Metal. Bảng ghi cấu hình của từng mô hình, công cụ suy luận gốc, dữ liệu đầu vào, thời gian và lệnh tái tạo phép đo. [Mô hình và kết quả đo](../benchmarks.md)

Trọng số mô hình có thể được tải khi sử dụng lần đầu.

| Mô hình và hiệu năng · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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
| Index-Translate 2B | ✓ | ✓ | ✓ |
| Index-Translate 9B | ✓ | ✓ | ✓ |
| HY-MT2 1.8B | ✓ | ✓ | ✓ |
| HY-MT2 7B | ✓ | ✓ | ✓ |
| TranslateGemma 4B | — | ✓ | ✓ |
| TranslateGemma 12B | — | ✓ | ✓ |

| Windows | macOS |
| --- | --- |
| ![Windows](../screenshots/opencc-1.1.0-model-scores-windows.png) | ![macOS](../screenshots/opencc-1.1.0-model-scores-macos.png) |

Chạy các lệnh sau từ thư mục gốc của kho mã để kiểm tra số liệu đã công bố mà không cần tải mô hình.

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### BS-RoFormer do chúng tôi huấn luyện để tách bảy rãnh

Chúng tôi huấn luyện B400 để tách giọng chính, bè, guitar, trống, bass, piano và các nhạc cụ khác trong một lượt. Đây là mô hình tách bảy rãnh nhỏ nhất và nhanh nhất của OpenCC. Trọng số FP32 cho Windows có dung lượng 206,4 MB. Tốc độ đo được đạt 5,0× thời gian thực trên CPU Windows, 7,3× trên CUDA và 17,3× trên Apple M5 Metal. [Kết quả đo tốc độ tách](../../README.md#in-house-bs-roformer--seven-stem-separation)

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
