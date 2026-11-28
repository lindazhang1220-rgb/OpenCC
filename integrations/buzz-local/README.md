# OpenCC connection for a separately installed Buzz

Buzz 1.4.2–1.4.5 can use a custom OpenAI-compatible speech endpoint. This component serves that protocol on IPv4 loopback and runs OpenCC's existing TaskHost. Buzz sends the audio task and receives timed subtitles through its transcription flow. [Buzz preferences](https://chidiwilliams.github.io/buzz/docs/preferences#openai-api-preferences)

Install Buzz from its publisher before running OpenCC Setup. On Windows and Apple Silicon Mac, Setup adds the local connection automatically when it detects a compatible Buzz installation and you click Install. The bridge tests cover transcription, translation, and Buzz's response mapping. Running a task in original Buzz and reopening it from History still needs desktop verification.

## Build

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

After setup, start the OpenCC connection from the installer or the installed OpenCC Connection shortcut. Keep that window open while using Buzz. In Buzz's OpenAI API preferences, enter the local API address and key displayed by OpenCC. Select the OpenAI API transcription backend when starting a task. Use `opencc` as the model identifier if Buzz asks for one.

