# OpenCC

[English](../../README.md) · **简体中文** · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**在 Windows 上用 CPU 加速本地语音识别和字幕翻译。**

OpenCC 将本地模型接入 AutoSubs、Subtitle Edit 和 Buzz。你可以在没有独立显卡的 Windows 电脑上生成和翻译字幕。

## Windows CPU 加速

在同一台 Intel Core i7-14700KF 上，10 条优化后的语音识别路线相较各自原始引擎，原生推理 RTF 降低了 47.20%–70.83%。HY-MT2 1.8B 和 Index-Translate 2B 的 CPU 翻译 RTF 分别降低了 22.89% 和 21.87%。

| 模型 | 后端 | 原始引擎 | 原 RTF | OpenCC RTF | RTF 改善 |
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

在同一输入下，RTF 越低，推理越快。模型加载单独计量。 [完整基准和测量方法](../benchmarks.md)

## 选择下载

请先从宿主的发布方安装应用，再下载对应系统的 OpenCC 安装包添加插件。安装包只包含 OpenCC 组件。

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

在 Finder 打开 DMG，再打开挂载卷中的 `OpenCC.app`。

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3, 1.4.4, 1.4.5

OpenCC 1.0.0 支持 Apple Silicon 上的 macOS 26。Metal 和桌面流程已在 macOS 26.6.2 上验证。 [查看 macOS 支持范围](../macos-requirements.md)

[发布下载](https://github.com/lindazhang1220-rgb/OpenCC/releases) · 安装包 SHA-256 见发布说明。

## 安装和使用

1. 先正常退出正在使用的应用，再打开 OpenCC 安装包，按提示完成接入。
2. 选择音视频与处理方式。翻译时设置目标语言，再提交任务并预览结果。
3. 在 Subtitle Edit 中将字幕送回当前编辑窗口，可以撤销并另存。在 AutoSubs 中将结果写回原窗口或转录历史。
4. 卸载或恢复宿主时，使用 Windows 的 OpenCC 维护入口或 macOS 的 OpenCC 安装器。卸载 OpenCC 时，已保存的历史和下载的模型仍保留在原数据位置。

Buzz 1.4.5 可从工具栏打开 OpenCC，并将结果保存到 Buzz 历史。Buzz 1.4.3–1.4.4 使用本机连接。 [Buzz](../../integrations/buzz-local/)

## 界面截图

![识别和翻译设置](../screenshots/opencc-model-selection.png)

![字幕预览](../screenshots/opencc-subtitle-preview.png)

## 模型与性能

- **语音识别** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **字幕翻译** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

逐模型基准覆盖语音识别与文本翻译，按 Windows CPU、NVIDIA CUDA 和 Apple Silicon Metal 记录对应源推理引擎、测试输入、权重和运行时间。原生推理耗时、完整任务耗时和下载耗时分别记录。用模型表确定当前设备上的可用路线，再查看具体对照数据。[模型与性能基准](../benchmarks.md)

模型权重可在首次使用时按需下载。

## 构建界面

在对应的平台编译 OpenCC 界面。引擎以已编译的 SDK 库提供。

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [简体中文](../../RELEASE-v1.0.0.zh-CN.md)

## 源码和许可

OpenCC 自有代码采用 Apache-2.0。宿主、依赖与模型各自适用相应的授权条款。[构建说明](../../BUILD.md) · [OpenCC 许可证](../../LICENSE) · [第三方说明](../../THIRD_PARTY_NOTICES.md) · [模型条款](../../MODEL-WEIGHTS.md)
