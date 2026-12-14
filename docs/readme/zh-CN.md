# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · **简体中文** · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
OpenCC 2.0.0 在一台电脑上提供两种工作方式。处理已有文件，选 **OpenCC**。边听边看字幕、向光标处听写或记录会议，选 **OpenCC Live**。两种模式都在本机推理，支持 Windows CPU、NVIDIA CUDA 和 Apple Silicon Metal。

- **[OpenCC · 离线处理](#opencc-offline)** — 处理本地文件或受支持的链接，生成带时码的字幕、翻译字幕或分离七条音轨。
- **[OpenCC Live](#opencc-live)** — 听看音视频 · 光标听写 · 会议录音实时转录

两种模式独立保存设置。结束当前任务后，点击「返回首页」即可切换。

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/macos.html) · [OpenCC 2.0.0 用户手册](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="观看 OpenCC 宣传视频" width="480">
</a>

[观看 OpenCC 宣传视频](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · 离线处理

处理本地文件或受支持的链接，生成带时码的字幕、翻译字幕或分离七条音轨。


以下四张表是离线处理速度，相对于实时播放的倍数。**35.5×** 表示每秒原生推理能处理 35.5 秒音频。Windows 使用 i7-14700KF 和 RTX 4090，Mac 使用 Apple M5。

### 语音识别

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

### 语音直接翻译

| 模型 | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3.0×** | 39.1× | 6.4× |
| Index-Echo S2TT 9B | **0.82×** | 12.6× | 2.0× |

### 字幕翻译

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

### 音轨分离

| 模型 | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7.8×** | 25.1× | 16.0× |
| B62 | **2.4×** | 19.6× | 3.3× |
| BS-Karaoke + BS-SW | **0.92×** | 10.4× | 2.1× |

— 表示该路线没有已公开的计时。字幕翻译按原字幕覆盖的时长折算。详情列出了每项的输入时长和计时范围。

[输入、计时方法与引擎对比](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · 实时字幕、光标听写和会议转录

先选源语言和设备，再确认或更换推荐模型。首次开始时会自动下载所需文件。两个工作区可分别在设置中选择模型下载来源。

- **听看音视频** — 选择播放器或浏览器，尚未出声也可以选。开启「实时字幕」，再播放音视频。选择「系统声音」会同时收进其他应用和通知声。默认只显示浮窗，停止后不保存音频或字幕。
- **光标听写** — 选择麦克风，在设置中指定快捷键。将光标放到要输入的位置，按住快捷键说话，松开后定稿只写入一次。使用切换模式时，再按一次结束。按 Esc 取消，不写入文字。
- **会议录音实时转录** — 线上会议同时选择会议应用和自己的麦克风，避免重复选择同一路声音。征得同意后点击「开始」。结束时点击「停止」，再点「保存」，得到同名 MP3 和 SRT。听看音视频时如需保留两种文件，请事先勾选「同步录音」。

听写或录制自己的发言需要麦克风权限。macOS 上，播放字幕需要允许录制系统音频，向光标处写入文字还需允许辅助功能。

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/macos.html#live) · [数据与测量方法](../live-performance.md)

### 实际字幕上屏

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — 最后五分钟未见延迟持续增长。

正常播放时，匹配到的句末文字上屏延迟 (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### 首字 / 定稿 / 计算速度

首字从语段开始计时，定稿从语段结束计时，均为引擎返回结果的中位延迟，单位为秒。计算速度为音频时长除以累计计算耗时。

| 模型 | 样本 | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* 至少一半匹配语段在段末时已定稿。

以 Qwen3-ASR 0.6B 在 RTX 4090 上为例，开口后 1.13 秒收到首字，语段结束后 0.64 秒收到定稿，计算速度为实时的 9.12 倍。表中是引擎事件，实际浮窗显示还包括音频采集与绘制。不同语料、分块的模型不作统一排名。

### 同模型加速对比

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | 计算速度 | CER |
|---:|---:|---:|---:|
| 231.750 s | **142.003 s** | **1.63×** | 4/447 → 4/447 |

同机、同权重、同流式逻辑，三组配对的累计计算耗时中位数减少 89.747 秒，两边均为 447 字中 4 处编辑错误。此次对比衡量计算加速，不代表字幕提前 89.747 秒。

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

## 选择下载

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

## 安装

打开 OpenCC 安装程序后，先选安装语言。如果支持当前系统语言，安装程序会默认选中它。

### Windows x64

在 Windows x64 上运行 EXE。安装后，从开始菜单或已接入宿主里的 OpenCC 命令打开应用。

### macOS 26 · Apple Silicon

在运行 macOS 26 的 Apple 芯片 Mac 上，打开 arm64 DMG，再双击 OpenCC Setup。安装后，从「应用程序」打开 OpenCC。

**Open Anyway**

先尝试打开 OpenCC Setup。如果 macOS 阻止打开，点「完成」关闭提示。打开左上角苹果菜单 →「系统设置」→「隐私与安全性」，向下滚到「安全性」。找到刚被拦截的 OpenCC Setup，点「仍要打开」，再在弹窗中确认一次。系统要求验证时，在 macOS 弹出的密码框输入你平时登录这台 Mac 的密码，然后点「好」。安装后第一次打开 OpenCC 如再次被拦，对 OpenCC 重复上述步骤。看不到按钮时，重新尝试打开对应应用后再回到设置。

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## 生成字幕

从首页进入 **OpenCC**，按以下步骤处理已有音视频。需要边播放边显示字幕时，请使用 [OpenCC Live](#opencc-live)。

准确度和速度按 0 到 5 分打分，界面保留两位小数，例如 4.52。

选择本地音视频或粘贴受支持的 URL。选择媒体中的语言，参考推荐模型及准确度和速度评分，点击 Generate。首次下载会显示资源名；本地文件在资源齐备后可离线处理。结果预览显示文字和时码。

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## 发送与保存

在字幕列表上方选择 Receiving window，再点击 Send to host。从宿主打开时默认选发起窗口；同时有多个目标时核对应用和窗口标题。直接打开 OpenCC 时，目标应打开完全相同路径的媒体，包括 URL 下载的原件。也可用 Save as a new subtitle file 导出 SRT，再导入或放到视频旁以同名重开。 使用 URL 时，复制「输入媒体」下显示的下载文件路径，在宿主打开同一文件。

![OpenCC · 预览时码与文字](../screenshots/opencc-1.1.0-result-preview.png)

## 版本动态

**[2.0.0](../RELEASE-v2.0.0.md)** · 处理文件选 OpenCC。实时字幕、光标听写和会议转录选 OpenCC Live。结束当前任务后，点击「返回首页」即可切换。

**[1.3.1](../RELEASE-v1.3.1.md)** · StemDeck Studio 里没有打开曲目时，在 OpenCC 的接收宿主中选 StemDeck · New song，再点 Send to host。StemDeck 会保存并打开包含这些音轨的新曲目。

**[1.3.0](../RELEASE-v1.3.0.md)** · **语音直接翻译**

打开本地文件或粘贴支持的网址。选择「识别并翻译」，源语言选中文，在「识别模型」中选择 Index-Echo S2TT 2B 或 9B，目标语言选英语、日语或西班牙语。Echo 同时完成识别和翻译，单独的翻译模型选项会隐藏。

在「结果内容」中选择「双语字幕」。运行后逐条核对预览，再保存为 SRT 或发送到宿主。每条原文与译文共用起止时间。

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **双语字幕**. 选择「识别并翻译」，再在「结果内容」中选择「双语字幕」。每条字幕的原文和译文共用起止时间。选定接收窗口发送结果，也可以另存为 SRT。

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="双语字幕">

**[1.2.1](../RELEASE-v1.2.1.md)** 本地文件和支持的 URL 可分离为七轨。选择 B400、B62 或 Ensemble，将选中的音轨导出为 WAV，或发送到 StemDeck 和 Audacity。 [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/macos.html#stem-separation)

## 使用宿主

以下接入用于离线结果送回。Live 字幕通过独立浮窗显示，无需给播放器安装插件。

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/macos.html#autosubs)

打开媒体，点顶部 OpenCC 按钮。生成后送回原窗口，按提示确认保存；在宿主历史里重开核对字幕和媒体预览。

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/macos.html#subtitle-edit)

打开视频，在顶部点唯一的 OpenCC 命令。发送回当前文档，核对字幕行，另存 SRT 后重开。

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/macos.html#buzz)

点工具栏 OpenCC，需要时在 OpenCC 内选择文件。发送并确认保存到 Buzz History，再双击新条目；如需 SRT，从 Buzz 导出。

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/macos.html#aegisub)

从 Video → Open Video 打开视频。用 OpenCC 菜单唯一命令生成并送回当前文档，检查新增行，保存并重开 ASS。

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/macos.html#vlc)

使用 OpenCC 菜单唯一命令，发送后播放确认字幕。重开视频；如未自动选中，通过 Subtitle → Add Subtitle File 载入保存的 SRT。

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/windows.html#potplayer)

右键视频，选 Subtitles → Subtitle Searching → Search Subtitles on OpenCC。送回后播放确认字幕，重开可使用保存的 SRT。

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/macos.html#iina)

从 OpenCC 菜单打开，送回目标窗口后播放核对。重新打开同一视频以恢复字幕轨，需要通用文件时单独导出 SRT。

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/macos.html#stem-separation)

## OpenCC 设置

点击右上角齿轮。设置标题下显示 OpenCC 2.0.0。

- 选择界面语言，或跟随宿主或系统。界面颜色跟随系统。
- 下载源可选自动、Hugging Face 或 ModelScope。每个模型目录分别记录下载源，新目录默认用自动。
- 选择模型存放文件夹后重新打开 OpenCC。已有文件留在原目录。空目录可能需要重新下载模型和媒体工具。
- 字幕默认保存文件夹立即用于「保存为新的字幕文件」窗口。可用「恢复默认」还原文件夹。

在设置里可以更换音视频下载目录，也可以直接打开文件夹，找到刚下载的视频。

## 常见问题

找不到接收窗口时先核对安装和媒体路径。如要发给 Buzz，打开 Buzz 的历史窗口。仍找不到时，导出字幕并在支持该格式的宿主里打开。若已发送且还需发给其他窗口，请重新生成或使用已导出的文件。

## 模型与性能

- **语音识别** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **字幕翻译** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

逐模型基准覆盖语音识别与文本翻译，按 Windows CPU、NVIDIA CUDA 和 Apple Silicon Metal 记录对应源推理引擎、测试输入、权重和运行时间。原生推理耗时、完整任务耗时和下载耗时分别记录。用模型表确定当前设备上的可用路线，再查看具体对照数据。[模型与性能基准](../benchmarks.md)

模型权重可在首次使用时按需下载。

| 模型与性能 · 2.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[完整基准和测量方法](../benchmarks.md)

### 自研 BS-RoFormer 七轨分离

OpenCC 的 B400 是我们自行训练的七轨 BS-RoFormer，一次分出主唱、和声、吉他、鼓、贝斯、钢琴和其他乐器。 旧版本的性能数据正用无 Python 的原生工具重新验证。 [查看分离实测](../benchmarks.md#stem-separation)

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/)

## 源码和许可

OpenCC 自有代码采用 Apache-2.0。宿主、依赖与模型各自适用相应的授权条款。[构建说明](../../BUILD.md) · [OpenCC 许可证](../../LICENSE) · [第三方说明](../../THIRD_PARTY_NOTICES.md) · [模型条款](../../MODEL-WEIGHTS.md)
