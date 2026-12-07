# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · **日本語** · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC はタイムコード付き字幕を作成するデスクトップアプリです。直接起動することも、対応する編集ソフトやプレーヤーから起動することもできます。モデルを取得した後は、ローカルファイルを端末上で処理できます。

**59秒で見る OpenCC の紹介**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/ja/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ja/macos.html) · [OpenCC 1.2.2 ユーザーマニュアル](https://lindazhang1220-rgb.github.io/OpenCC/ja/)

## Windows CPU での高速化

同じ Intel Core i7-14700KF で比較したところ、最適化した 10 通りの音声認識構成で、元のエンジンよりネイティブ推論の RTF が 47.20～70.83% 低下しました。CPU 翻訳では HY-MT2 1.8B が 22.89%、Index-Translate 2B が 21.87% 低下しました。

| モデル | バックエンド | 元のエンジン | 元の RTF | OpenCC の RTF | RTF 改善率 |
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

同じ入力では、RTF が低いほど推論が速くなります。モデルの読み込み時間は別に計測します。 [全ベンチマークと計測方法](../benchmarks.md)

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

## 更新情報

**[1.2.2](../RELEASE-v1.2.2.md)** · **二言語字幕**. 文字起こしと翻訳を選び、結果の内容を二言語字幕に設定します。各字幕の原文と訳文は同じタイムコードで表示されます。送信先のウィンドウを選ぶか、新しい SRT ファイルに保存します。

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="二言語字幕">

**[1.2.1](../RELEASE-v1.2.1.md)** B400、B62、Ensemble でローカルファイルや対応 URL の音源を7つのステムに分離できます。選んだステムを WAV で保存するか、StemDeck または Audacity に送れます。 [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ja/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ja/macos.html#stem-separation)

## ダウンロード

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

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

右上の歯車を選びます。設定の見出しに OpenCC 1.2.2 が表示されます。

- 表示言語を選ぶか、ホストアプリまたはシステムに合わせます。外観はシステムに従います。
- 自動、Hugging Face、ModelScope から選びます。ダウンロード元はモデルフォルダーごとに記憶され、新規フォルダーでは自動になります。
- モデルの保存先を選んで OpenCC を開き直します。既存ファイルは元の場所に残ります。空のフォルダーではモデルやメディアツールの再ダウンロードが必要な場合があります。
- 新しい字幕ファイルを保存するときの既定フォルダーを選びます。すぐに反映され、既定値に戻せます。

設定では、音声・動画のダウンロード先を変更したり、そのフォルダーを直接開いたりできます。

## トラブルシューティング

送信先が出ない場合は連携とパスを確認します。Buzz に送るには、Buzz の履歴ウィンドウを開きます。必要なら SRT を書き出すか、別のウィンドウ用に字幕を再生成します。

## モデルと性能

- **音声認識** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **字幕翻訳** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 は CPU と NVIDIA CUDA に、Apple Silicon は Metal に対応します。モデルごとの対応経路、元の推論エンジン、入力、計測値、再現コマンドを確認できます。 [モデルとベンチマーク](../benchmarks.md)

モデルの重みは初回利用時に必要に応じてダウンロードされます。

| モデルと性能 · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

モデルをダウンロードせずに公表値を検算するには、リポジトリのルートで次のコマンドを実行します。

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### 自社学習した BS-RoFormer による7ステム分離

B400 は自社で学習した7ステム対応の BS-RoFormer です。リードボーカル、コーラス、ギター、ドラム、ベース、ピアノ、その他を一度に分離します。OpenCC で最小かつ最速の7ステムモデルで、Windows の FP32 重みは 206.4 MB。実測速度は Windows CPU で実時間の5.0倍、CUDA で7.3倍、Apple M5 Metal で17.3倍です。 [分離ベンチマーク](../../README.md#in-house-bs-roformer--seven-stem-separation)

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
