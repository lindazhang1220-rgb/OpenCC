# OpenCC 1.0.0

**更快取得字幕，提早開始編輯。** OpenCC 利用電腦現有的 CPU 或 GPU 加速本機語音辨識與字幕翻譯。在 Intel Core i7-14700KF 上，Orukeet 辨識同一段英語音訊時，原生推論 RTF 從 NeMo-Speech.cpp 的 **0.0440** 降至 OpenCC 的 **0.0150**，改善 **65.8%**，辨識出的詞序一致。產生字幕後，可依時間碼跳轉，再將整條字幕軌送回編輯器。

[English](../../../RELEASE-v1.0.0.md)

## 本版功能

- 可單獨轉錄、轉錄後翻譯，也可在相容的應用程式中翻譯現有字幕。
- 長字幕預覽每頁顯示 20 條，可依時間碼跳頁。儲存或寫回時可使用整條字幕軌。
- Windows x64 支援 CPU 與 NVIDIA CUDA。Apple Silicon 支援 Metal。可用的引擎和裝置視模型而定。首次使用模型或媒體工具時，可能需要連線下載資源。

## 下載與相容性

先從發行者安裝原版應用程式，再使用對應平台的 OpenCC 安裝程式加入外掛。安裝包只包含 OpenCC 元件。

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases)

AutoSubs 支援 3.8.0、3.9.0、3.10.0、3.10.1 與 3.11.0。Subtitle Edit 支援 5.1.0、5.2.0、5.3.0、5.4.0 與 5.5.0 beta14。

- Buzz 1.4.3–1.4.5 · 先自行安裝原版 Buzz，再設定 OpenCC 本機連線。

Apple Silicon · [macOS 26 · Metal](../../macos-requirements.md)

## 使用方式

1. 結束原版應用程式，再執行 OpenCC 安裝程式，依畫面提示完成接入。
2. 從應用程式開啟 OpenCC，選擇媒體、模型與處理方式。翻譯時請選擇目標語言。
3. 在 Subtitle Edit 中將字幕送回目前的編輯視窗，可復原或另存新檔。在 AutoSubs 中將結果寫回原視窗或轉錄記錄。
4. 若需移除 OpenCC，使用 Windows 的 OpenCC 維護入口或 macOS 的 OpenCC 安裝程式。已儲存的歷史記錄及已下載的模型會留在原位置。

## 模型與效能

- **語音辨識** · Qwen3-ASR 0.6B 與 1.7B、Orukeet、Whisper large-v3 與 large-v3-turbo、Canary 1B v2、Cohere general、Cohere Arabic、SenseVoice-Small、GigaAM v3、Fun-ASR-Nano、Parakeet TDT 0.6B v3
- **字幕翻譯** · Index-Translate 2B 與 9B、HY-MT2 1.8B 與 7B、TranslateGemma 4B 與 12B

原生推論基準依模型和平台列出對照引擎、雙方 RTF 與改善幅度。模型載入另行記錄。 [模型及效能基準](../../benchmarks.md)

## 原始碼與授權

OpenCC 自有程式碼採用 Apache-2.0。原版應用程式、相依元件與模型各自適用相應的授權條款。 [建置說明](../../../BUILD.md) · [OpenCC 授權](../../../LICENSE) · [第三方聲明](../../../THIRD_PARTY_NOTICES.md) · [模型條款](../../../MODEL-WEIGHTS.md)
