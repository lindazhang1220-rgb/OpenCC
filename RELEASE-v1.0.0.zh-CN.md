# OpenCC 1.0.0

**少等一会，早一点开始编辑字幕。** OpenCC 用现有 CPU 或 GPU 加速本地语音识别和翻译。在 Intel Core i7-14700KF 上，Orukeet 识别同一段 20 秒英语音频，原生推理中位耗时从 NeMo-Speech.cpp 参考端的 0.880 秒降到 OpenCC 的 0.301 秒，**减少 65.8%**，识别词序一致。生成后可按时间码定位，再把整条字幕轨送回编辑器。

[English](RELEASE-v1.0.0.md)

## 此版本包含什么

- 支持只转写、转写后翻译，以及在兼容宿主中翻译已有字幕。
- 长预览每页显示 20 条字幕。定位到某一页后，写回仍可使用所选字幕轨的完整结果。
- Windows x64 支持 CPU 和 NVIDIA CUDA，Apple Silicon 支持 Metal。可选引擎和设备随模型而异。首次使用某个模型或媒体工具时，需要联网下载对应资源。

## 选择下载

请先从宿主的发布方安装应用，再下载对应系统的 OpenCC 安装包添加插件。安装包只包含 OpenCC 组件。

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- SHA-256 · `SHA256SUMS.txt`

在 Finder 打开 DMG，再打开挂载卷中的 `OpenCC.app`。

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.2、1.4.3、1.4.4、1.4.5。先独立安装原版 Buzz，再用 [OpenCC 安装器](integrations/buzz-local/) 接入。1.4.5 从 Buzz 工具栏打开 OpenCC，1.4.2–1.4.4 在 Buzz 中设置本机连接。Apple Silicon 上已实测 Buzz 1.4.5 的转写、历史重开、导出和卸载还原。

Apple Silicon 安装器及现选推理库的最低编译目标是 macOS 15 或更早版本。Metal 实测在 macOS 26.6.2 上完成，macOS 15–25 上的推理仍待实机验证。 [按模型查看 macOS 要求](docs/macos-requirements.md)

## 安装和使用

1. 先正常退出正在使用的应用，再打开 OpenCC 安装包，按提示完成接入。
2. 选择音视频与处理方式。翻译时设置目标语言，再提交任务并预览结果。
3. 在 Subtitle Edit 中将字幕送回当前编辑窗口，可以撤销并另存。在 AutoSubs 中将结果写回原窗口或转录历史。
4. 卸载或恢复宿主时，使用 Windows 的 OpenCC 维护入口或 macOS 的 OpenCC 安装器。卸载 OpenCC 时，已保存的历史和下载的模型仍保留在原数据位置。

## 模型与性能

下表沿用原始基准记录。[基准说明](docs/benchmarks.md#results-for-the-benchmark-reference-installers)列出测量所用的参考安装包，实际下载件以发布附件的 SHA-256 为准。

- **语音识别** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **字幕翻译** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

逐模型基准覆盖语音识别与文本翻译，按 Windows CPU、NVIDIA CUDA 和 Apple Silicon Metal 记录对应源推理引擎、测试输入、权重和运行时间。原生推理耗时、完整任务耗时和下载耗时分别记录。用模型表确定当前设备上的可用路线，再查看具体对照数据。[模型与性能基准](docs/benchmarks.md)

## 源码和许可

模型权重按需下载。发布附件中的 OpenCC-1.0.0-MODEL-RECIPIENT-TERMS.zip 包含模型清单、声明和适用条款。 [模型说明](MODEL-WEIGHTS.md)

OpenCC 自有代码采用 Apache-2.0。宿主、依赖与模型各自适用相应的授权条款。[构建说明](BUILD.md) · [OpenCC 许可证](LICENSE) · [第三方说明](THIRD_PARTY_NOTICES.md) · [模型条款](MODEL-WEIGHTS.md)
