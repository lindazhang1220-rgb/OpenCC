# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · **日本語** · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**Windows の CPU で、ローカル音声認識と字幕翻訳を高速化します。**

OpenCC は AutoSubs、Subtitle Edit、Buzz でローカルモデルを使えるようにします。専用 GPU がない Windows PC でも字幕を生成して翻訳できます。

OpenCC は端末上で音声や動画を文字起こしし、字幕を翻訳します。字幕を 1 ページに 20 件ずつ表示し、タイムコードで移動できます。どのページからでも選択した字幕トラック全体を戻すか保存できます。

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

最初に配布元からホストアプリをインストールしてください。次に OpenCC インストーラーをダウンロードしてプラグインを追加します。インストーラーには OpenCC のコンポーネントのみが含まれます。

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · 先に公式の Buzz をインストールし、OpenCC のローカル接続を設定してください。

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[リリースのダウンロード](https://github.com/lindazhang1220-rgb/OpenCC/releases) · インストーラーの SHA-256 はリリースページで確認できます。

## インストールと使い方

1. ホストアプリを終了し、OpenCC インストーラーを開いて画面の指示に従ってください。
2. メディアを選び、処理とプレビューを行います。Subtitle Edit では現在の編集画面に送り、取り消しや別名保存ができます。AutoSubs では元の画面または文字起こし履歴に戻します。
3. プラグインを削除するには、Windows の OpenCC メンテナンス機能または macOS のインストーラーでホストを復元します。モデルのキャッシュと字幕は保持されます。

Buzz 1.4.5 ではツールバーから OpenCC を開き、結果を Buzz の履歴に保存できます。1.4.3～1.4.4 ではローカル接続を使います。 [Buzz](../../integrations/buzz-local/)

## 画面例

![音声認識と翻訳の設定](../screenshots/opencc-model-selection.png)

![字幕プレビュー](../screenshots/opencc-subtitle-preview.png)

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
