# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · **한국어** · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC는 타임코드가 있는 자막을 만드는 데스크톱 앱입니다. 직접 또는 호환 편집기나 플레이어에서 열 수 있습니다. 모델 다운로드 후 로컬 파일은 기기에서 처리합니다.

**59초로 보는 OpenCC 소개**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/ko/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ko/macos.html) · [OpenCC 1.2.2 사용 설명서](https://lindazhang1220-rgb.github.io/OpenCC/ko/)

## Windows CPU 가속

같은 Intel Core i7-14700KF에서 최적화한 음성 인식 경로 10개의 네이티브 추론 RTF가 각 원본 엔진보다 47.20~70.83% 낮았습니다. CPU 번역에서는 HY-MT2 1.8B가 22.89%, Index-Translate 2B가 21.87% 낮았습니다.

| 모델 | 백엔드 | 원본 엔진 | 원본 RTF | OpenCC RTF | RTF 개선율 |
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

같은 입력에서 RTF가 낮을수록 추론이 빠릅니다. 모델 로딩 시간은 별도로 측정합니다. [전체 벤치마크 및 측정 방법](../benchmarks.md)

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

## 새 소식

**[1.2.2](../RELEASE-v1.2.2.md)** · **이중 언어 자막**. 전사 및 번역을 선택하고 결과 내용에서 이중 언어 자막을 선택하세요. 각 자막의 원문과 번역문은 같은 시간에 표시됩니다. 받을 창을 선택해 보내거나 새 SRT 파일로 저장하세요.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="이중 언어 자막">

**[1.2.1](../RELEASE-v1.2.1.md)** B400, B62 또는 Ensemble로 로컬 파일이나 지원되는 URL의 음원을 7개 트랙으로 분리할 수 있습니다. 선택한 트랙은 WAV로 저장하거나 StemDeck 또는 Audacity로 보낼 수 있습니다. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ko/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ko/macos.html#stem-separation)

## 다운로드

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

## 설치

OpenCC 설치 프로그램을 열고 설치 언어를 선택하세요. 지원되는 경우 시스템 언어가 미리 선택됩니다.

### Windows x64

Windows x64에서 EXE를 실행하세요. 설치 후 시작 메뉴나 호환 앱에서 OpenCC를 여세요.

### macOS 26 · Apple Silicon

Apple 칩과 macOS 26을 사용하는 Mac에서 arm64 DMG와 OpenCC Setup을 차례로 여세요. 설치 후 응용 프로그램에서 OpenCC를 여세요.

**Open Anyway**

먼저 앱을 열어 보세요. macOS에서 차단하면 완료로 경고를 닫고 Apple 메뉴 → 시스템 설정 → 개인정보 보호 및 보안으로 이동해 보안까지 스크롤하세요. OpenCC Setup 또는 OpenCC 옆의 그래도 열기를 누르고 확인하세요. 인증 창이 뜨면 Mac 로그인 암호를 입력하고 확인을 누르세요. 버튼이 없으면 다시 앱을 열어 보세요.

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## 자막 만들기

정확도와 속도 점수는 0점에서 5점까지이며 소수점 둘째 자리까지 표시됩니다.

로컬 파일을 선택하거나 지원되는 URL을 붙여 넣습니다. 말하는 언어, 추천 모델, 정확도와 속도 점수를 확인하고 Generate를 누릅니다. 다운로드 중에는 리소스 이름이 표시됩니다. 준비 후 로컬 음영상은 오프라인으로 처리할 수 있습니다.

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## 보내기 및 저장

미리보기 목록 위에서 Receiving window를 고르고 Send to host를 누릅니다. 호스트에서 열면 기존 창이 선택됩니다. 직접 열었다면 대상에서 URL 다운로드 원본을 포함해 경로가 같은 파일을 열어야 합니다. Save as a new subtitle file로 별도 SRT를 저장할 수 있습니다. URL을 사용한 경우 입력 미디어에 표시된 다운로드 파일 경로를 복사해 호스트 앱에서 해당 파일을 엽니다.

![OpenCC · 타임코드 미리보기](../screenshots/opencc-1.1.0-result-preview.png)

## 호스트에서 사용

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ko/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ko/macos.html#autosubs)

미디어를 연 뒤 상단의 OpenCC를 누릅니다. 원래 창으로 보내 저장하고 기록에서 다시 엽니다.

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ko/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ko/macos.html#subtitle-edit)

동영상을 열고 상단 OpenCC 명령을 선택합니다. 원본 문서로 보내 줄을 확인한 뒤 SRT로 저장하고 다시 엽니다.

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ko/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ko/macos.html#buzz)

도구 모음의 OpenCC를 누르고 필요하면 파일을 선택합니다. Buzz 기록에 보내고 저장한 뒤 항목을 두 번 클릭합니다. 필요한 경우 SRT를 내보냅니다.

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ko/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ko/macos.html#aegisub)

Video → Open Video에서 영상 파일을 엽니다. OpenCC 메뉴에서 시작하고 문서로 보낸 뒤 ASS를 저장하고 다시 엽니다.

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ko/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ko/macos.html#vlc)

OpenCC 메뉴에서 열고 보낸 뒤 재생하여 확인합니다. 영상을 다시 열 때 필요하면 자막 메뉴에서 저장한 SRT를 불러옵니다.

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ko/windows.html#potplayer)

동영상에서 오른쪽 버튼을 눌러 Subtitles → Subtitle Searching → Search Subtitles on OpenCC를 선택합니다. 전송 후 화면을 확인하고 저장한 SRT로 영상을 다시 엽니다.

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ko/macos.html#iina)

OpenCC 메뉴에서 열고 받은 자막이 보이는지 확인합니다. 같은 영상을 다시 열어 트랙을 복원하고 필요한 경우 별도 SRT를 저장합니다.

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ko/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ko/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ko/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ko/macos.html#stem-separation)

## OpenCC 설정

오른쪽 위의 톱니바퀴를 선택하세요. 설정 제목에 OpenCC 1.2.2이 표시됩니다.

- 인터페이스 언어를 선택하거나 호스트 앱 또는 시스템의 언어를 따르세요. 테마는 시스템을 따릅니다.
- 자동, Hugging Face 또는 ModelScope를 선택하세요. 다운로드 소스는 모델 폴더별로 저장되며 새 폴더는 자동으로 시작합니다.
- 모델 폴더를 선택한 다음 OpenCC를 다시 여세요. 기존 파일은 원래 위치에 남습니다. 빈 폴더에서는 모델과 미디어 도구를 다시 내려받아야 할 수 있습니다.
- 새 자막 파일을 저장할 때 열리는 폴더를 선택하세요. 즉시 반영되며 기본 폴더로 되돌릴 수 있습니다.

설정에서 오디오와 비디오의 다운로드 폴더를 변경하거나 바로 열 수 있습니다.

## 문제 해결

대상 창이 없으면 연동과 파일 경로를 확인합니다. Buzz로 보내려면 Buzz의 기록 창을 엽니다. 필요하면 SRT를 내보내거나 다른 창을 위해 새 결과를 생성합니다.

## 모델과 성능

- **음성 인식** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **자막 번역** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64는 CPU 및 NVIDIA CUDA를, Apple Silicon은 Metal을 사용합니다. 모델별 사용 가능 경로와 원본 추론 엔진, 입력, 측정 시간, 재현 명령을 확인할 수 있습니다. [모델 및 벤치마크](../benchmarks.md)

첫 사용 시 필요한 모델 가중치를 다운로드할 수 있습니다.

| 모델과 성능 · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

모델을 다운로드하지 않고 공개된 수치를 검산하려면 저장소 루트에서 다음 명령을 실행하세요.

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### 자체 학습한 BS-RoFormer 7트랙 분리

B400은 리드 보컬, 백킹 보컬, 기타, 드럼, 베이스, 피아노, 기타 악기를 한 번에 분리하도록 자체 학습한 BS-RoFormer입니다. OpenCC의 7트랙 모델 중 가장 작고 빠르며 Windows FP32 가중치는 206.4 MB입니다. 분리 실측 속도는 실시간 대비 Windows CPU 5.0배, CUDA 7.3배, Apple M5 Metal 17.3배입니다. [분리 벤치마크](../../README.md#in-house-bs-roformer--seven-stem-separation)

## 인터페이스 빌드

대상 플랫폼에서 OpenCC 인터페이스를 빌드합니다. 추론 엔진은 컴파일된 SDK 라이브러리로 제공됩니다.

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

## 소스와 라이선스

OpenCC 자체 소스에는 Apache-2.0이 적용됩니다. 호스트, 종속성, 모델 가중치는 각각의 이용 조건을 따릅니다. [빌드 안내](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [타사 고지](../../THIRD_PARTY_NOTICES.md) · [모델 이용 조건](../../MODEL-WEIGHTS.md)
