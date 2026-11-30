# OpenCC 1.0.0

OpenCC は端末上で音声や動画を文字起こしし、字幕を翻訳します。字幕を 1 ページに 20 件ずつ表示し、タイムコードで移動できます。どのページからでも選択した字幕トラック全体を戻すか保存できます。

[English](../../../RELEASE-v1.0.0.md)

## ダウンロード

最初に配布元からホストアプリをインストールしてください。次に OpenCC インストーラーをダウンロードしてプラグインを追加します。インストーラーには OpenCC のコンポーネントのみが含まれます。

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases)

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · 先に公式の Buzz をインストールし、OpenCC のローカル接続を設定してください。

Apple Silicon · [macOS 26 · Metal](../../macos-requirements.md)

## インストールと使い方

1. ホストアプリを終了し、OpenCC インストーラーを開いて画面の指示に従ってください。
2. メディアを選び、処理とプレビューを行います。Subtitle Edit では現在の編集画面に送り、取り消しや別名保存ができます。AutoSubs では元の画面または文字起こし履歴に戻します。
3. プラグインを削除するには、Windows の OpenCC メンテナンス機能または macOS のインストーラーでホストを復元します。モデルのキャッシュと字幕は保持されます。

## モデルと性能

- **音声認識** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **字幕翻訳** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 は CPU と NVIDIA CUDA に、Apple Silicon は Metal に対応します。モデルごとの対応経路、元の推論エンジン、入力、計測値、再現コマンドを確認できます。 [モデルとベンチマーク](../../benchmarks.md)

## ソースコードとライセンス

OpenCC 独自のソースコードには Apache-2.0 が適用されます。ホスト、依存関係、モデルの重みにはそれぞれの条件が適用されます。 [ビルド手順](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [サードパーティの通知](../../../THIRD_PARTY_NOTICES.md) · [モデルの利用条件](../../../MODEL-WEIGHTS.md)
