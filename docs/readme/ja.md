# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · **日本語** · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC はタイムコード付き字幕を作成するデスクトップアプリです。直接起動することも、対応する編集ソフトやプレーヤーから起動することもできます。モデルを取得した後は、ローカルファイルを端末上で処理できます。

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/ja/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ja/macos.html) · [OpenCC 1.3.0 ユーザーマニュアル](https://lindazhang1220-rgb.github.io/OpenCC/ja/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="OpenCC の紹介動画を見る" width="480">
</a>

[OpenCC の紹介動画を見る](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<!-- OpenCC Live 2.0.0 -->
ファイルの処理は OpenCC、リアルタイム字幕、音声入力、会議の文字起こしは OpenCC Live を選びます。作業を終了してホームに戻ると切り替えられます。

[OpenCC Live · Windows](https://lindazhang1220-rgb.github.io/OpenCC/ja/windows.html#live) · [OpenCC Live · macOS](https://lindazhang1220-rgb.github.io/OpenCC/ja/macos.html#live)

## Windows CPU での高速化

オフライン処理の実時間倍率です。**35.5×** は、ネイティブ推論1秒で35.5秒の音声を処理できることを示します。Windows は i7-14700KF と RTX 4090、Mac は Apple M5 を使用しました。

### 音声認識

| モデル | **Windows CPU** | Windows CUDA | Mac Metal |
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

### 音声の直接翻訳

| モデル | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3.0×** | 39.1× | 6.4× |
| Index-Echo S2TT 9B | **0.82×** | 12.6× | 2.0× |

### 字幕翻訳

| モデル | **Windows CPU** | Windows CUDA | Mac Metal |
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

### 音源分離

| モデル | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7.8×** | 25.1× | 16.0× |
| B62 | **2.4×** | 19.6× | 3.3× |
| BS-Karaoke + BS-SW | **0.92×** | 10.4× | 2.1× |

— は公開計測値がない構成です。字幕翻訳では字幕区間の長さを基準にします。

[入力・計測方法・エンジン比較](../benchmarks.md#offline-throughput)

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

## ダウンロード

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

## インストール

OpenCC セットアップを開いたら、インストーラーの言語を選択します。対応している場合はシステムの言語が最初から選択されています。

### Windows x64

Windows x64 で EXE を実行します。インストール後はスタートメニューまたは対応アプリから OpenCC を起動します。

### macOS 26 · Apple Silicon

Apple シリコン搭載の macOS 26 で arm64 DMG を開き、OpenCC Setup を起動します。インストール後は「アプリケーション」から OpenCC を開きます。

**Open Anyway**

まずアプリを開きます。macOS に阻止されたら「完了」で警告を閉じ、Apple メニュー →「システム設定」→「プライバシーとセキュリティ」を開き、「セキュリティ」までスクロールします。OpenCC Setup または OpenCC の横の「このまま開く」を選んで確認します。認証を求められたら macOS のダイアログに Mac のログインパスワードを入力し「OK」を押します。ボタンがなければ再度アプリを開いてください。

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## 字幕の作成

精度と速度のスコアは 0～5 です。小数点以下 2 桁で表示されます。

ローカルファイルか対応 URL を選び、音声の言語、推奨モデル、品質と速度の星を確認し、Generate を選びます。ダウンロード中はリソース名が表示されます。準備後はローカルファイルをオフラインで処理できます。

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## 送信と保存

プレビューの字幕一覧の上にある Receiving window で選択し、Send to host を押します。ホストから開いたときは元のウィンドウが選ばれます。直接開いたときは URL のダウンロード元ファイルを含め、パスが一致するファイルをホストで開きます。Save as a new subtitle file で SRT を保存できます。 URL を使う場合は、入力メディアに表示されたダウンロード済みファイルのパスをコピーし、そのファイルをホストアプリで開きます。

![OpenCC · タイムコードのプレビュー](../screenshots/opencc-1.1.0-result-preview.png)

## 更新情報

**[2.0.0](../RELEASE-v2.0.0.md)** · ファイルの処理は OpenCC、リアルタイム字幕、音声入力、会議の文字起こしは OpenCC Live を選びます。作業を終了してホームに戻ると切り替えられます。

**[1.3.1](../RELEASE-v1.3.1.md)** · Studio で曲を開いていない場合は、OpenCC の送信先で StemDeck · New song を選び、Send to host をクリックします。StemDeck は受け取ったステムを新規曲として保存し、Studio で開きます。

**[1.3.0](../RELEASE-v1.3.0.md)** · **音声の直接翻訳**

ファイルまたは対応する URL を開き、文字起こしと翻訳を選びます。入力言語を中国語にして、文字起こしモデルに Index-Echo S2TT 2B または 9B、翻訳先に英語、日本語、スペイン語のいずれかを指定します。Echo が両方を処理するため、翻訳モデルの欄は非表示になります。

出力に二言語字幕を選び、処理を開始します。プレビューで原文と訳文を確認し、SRT に保存するかホストへ送信します。各ペアの開始と終了は共通です。

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ja/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ja/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **二言語字幕**. 文字起こしと翻訳を選び、結果の内容を二言語字幕に設定します。各字幕の原文と訳文は同じタイムコードで表示されます。送信先のウィンドウを選ぶか、新しい SRT ファイルに保存します。

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="二言語字幕">

**[1.2.1](../RELEASE-v1.2.1.md)** B400、B62、Ensemble でローカルファイルや対応 URL の音源を7つのステムに分離できます。選んだステムを WAV で保存するか、StemDeck または Audacity に送れます。 [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ja/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ja/macos.html#stem-separation)

## ホストでの使い方

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ja/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ja/macos.html#autosubs)

メディアを開き、上部の OpenCC を押します。元のウィンドウに送信して保存し、履歴から字幕を開き直します。

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ja/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ja/macos.html#subtitle-edit)

動画を開き、上部の OpenCC コマンドを使います。現在の文書に送信して行を確認し、SRT を保存して開き直します。

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ja/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ja/macos.html#buzz)

ツールバーの OpenCC を押し、必要ならローカルファイルを選びます。Buzz の履歴に保存し、新しい項目をダブルクリックします。必要に応じて SRT を書き出します。

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ja/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ja/macos.html#aegisub)

Video → Open Video で動画を開き、OpenCC メニューから起動します。現在の文書に送信し、ASS を保存して開き直します。

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ja/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ja/macos.html#vlc)

OpenCC メニューから起動します。送信後は再生して確認します。動画を開き直した際に必要なら字幕メニューから SRT を読み込みます。

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ja/windows.html#potplayer)

動画を右クリックし、Subtitles → Subtitle Searching → Search Subtitles on OpenCC を選択します。送信後に再生し、保存した SRT とともに動画を開き直します。

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ja/macos.html#iina)

OpenCC メニューを使い、送信後に画面を確認します。同じ動画を開き直すと字幕トラックを復元できます。別の用途には SRT を書き出します。

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ja/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ja/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ja/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ja/macos.html#stem-separation)

## OpenCC の設定

右上の歯車を選びます。設定の見出しに OpenCC 1.3.0 が表示されます。

- 表示言語を選ぶか、ホストアプリまたはシステムに合わせます。外観はシステムに従います。
- 自動、Hugging Face、ModelScope から選びます。ダウンロード元はモデルフォルダーごとに記憶され、新規フォルダーでは自動になります。
- モデルの保存先を選んで OpenCC を開き直します。既存ファイルは元の場所に残ります。空のフォルダーではモデルやメディアツールの再ダウンロードが必要な場合があります。
- 新しい字幕ファイルを保存するときの既定フォルダーを選びます。すぐに反映され、既定値に戻せます。

設定では、音声・動画のダウンロード先を変更したり、そのフォルダーを直接開いたりできます。

## トラブルシューティング

送信先が出ない場合は連携とパスを確認します。Buzz に送るには、Buzz の履歴ウィンドウを開きます。必要なら SRT を書き出すか、別のウィンドウ用に字幕を再生成します。

## モデルと性能

- **音声認識** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **字幕翻訳** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64 は CPU と NVIDIA CUDA に、Apple Silicon は Metal に対応します。モデルごとの対応経路、元の推論エンジン、入力、計測値、再現コマンドを確認できます。 [モデルとベンチマーク](../benchmarks.md)

モデルの重みは初回利用時に必要に応じてダウンロードされます。

| モデルと性能 · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[全ベンチマークと計測方法](../benchmarks.md)

### 自社学習した BS-RoFormer による7ステム分離

B400 は自社で学習した7ステム対応の BS-RoFormer です。リードボーカル、コーラス、ギター、ドラム、ベース、ピアノ、その他を一度に分離します。 以前のバージョンの測定結果を、Python を使わないネイティブツールで再検証しています。 [分離ベンチマーク](../benchmarks.md#stem-separation)

## インターフェースのビルド

対象プラットフォームで OpenCC の画面をビルドします。推論エンジンはコンパイル済み SDK ライブラリとして提供されます。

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

## ソースコードとライセンス

OpenCC 独自のソースコードには Apache-2.0 が適用されます。ホスト、依存関係、モデルの重みにはそれぞれの条件が適用されます。 [ビルド手順](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [サードパーティの通知](../../THIRD_PARTY_NOTICES.md) · [モデルの利用条件](../../MODEL-WEIGHTS.md)
