# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · **繁體中文** · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**在 Windows 上以 CPU 加速本機語音辨識和字幕翻譯。**

OpenCC 將本機模型整合到 AutoSubs、Subtitle Edit 和 Buzz。即使 Windows 電腦沒有獨立顯示卡，也能產生和翻譯字幕。

## Windows CPU 加速

在同一台 Intel Core i7-14700KF 上，10 條經最佳化的語音辨識路徑相較各自的原始引擎，原生推論 RTF 降低了 47.20%–70.83%。HY-MT2 1.8B 和 Index-Translate 2B 的 CPU 翻譯 RTF 分別降低 22.89% 和 21.87%。

| 模型 | 後端 | 原始引擎 | 原始 RTF | OpenCC RTF | RTF 改善 |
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

相同輸入下，RTF 越低，推論越快。模型載入另外計時。 [完整基準測試與測量方法](../benchmarks.md)

## 下載與相容性

先從發行者安裝原版應用程式，再使用對應平台的 OpenCC 安裝程式加入外掛。安裝包只包含 OpenCC 元件。

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

AutoSubs 支援 3.8.0、3.9.0、3.10.0、3.10.1 與 3.11.0。Subtitle Edit 支援 5.1.0、5.2.0、5.3.0、5.4.0 與 5.5.0 beta14。

- Buzz 1.4.3, 1.4.4, 1.4.5

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[版本下載](https://github.com/lindazhang1220-rgb/OpenCC/releases) · 安裝程式的 SHA-256 校驗值列於版本說明。

## 使用方式

1. 結束原版應用程式，再執行 OpenCC 安裝程式，依畫面提示完成接入。
2. 從應用程式開啟 OpenCC，選擇媒體、模型與處理方式。翻譯時請選擇目標語言。
3. 在 Subtitle Edit 中將字幕送回目前的編輯視窗，可復原或另存新檔。在 AutoSubs 中將結果寫回原視窗或轉錄記錄。
4. 若需移除 OpenCC，使用 Windows 的 OpenCC 維護入口或 macOS 的 OpenCC 安裝程式。已儲存的歷史記錄及已下載的模型會留在原位置。

Buzz 1.4.5 可從工具列開啟 OpenCC，並將結果儲存到 Buzz 歷史。Buzz 1.4.3–1.4.4 使用本機連線。 [Buzz](../../integrations/buzz-local/)

## 介面截圖

![辨識與翻譯設定](../screenshots/opencc-model-selection.png)

![字幕預覽](../screenshots/opencc-subtitle-preview.png)

## 模型與效能

- **語音辨識** · Qwen3-ASR 0.6B 與 1.7B、Orukeet、Whisper large-v3 與 large-v3-turbo、Canary 1B v2、Cohere general、Cohere Arabic、SenseVoice-Small、GigaAM v3、Fun-ASR-Nano、Parakeet TDT 0.6B v3
- **字幕翻譯** · Index-Translate 2B 與 9B、HY-MT2 1.8B 與 7B、TranslateGemma 4B 與 12B

原生推論基準依模型和平台列出對照引擎、雙方 RTF 與改善幅度。模型載入另行記錄。 [模型及效能基準](../benchmarks.md)

首次使用時可依需求下載模型權重。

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [繁體中文](../releases/v1.0.0/zh-TW.md)

## 原始碼與授權

OpenCC 自有程式碼採用 Apache-2.0。原版應用程式、相依元件與模型各自適用相應的授權條款。 [建置說明](../../BUILD.md) · [OpenCC 授權](../../LICENSE) · [第三方聲明](../../THIRD_PARTY_NOTICES.md) · [模型條款](../../MODEL-WEIGHTS.md)
