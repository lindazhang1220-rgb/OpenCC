# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · **繁體中文** · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
處理檔案請選 OpenCC。即時字幕、游標聽寫和會議轉錄請選 OpenCC Live。結束工作後，按「返回首頁」即可切換。

- **[OpenCC · 離線處理](#opencc-offline)** — 處理本機檔案或支援的網址，產生含時間碼的字幕、翻譯字幕或分離七條音軌。
- **[OpenCC Live](#opencc-live)** — 聆聽音訊與觀看影片 · 游標聽寫 · 會議錄音與即時轉錄

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/macos.html) · [OpenCC 2.0.0 使用手冊](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="觀看 OpenCC 宣傳影片" width="480">
</a>

[觀看 OpenCC 宣傳影片](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · 離線處理

處理本機檔案或支援的網址，產生含時間碼的字幕、翻譯字幕或分離七條音軌。


下表為離線處理速度相對於即時播放的倍數。**35.5×** 代表每秒原生推論可處理 35.5 秒音訊。Windows 使用 i7-14700KF 和 RTX 4090，Mac 使用 Apple M5。

### 語音辨識

| 模型 | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Qwen3-ASR 0.6B | **12.6×** | 47.8× | 23.2× |
| Qwen3-ASR 1.7B | **9.2×** | 34.9× | 11.8× |
| Orukeet | **67.2×** | 77.7× | 78.9× |
| Whisper large-v3 | **2.3×** | 21.3× | 8.1× |
| Whisper large-v3-turbo | **8.6×** | 39.4× | 23.3× |
| Canary 1B v2 | **27.4×** | 27.8× | 36.8× |
| Cohere general | **20.2×** | 23.1× | 46.6× |
| Cohere Arabic | **14.7×** | 33.1× | 41.9× |
| SenseVoice-Small | **99.2×** | — | — |
| GigaAM v3 | **90.0×** | 82.5× | 207.4× |
| Fun-ASR-Nano | **11.4×** | — | — |
| Parakeet TDT 0.6B v3 | **56.9×** | 82.4× | 65.8× |
| Rumble-2-Flash 0.5B | **35.5×** | 139.2× | 64.7× |
| Fluid Speech Pro | **28.4×** | 322.0× | 220.5× |
| Hojo ASR v1.5 | **2.4×** | 42.6× | 6.1× |

### 語音直接翻譯

| 模型 | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3.0×** | 39.1× | 6.4× |
| Index-Echo S2TT 9B | **0.82×** | 12.6× | 2.0× |

### 字幕翻譯

| 模型 | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Translate 2B | **6.0×** | 45.6× | 18.7× |
| Index-Translate 9B | **1.9×** | 30.6× | 7.3× |
| Hy-MT2 1.8B | **6.6×** | 46.9× | 19.7× |
| Hy-MT2 7B | **1.2×** | 22.9× | 5.3× |
| TranslateGemma 4B | — | 33.0× | 9.2× |
| TranslateGemma 12B | — | 21.4× | 4.3× |
| Hy-MT3 1.8B | **7.0×** | 65.4× | 15.1× |
| Hy-MT3 7B | **1.9×** | 29.5× | 4.2× |
| PLaMo 3 Translate 0.8B | **17.7×** | 145.7× | 35.1× |
| PLaMo 3 Translate 2B | **5.7×** | 74.8× | 12.7× |
| Index-NativeLong 9B v1.1 | **1.2×** | 24.9× | 3.2× |

### 音軌分離

| 模型 | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7.8×** | 25.1× | 16.0× |
| B62 | **2.4×** | 19.6× | 3.3× |
| BS-Karaoke + BS-SW | **0.92×** | 10.4× | 2.1× |

— 代表該路線沒有已公開的計時。字幕翻譯按原字幕涵蓋的時間折算。

[輸入、計時方法與引擎比較](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · 即時字幕、游標聽寫與會議轉錄

先選來源語言和裝置，再確認或更換推薦模型。開始時會自動下載所需檔案。兩個工作區可分別在設定中選擇下載來源。

- **聆聽音訊與觀看影片** — 選擇播放器或瀏覽器，即使尚未播放也能選取。開啟即時字幕後播放。系統音訊也會包含其他應用程式與通知聲。預設只顯示浮動字幕，停止後不儲存音訊或字幕。
- **游標聽寫** — 選擇麥克風並設定快速鍵。將游標放在輸入欄，按住快速鍵說話，放開後只插入一次定稿。切換模式下再按一次即可結束。按 Esc 取消，不插入文字。
- **會議錄音與即時轉錄** — 同時選擇會議應用程式和麥克風，以收錄雙方發言，避免重複選取相同音訊。取得同意後開始，停止後按儲存，即可取得同名的 MP3 和 SRT。觀看影片時如需保留檔案，請事先開啟同步錄音。

聽寫或錄製自己的發言需允許麥克風。macOS 上需允許錄製系統音訊才能產生播放字幕，另需允許輔助使用才能插入文字。

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/macos.html#live) · [資料與測量方法](../live-performance.md)

### 實際字幕顯示

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — 最後五分鐘未見延遲持續增加。

正常播放時相符句尾的顯示延遲 (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### 首字 / 定稿 / 運算速度

首字從語段開始計時，定稿從語段結束計時，皆為引擎回傳結果的延遲中位數，單位為秒。運算速度是音訊長度除以累計運算時間。

| 模型 | 樣本 | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* 至少一半的相符語段在結束時已定稿。

### 同模型加速比較

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | 運算速度 | CER |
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

## 下載與相容性

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

## 安裝

開啟 OpenCC 安裝程式後，請先選擇安裝語言。如果支援目前的系統語言，安裝程式會預先選取。

### Windows x64

在 Windows x64 執行 EXE。安裝後從「開始」功能表或相容應用程式的 OpenCC 指令開啟。

### macOS 26 · Apple Silicon

在使用 macOS 26 的 Apple 晶片 Mac 上開啟 arm64 DMG，再開啟 OpenCC Setup。安裝後從「應用程式」開啟 OpenCC。

**Open Anyway**

先試著開啟 OpenCC Setup。如果 macOS 阻擋，按「完成」關閉提示。開啟蘋果選單 →「系統設定」→「隱私權與安全性」，向下捲動至「安全性」。在 OpenCC Setup 旁選擇「強制打開」，並再次確認。macOS 要求驗證時，在系統對話框輸入這台 Mac 的登入密碼，然後按「好」。若安裝後 OpenCC 同樣被阻擋，請針對 OpenCC 重複步驟。找不到按鈕時，請重新嘗試開啟對應的應用程式。

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## 產生字幕

準確度和速度採用 0 到 5 分的評分，介面會顯示到小數點後兩位，例如 4.52。

選本機影音或貼上支援的 URL，選來源語言、查看推薦模型與準確度和速度評分，再按 Generate。下載時會顯示資源名稱。資源齊備後可離線處理本機檔案。

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## 傳送與儲存

預覽字幕文字和時間碼，在清單上方選 Receiving window，再按 Send to host。從宿主啟動時預選原視窗。直接開啟時，宿主須開啟相同路徑的媒體，包括 URL 的下載原檔。也可用 Save as a new subtitle file 匯出 SRT，留待匯入或重開。 使用網址時，複製「輸入媒體」下顯示的下載檔案路徑，在宿主開啟同一檔案。

![OpenCC · 預覽文字與時間碼](../screenshots/opencc-1.1.0-result-preview.png)

## 版本動態

**[2.0.0](../RELEASE-v2.0.0.md)** · 處理檔案請選 OpenCC。即時字幕、游標聽寫和會議轉錄請選 OpenCC Live。結束工作後，按「返回首頁」即可切換。

**[1.3.1](../RELEASE-v1.3.1.md)** · StemDeck Studio 裡沒有開啟曲目時，在 OpenCC 的接收宿主中選擇 StemDeck · New song，再按 Send to host。StemDeck 會儲存並開啟包含這些音軌的新曲目。

**[1.3.0](../RELEASE-v1.3.0.md)** · **語音直接翻譯**

開啟本機檔案或貼上支援的網址。選擇「辨識並翻譯」，將來源語言設為中文，在辨識模型中選擇 Index-Echo S2TT 2B 或 9B，目標語言選英文、日文或西班牙文。Echo 同時完成辨識與翻譯，獨立的翻譯模型選項會隱藏。

將結果內容設為雙語字幕。執行後逐條檢查預覽，再存成 SRT 或傳送至主程式。每組原文與譯文共用起訖時間。

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **雙語字幕**. 選擇辨識並翻譯，再於結果內容選擇雙語字幕。每條字幕的原文與譯文共用起訖時間。選取接收視窗後傳送，或另存為 SRT。

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="雙語字幕">

**[1.2.1](../RELEASE-v1.2.1.md)** 本機檔案和支援的 URL 可分離為七軌。選擇 B400、B62 或 Ensemble，將所選音軌匯出為 WAV，或傳送至 StemDeck 和 Audacity。 [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/macos.html#stem-separation)

## 在宿主中使用

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/macos.html#autosubs)

載入媒體，按頂部 OpenCC；產生後送回原視窗並儲存。至歷史記錄重開字幕和媒體預覽。

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/macos.html#subtitle-edit)

開啟影片，選頂部 OpenCC 命令。將結果送回原文件，另存 SRT 後重開。

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/macos.html#buzz)

按工具列 OpenCC，視需要選本機檔案。傳送並儲存至 Buzz History，雙擊新項目重開或匯出 SRT。

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/macos.html#aegisub)

用 Video → Open Video 開啟影片，再從 OpenCC 選單啟動。送回目前文件，儲存並重開 ASS。

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/macos.html#vlc)

從 OpenCC 選單啟動，送出後播放核對字幕。重開後若未選取字幕，使用 Subtitle → Add Subtitle File 載入 SRT。

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/windows.html#potplayer)

按右鍵，選 Subtitles → Subtitle Searching → Search Subtitles on OpenCC。傳送後播放確認，再重開影片使用已儲存的 SRT。

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/macos.html#iina)

從 OpenCC 選單啟動，傳送後查看畫面。重開同一影片以恢復字幕，需要通用檔案時另行匯出 SRT。

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-TW/macos.html#stem-separation)

## OpenCC 設定

點選右上角齒輪。設定標題下方會顯示 OpenCC 2.0.0。

- 選擇介面語言，或跟隨宿主應用程式或系統。外觀跟隨系統。
- 下載來源可選自動、Hugging Face 或 ModelScope。各模型資料夾分別記錄下載來源，新資料夾預設為自動。
- 選擇模型存放資料夾後重新開啟 OpenCC。既有檔案留在原處。空資料夾可能需要重新下載模型與媒體工具。
- 字幕預設儲存資料夾會立即用於「另存為新字幕檔案」視窗。可恢復預設資料夾。

在設定中可以變更影音下載資料夾，也可以直接開啟資料夾，找到剛下載的影片。

## 疑難排解

若無接收視窗，檢查整合及媒體路徑。若要傳送到 Buzz，請開啟 Buzz 的歷史記錄視窗。仍無目標時可匯出 SRT。需傳至另一視窗時重新產生或使用已匯出的檔案。

## 模型與效能

- **語音辨識** · Qwen3-ASR 0.6B 與 1.7B、Orukeet、Whisper large-v3 與 large-v3-turbo、Canary 1B v2、Cohere general、Cohere Arabic、SenseVoice-Small、GigaAM v3、Fun-ASR-Nano、Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **字幕翻譯** · Index-Translate 2B 與 9B、HY-MT2 1.8B 與 7B、TranslateGemma 4B 與 12B

原生推論基準依模型和平台列出對照引擎、雙方 RTF 與改善幅度。模型載入另行記錄。 [模型及效能基準](../benchmarks.md)

首次使用時可依需求下載模型權重。

| 模型與效能 · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[完整基準測試與測量方法](../benchmarks.md)

### 自研 BS-RoFormer 七軌分離

OpenCC 的 B400 是我們自行訓練的七軌 BS-RoFormer，可一次分出主唱、和聲、吉他、鼓、貝斯、鋼琴及其他樂器。 舊版本的效能資料正以不使用 Python 的原生工具重新驗證。 [查看分離效能實測](../benchmarks.md#stem-separation)

## 建置介面

在對應的平台建置 OpenCC 介面。推論引擎以預先編譯的 SDK 函式庫提供。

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

## 原始碼與授權

OpenCC 自有程式碼採用 Apache-2.0。原版應用程式、相依元件與模型各自適用相應的授權條款。 [建置說明](../../BUILD.md) · [OpenCC 授權](../../LICENSE) · [第三方聲明](../../THIRD_PARTY_NOTICES.md) · [模型條款](../../MODEL-WEIGHTS.md)
