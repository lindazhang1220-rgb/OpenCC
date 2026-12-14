# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · **Tiếng Việt** · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
Chọn OpenCC để xử lý tệp hoặc OpenCC Live để xem phụ đề trực tiếp, nhập giọng nói và chép lời cuộc họp. Kết thúc tác vụ rồi về trang chủ để chuyển.

- **[OpenCC · Xử lý ngoại tuyến](#opencc-offline)** — Tạo và dịch phụ đề có mã thời gian hoặc tách âm thanh thành bảy bản từ tệp và URL được hỗ trợ.
- **[OpenCC Live](#opencc-live)** — Âm thanh và video · Nhập tại con trỏ · Chép lời cuộc họp

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/vi/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/vi/macos.html) · [OpenCC 1.3.0 Hướng dẫn sử dụng](https://lindazhang1220-rgb.github.io/OpenCC/vi/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="Xem video giới thiệu OpenCC" width="480">
</a>

[Xem video giới thiệu OpenCC](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · Xử lý ngoại tuyến

Tạo và dịch phụ đề có mã thời gian hoặc tách âm thanh thành bảy bản từ tệp và URL được hỗ trợ.


Tốc độ xử lý ngoại tuyến tính theo bội số thời gian thực. **35,5×** nghĩa là xử lý 35,5 giây âm thanh trong một giây suy luận gốc. Windows dùng i7-14700KF và RTX 4090. Mac dùng Apple M5.

### Nhận dạng giọng nói

| Mô hình | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Qwen3-ASR 0.6B | **12,6×** | 47,8× | 23,2× |
| Qwen3-ASR 1.7B | **9,2×** | 34,9× | 11,8× |
| Orukeet | **67,2×** | 77,7× | 78,9× |
| Whisper large-v3 | **2,3×** | 21,3× | 8,1× |
| Whisper large-v3-turbo | **8,6×** | 39,4× | 23,3× |
| Canary 1B v2 | **27,4×** | 27,8× | 36,8× |
| Cohere general | **20,2×** | 23,1× | 46,6× |
| Cohere Arabic | **14,7×** | 33,1× | 41,9× |
| SenseVoice-Small | **99,2×** | — | — |
| GigaAM v3 | **90,0×** | 82,5× | 207,4× |
| Fun-ASR-Nano | **11,4×** | — | — |
| Parakeet TDT 0.6B v3 | **56,9×** | 82,4× | 65,8× |
| Rumble-2-Flash 0.5B | **35,5×** | 139,2× | 64,7× |
| Fluid Speech Pro | **28,4×** | 322,0× | 220,5× |
| Hojo ASR v1.5 | **2,4×** | 42,6× | 6,1× |

### Dịch giọng nói trực tiếp

| Mô hình | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3,0×** | 39,1× | 6,4× |
| Index-Echo S2TT 9B | **0,82×** | 12,6× | 2,0× |

### Dịch phụ đề

| Mô hình | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Translate 2B | **6,0×** | 45,6× | 18,7× |
| Index-Translate 9B | **1,9×** | 30,6× | 7,3× |
| Hy-MT2 1.8B | **6,6×** | 46,9× | 19,7× |
| Hy-MT2 7B | **1,2×** | 22,9× | 5,3× |
| TranslateGemma 4B | — | 33,0× | 9,2× |
| TranslateGemma 12B | — | 21,4× | 4,3× |
| Hy-MT3 1.8B | **7,0×** | 65,4× | 15,1× |
| Hy-MT3 7B | **1,9×** | 29,5× | 4,2× |
| PLaMo 3 Translate 0.8B | **17,7×** | 145,7× | 35,1× |
| PLaMo 3 Translate 2B | **5,7×** | 74,8× | 12,7× |
| Index-NativeLong 9B v1.1 | **1,2×** | 24,9× | 3,2× |

### Tách các rãnh âm thanh

| Mô hình | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7,8×** | 25,1× | 16,0× |
| B62 | **2,4×** | 19,6× | 3,3× |
| BS-Karaoke + BS-SW | **0,92×** | 10,4× | 2,1× |

— nghĩa là chưa có số đo công khai. Dịch phụ đề lấy khoảng thời gian của phụ đề gốc làm mốc.

[Đầu vào, phương pháp đo và so sánh bộ máy](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · Phụ đề trực tiếp, nhập giọng nói và cuộc họp

Chọn ngôn ngữ và thiết bị. Bạn có thể đổi mô hình đề xuất. Các tệp còn thiếu sẽ được tải khi bắt đầu. Mỗi chế độ có cài đặt nguồn tải riêng.

- **Âm thanh và video** — Chọn ứng dụng trước hoặc trong khi phát và bật phụ đề. Âm thanh hệ thống bao gồm cả ứng dụng khác và thông báo. Theo mặc định, khi dừng sẽ không lưu âm thanh hay phụ đề.
- **Nhập tại con trỏ** — Đặt micrô và phím tắt. Đặt con trỏ vào ô nhập, giữ phím tắt và nói. Thả phím để chèn văn bản một lần. Ở chế độ bật tắt, nhấn lại để kết thúc. Esc để hủy.
- **Chép lời cuộc họp** — Chọn ứng dụng họp và micrô để thu cả hai bên, tránh chọn trùng nguồn. Xin phép trước khi bắt đầu. Dừng rồi lưu MP3 và SRT. Với video, hãy bật ghi âm trước khi bắt đầu.

Cho phép dùng micrô. Trên macOS, hãy cho phép ghi âm thanh hệ thống và cấp quyền Trợ năng để chèn văn bản.

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/vi/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/vi/macos.html#live) · [Dữ liệu và phương pháp](../live-performance.md)

### Phụ đề trên màn hình

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — Độ trễ không tăng liên tục trong năm phút cuối.

Độ trễ hiển thị cuối câu khớp khi phát ở tốc độ thường (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### Chữ đầu / Chốt câu / Tốc độ tính toán

Độ trễ trung vị của bộ máy tính bằng giây, từ đầu lời nói đến chữ đầu và từ cuối lời nói đến lúc chốt. Tốc độ bằng thời lượng âm thanh chia cho thời gian tính toán.

| Mô hình | Mẫu | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* Ít nhất một nửa số đoạn khớp đã được chốt khi kết thúc lời nói.

### So sánh cùng mô hình

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | Tốc độ tính toán | CER |
|---:|---:|---:|---:|
| 231.750 s | **142.003 s** | **1.63×** | 4/447 → 4/447 |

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

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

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

## Tin mới

**[2.0.0](../RELEASE-v2.0.0.md)** · Chọn OpenCC để xử lý tệp hoặc OpenCC Live để xem phụ đề trực tiếp, nhập giọng nói và chép lời cuộc họp. Kết thúc tác vụ rồi về trang chủ để chuyển.

**[1.3.1](../RELEASE-v1.3.1.md)** · Nếu Studio chưa mở bài hát, hãy chọn StemDeck · New song trong OpenCC rồi bấm Send to host. StemDeck lưu và mở bài hát mới chứa các track đã nhận.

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

Chọn biểu tượng bánh răng ở góc trên bên phải. Tiêu đề cài đặt hiển thị OpenCC 2.0.0.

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
