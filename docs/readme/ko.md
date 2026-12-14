# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · **한국어** · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
파일은 OpenCC에서, 실시간 자막과 받아쓰기, 회의 기록은 OpenCC Live에서 처리합니다. 작업을 끝내고 홈으로 돌아가면 전환할 수 있습니다.

- **[OpenCC · 오프라인 처리](#opencc-offline)** — 파일과 지원 URL로 시간 코드 자막을 생성하고 번역하거나 음원을 7개 트랙으로 분리합니다.
- **[OpenCC Live](#opencc-live)** — 오디오 및 동영상 · 커서 위치에 받아쓰기 · 회의 녹음 및 전사

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/ko/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ko/macos.html) · [OpenCC 1.3.0 사용 설명서](https://lindazhang1220-rgb.github.io/OpenCC/ko/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="OpenCC 소개 영상 보기" width="480">
</a>

[OpenCC 소개 영상 보기](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · 오프라인 처리

파일과 지원 URL로 시간 코드 자막을 생성하고 번역하거나 음원을 7개 트랙으로 분리합니다.


오프라인 처리 속도를 실시간 배수로 표시했습니다. **35.5×**는 네이티브 추론 1초당 오디오 35.5초를 처리한다는 뜻입니다. Windows는 i7-14700KF 및 RTX 4090, Mac은 Apple M5로 측정했습니다.

### 음성 인식

| 모델 | **Windows CPU** | Windows CUDA | Mac Metal |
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

### 음성 직접 번역

| 모델 | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3.0×** | 39.1× | 6.4× |
| Index-Echo S2TT 9B | **0.82×** | 12.6× | 2.0× |

### 자막 번역

| 모델 | **Windows CPU** | Windows CUDA | Mac Metal |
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

### 음원 분리

| 모델 | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7.8×** | 25.1× | 16.0× |
| B62 | **2.4×** | 19.6× | 3.3× |
| BS-Karaoke + BS-SW | **0.92×** | 10.4× | 2.1× |

—는 공개 측정값이 없음을 뜻합니다. 자막 번역은 원문 자막이 차지하는 시간을 기준으로 합니다.

[입력·측정 방법·엔진 비교](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · 실시간 자막, 받아쓰기, 회의 전사

언어와 장치를 선택하고 추천 모델을 확인하거나 변경하세요. 시작하면 필요한 파일이 자동으로 다운로드됩니다. 각 화면의 설정에서 다운로드 출처를 선택할 수 있습니다.

- **오디오 및 동영상** — 재생 전에도 앱을 선택할 수 있습니다. 실시간 자막을 켜고 재생하세요. 시스템 오디오에는 다른 앱과 알림 소리도 포함됩니다. 기본 설정에서는 중지하면 자막 창이 닫히며 오디오와 자막은 저장되지 않습니다.
- **커서 위치에 받아쓰기** — 마이크와 단축키를 설정하고 입력란에 커서를 놓으세요. 키를 누른 채 말하고 놓으면 확정된 텍스트가 한 번만 입력됩니다. 전환 모드에서는 다시 눌러 종료합니다. Esc를 누르면 입력이 취소됩니다.
- **회의 녹음 및 전사** — 회의 앱과 마이크를 함께 선택해 양쪽 발언을 담으세요. 같은 소리를 중복 선택하지 마세요. 동의를 받고 시작한 다음 중지하고 저장하면 같은 이름의 MP3와 SRT가 생성됩니다. 동영상은 시작 전에 동시 녹음을 켜세요.

받아쓰기는 마이크 권한이 필요합니다. macOS에서는 재생음에 시스템 오디오 권한, 텍스트 입력에 손쉬운 사용 권한이 필요합니다.

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/ko/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ko/macos.html#live) · [측정 방법 및 데이터](../live-performance.md)

### 실제 화면 자막

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — 마지막 5분 동안 지연이 계속 늘어나지 않았습니다.

정상 속도 재생 중 일치하는 문장 끝의 표시 지연 (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### 첫 글자 / 확정 / 연산 속도

발화 시작부터 첫 글자, 발화 종료부터 확정까지 걸린 엔진 응답 시간의 중앙값입니다(초). 속도는 오디오 길이를 누적 연산 시간으로 나눈 값입니다.

| 모델 | 샘플 | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* 일치한 구간 중 절반 이상은 발화 종료 시 이미 확정되었습니다.

### 동일 모델 비교

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | 연산 속도 | CER |
|---:|---:|---:|---:|
| 231.750 s | **142.003 s** | **1.63×** | 4/447 → 4/447 |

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

## 다운로드

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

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

## 새 소식

**[2.0.0](../RELEASE-v2.0.0.md)** · 파일은 OpenCC에서, 실시간 자막과 받아쓰기, 회의 기록은 OpenCC Live에서 처리합니다. 작업을 끝내고 홈으로 돌아가면 전환할 수 있습니다.

**[1.3.1](../RELEASE-v1.3.1.md)** · Studio에서 곡을 열지 않은 상태라면 OpenCC의 대상에서 StemDeck · New song을 선택하고 Send to host를 클릭합니다. StemDeck이 받은 스템을 새 곡으로 저장하고 엽니다.

**[1.3.0](../RELEASE-v1.3.0.md)** · **음성 직접 번역**

파일이나 지원되는 URL을 열고 전사 및 번역을 선택합니다. 원본 언어는 중국어로, 전사 모델은 Index-Echo S2TT 2B 또는 9B로 설정합니다. 영어, 일본어, 스페인어 중 하나를 선택하세요. Echo가 두 작업을 처리하므로 별도 번역 모델은 표시되지 않습니다.

결과에서 이중 언어 자막을 선택하고 실행합니다. 미리보기에서 원문과 번역을 확인한 후 SRT로 저장하거나 호스트로 보냅니다. 두 줄의 시작 및 종료 시간은 같습니다.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ko/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ko/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **이중 언어 자막**. 전사 및 번역을 선택하고 결과 내용에서 이중 언어 자막을 선택하세요. 각 자막의 원문과 번역문은 같은 시간에 표시됩니다. 받을 창을 선택해 보내거나 새 SRT 파일로 저장하세요.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="이중 언어 자막">

**[1.2.1](../RELEASE-v1.2.1.md)** B400, B62 또는 Ensemble로 로컬 파일이나 지원되는 URL의 음원을 7개 트랙으로 분리할 수 있습니다. 선택한 트랙은 WAV로 저장하거나 StemDeck 또는 Audacity로 보낼 수 있습니다. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ko/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ko/macos.html#stem-separation)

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

오른쪽 위의 톱니바퀴를 선택하세요. 설정 제목에 OpenCC 2.0.0이 표시됩니다.

- 인터페이스 언어를 선택하거나 호스트 앱 또는 시스템의 언어를 따르세요. 테마는 시스템을 따릅니다.
- 자동, Hugging Face 또는 ModelScope를 선택하세요. 다운로드 소스는 모델 폴더별로 저장되며 새 폴더는 자동으로 시작합니다.
- 모델 폴더를 선택한 다음 OpenCC를 다시 여세요. 기존 파일은 원래 위치에 남습니다. 빈 폴더에서는 모델과 미디어 도구를 다시 내려받아야 할 수 있습니다.
- 새 자막 파일을 저장할 때 열리는 폴더를 선택하세요. 즉시 반영되며 기본 폴더로 되돌릴 수 있습니다.

설정에서 오디오와 비디오의 다운로드 폴더를 변경하거나 바로 열 수 있습니다.

## 문제 해결

대상 창이 없으면 연동과 파일 경로를 확인합니다. Buzz로 보내려면 Buzz의 기록 창을 엽니다. 필요하면 SRT를 내보내거나 다른 창을 위해 새 결과를 생성합니다.

## 모델과 성능

- **음성 인식** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **자막 번역** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64는 CPU 및 NVIDIA CUDA를, Apple Silicon은 Metal을 사용합니다. 모델별 사용 가능 경로와 원본 추론 엔진, 입력, 측정 시간, 재현 명령을 확인할 수 있습니다. [모델 및 벤치마크](../benchmarks.md)

첫 사용 시 필요한 모델 가중치를 다운로드할 수 있습니다.

| 모델과 성능 · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[전체 벤치마크 및 측정 방법](../benchmarks.md)

### 자체 학습한 BS-RoFormer 7트랙 분리

B400은 리드 보컬, 백킹 보컬, 기타, 드럼, 베이스, 피아노, 기타 악기를 한 번에 분리하도록 자체 학습한 BS-RoFormer입니다. 이전 버전의 측정 결과를 Python 없이 네이티브 도구로 다시 검증하고 있습니다. [분리 벤치마크](../benchmarks.md#stem-separation)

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
