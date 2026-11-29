# Use OpenCC in an existing Buzz installation

Install Buzz from its publisher. Close it and run the same OpenCC Setup for Windows x64 or Apple Silicon. You can run Setup again after installing Buzz.

## Buzz 1.4.5 toolbar

1. Open Buzz and select **OpenCC** from its toolbar.
2. Select the recording, choose a device and model, then generate the subtitle preview.
3. Select **Save to Buzz History**. Reopen the result in Buzz History to view it or export it as SRT.

OpenCC runs the inference locally. The first use of a model may require a download. Buzz keeps its own history and exports. In Buzz 1.4.5, the Model column of a saved entry may show Buzz's **OpenAI Whisper API** label even when OpenCC performed the task locally.

This workflow passed on Windows and Apple Silicon with stock Buzz 1.4.5, including saving and reopening subtitles, exporting SRT, and restoring the original Buzz installation.

## Buzz 1.4.3–1.4.4 local connection

1. After installation, choose **Start OpenCC connection** and keep the connection running while using Buzz.
2. In Buzz's OpenAI API preferences, use the local address and access key shown by OpenCC. [Buzz preferences](https://chidiwilliams.github.io/buzz/docs/preferences#openai-api-preferences)
3. Choose **OpenAI Whisper API** in Buzz when starting a transcription. Use `opencc` as the model if Buzz asks. Reopen completed work in Buzz History.

Setup includes this local connection for Buzz 1.4.3 and 1.4.4.

## Build the compatibility bridge

Use the .NET 10 SDK with the win-x64 or osx-arm64 runtime identifier.

    dotnet publish OpenCC.BuzzBridge.csproj -c Release -r osx-arm64 --self-contained -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true

The bridge reads an absolute JSON configuration path and uses the installed OpenCC runtime.

| Field | Value |
| --- | --- |
| schema | OpenCC.BuzzLoopback/1 |
| port | Unprivileged local port |
| accessToken | A random 32-byte token encoded as 64 hex characters |
| runner, runnerSha256 | TaskHostRunner executable and SHA-256 |
| worker, workerSha256 | OpenCC Worker executable and SHA-256 |
| resourceDirectory, catalogueSha256 | OpenCC resource directory and SHA-256 of distribution.json |
| cacheDirectory | OpenCC model cache |
| modelId, backend, device | OpenCC ASR model, CPU/CUDA/Metal backend and device |
| sourceLanguage | Source language code, or auto when the model supports it |
| translationModelId | OpenCC translation model used by Buzz's English translation mode |
