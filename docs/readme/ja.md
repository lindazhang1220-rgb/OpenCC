# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · **日本語** · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC はタイムコード付き字幕を作成するデスクトップアプリです。直接起動することも、対応する編集ソフトやプレーヤーから起動することもできます。モデルを取得した後は、ローカルファイルを端末上で処理できます。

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

## Windows CPU での高速化

同じ Intel Core i7-14700KF で比較したところ、最適化した 10 通りの音声認識構成で、元のエンジンよりネイティブ推論の RTF が 47.20～70.83% 低下しました。CPU 翻訳では HY-MT2 1.8B が 22.89%、Index-Translate 2B が 21.87% 低下しました。

| モデル | バックエンド | 元のエンジン | 元の RTF | OpenCC の RTF | RTF 改善率 |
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

同じ入力では、RTF が低いほど推論が速くなります。モデルの読み込み時間は別に計測します。 [全ベンチマークと計測方法](../benchmarks.md)

## ダウンロード

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## インストール

### Windows x64

Windows x64 で EXE を実行します。インストール後はスタートメニューまたは対応アプリから OpenCC を起動します。

### macOS 26 · Apple Silicon

Apple シリコン搭載の macOS 26 で arm64 DMG を開き、OpenCC Setup を起動します。インストール後は「アプリケーション」から OpenCC を開きます。

インストーラはインストール済みアプリを検出します。指示が出たら作業を保存して対象アプリを終了します。後から追加したアプリには Scan for hosts を使います。

**Open Anyway** · まずアプリを開きます。macOS に阻止されたら「完了」で警告を閉じ、Apple メニュー →「システム設定」→「プライバシーとセキュリティ」を開き、「セキュリティ」までスクロールします。OpenCC Setup または OpenCC の横の「このまま開く」を選んで確認します。認証を求められたら macOS のダイアログに Mac のログインパスワードを入力し「OK」を押します。ボタンがなければ再度アプリを開いてください。 [Apple Support](https://support.apple.com/en-us/102445)

## 字幕の作成

ローカルファイルか対応 URL を選び、音声の言語、推奨モデル、品質と速度の星を確認し、Generate を選びます。ダウンロード中はリソース名が表示されます。準備後はローカルファイルをオフラインで処理できます。

## 送信と保存

プレビューの字幕一覧の上にある Receiving window で選択し、Send to host を押します。ホストから開いたときは元のウィンドウが選ばれます。直接開いたときは URL のダウンロード元ファイルを含め、パスが一致するファイルをホストで開きます。Save as a new subtitle file で SRT を保存できます。 URL を使う場合は、入力メディアに表示されたダウンロード済みファイルのパスをコピーし、そのファイルをホストアプリで開きます。

![OpenCC 1.1.0 · タイムコードのプレビュー](../screenshots/opencc-1.1.0-result-preview.png)

## ホストでの使い方

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[ユーザーマニュアル · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## トラブルシューティング

送信先が出ない場合は連携とパスを確認します。Buzz に送るには、Buzz の履歴ウィンドウを開きます。必要なら SRT を書き出すか、別のウィンドウ用に字幕を再生成します。

## モデルと性能

- **音声認識** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **字幕翻訳** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 は CPU と NVIDIA CUDA に、Apple Silicon は Metal に対応します。モデルごとの対応経路、元の推論エンジン、入力、計測値、再現コマンドを確認できます。 [モデルとベンチマーク](../benchmarks.md)

モデルの重みは初回利用時に必要に応じてダウンロードされます。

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [日本語](../releases/v1.0.0/ja.md)

## ソースコードとライセンス

OpenCC 独自のソースコードには Apache-2.0 が適用されます。ホスト、依存関係、モデルの重みにはそれぞれの条件が適用されます。 [ビルド手順](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [サードパーティの通知](../../THIRD_PARTY_NOTICES.md) · [モデルの利用条件](../../MODEL-WEIGHTS.md)
