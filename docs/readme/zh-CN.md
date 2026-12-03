# OpenCC

[English](../../README.md) · **简体中文** · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC 是一款在本机生成带时码字幕的桌面应用。可以直接打开，也可以从已接入的编辑器或播放器打开同一个应用。下载所需模型后，本地音视频可离线转写。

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

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## 安装

### Windows x64

在 Windows x64 上运行 EXE。安装后，从开始菜单或已接入宿主里的 OpenCC 命令打开应用。

### macOS 26 · Apple Silicon

在运行 macOS 26 的 Apple 芯片 Mac 上，打开 arm64 DMG，再双击 OpenCC Setup。安装后，从「应用程序」打开 OpenCC。

安装器会自动识别已安装的兼容宿主。按提示保存工作并退出相关宿主。之后新装宿主时，在 OpenCC 里点击 Scan for hosts 重新扫描。

**Open Anyway** · 先尝试打开 OpenCC Setup。如果 macOS 阻止打开，点「完成」关闭提示。打开左上角苹果菜单 →「系统设置」→「隐私与安全性」，向下滚到「安全性」。找到刚被拦截的 OpenCC Setup，点「仍要打开」，再在弹窗中确认一次。系统要求验证时，在 macOS 弹出的密码框输入你平时登录这台 Mac 的密码，然后点「好」。安装后第一次打开 OpenCC 如再次被拦，对 OpenCC 重复上述步骤。看不到按钮时，重新尝试打开对应应用后再回到设置。 [Apple Support](https://support.apple.com/en-us/102445)

## 生成字幕

选择本地音视频或粘贴受支持的 URL。选择媒体中的语言，参考推荐模型及质量、速度星标，点击 Generate。首次下载会显示资源名；本地文件在资源齐备后可离线处理。结果预览显示文字和时码。

## 发送与保存

在字幕列表上方选择 Receiving window，再点击 Send to host。从宿主打开时默认选发起窗口；同时有多个目标时核对应用和窗口标题。直接打开 OpenCC 时，目标应打开完全相同路径的媒体，包括 URL 下载的原件。也可用 Save as a new subtitle file 导出 SRT，再导入或放到视频旁以同名重开。 使用 URL 时，复制「输入媒体」下显示的下载文件路径，在宿主打开同一文件。

![OpenCC 1.1.0 · 预览时码与文字](../screenshots/opencc-1.1.0-result-preview.png)

## 使用宿主

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[用户手册 · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## 常见问题

找不到接收窗口时先核对安装和媒体路径。如要发给 Buzz，打开 Buzz 的历史窗口。仍找不到时，导出字幕并在支持该格式的宿主里打开。若已发送且还需发给其他窗口，请重新生成或使用已导出的文件。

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
