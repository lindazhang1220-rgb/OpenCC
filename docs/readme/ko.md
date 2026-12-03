# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · **한국어** · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC는 타임코드가 있는 자막을 만드는 데스크톱 앱입니다. 직접 또는 호환 편집기나 플레이어에서 열 수 있습니다. 모델 다운로드 후 로컬 파일은 기기에서 처리합니다.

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

## Windows CPU 가속

같은 Intel Core i7-14700KF에서 최적화한 음성 인식 경로 10개의 네이티브 추론 RTF가 각 원본 엔진보다 47.20~70.83% 낮았습니다. CPU 번역에서는 HY-MT2 1.8B가 22.89%, Index-Translate 2B가 21.87% 낮았습니다.

| 모델 | 백엔드 | 원본 엔진 | 원본 RTF | OpenCC RTF | RTF 개선율 |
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

같은 입력에서 RTF가 낮을수록 추론이 빠릅니다. 모델 로딩 시간은 별도로 측정합니다. [전체 벤치마크 및 측정 방법](../benchmarks.md)

## 다운로드

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## 설치

### Windows x64

Windows x64에서 EXE를 실행하세요. 설치 후 시작 메뉴나 호환 앱에서 OpenCC를 여세요.

### macOS 26 · Apple Silicon

Apple 칩과 macOS 26을 사용하는 Mac에서 arm64 DMG와 OpenCC Setup을 차례로 여세요. 설치 후 응용 프로그램에서 OpenCC를 여세요.

설치 프로그램에서 설치된 앱을 찾습니다. 안내가 나오면 작업을 저장하고 해당 앱을 닫으세요. 나중에 앱을 추가할 때는 Scan for hosts를 사용하세요.

**Open Anyway** · 먼저 앱을 열어 보세요. macOS에서 차단하면 완료로 경고를 닫고 Apple 메뉴 → 시스템 설정 → 개인정보 보호 및 보안으로 이동해 보안까지 스크롤하세요. OpenCC Setup 또는 OpenCC 옆의 그래도 열기를 누르고 확인하세요. 인증 창이 뜨면 Mac 로그인 암호를 입력하고 확인을 누르세요. 버튼이 없으면 다시 앱을 열어 보세요. [Apple Support](https://support.apple.com/en-us/102445)

## 자막 만들기

로컬 파일을 선택하거나 지원되는 URL을 붙여 넣습니다. 말하는 언어, 추천 모델, 품질 및 속도 별점을 확인하고 Generate를 누릅니다. 다운로드 중에는 리소스 이름이 표시됩니다. 준비 후 로컬 음영상은 오프라인으로 처리할 수 있습니다.

## 보내기 및 저장

미리보기 목록 위에서 Receiving window를 고르고 Send to host를 누릅니다. 호스트에서 열면 기존 창이 선택됩니다. 직접 열었다면 대상에서 URL 다운로드 원본을 포함해 경로가 같은 파일을 열어야 합니다. Save as a new subtitle file로 별도 SRT를 저장할 수 있습니다. URL을 사용한 경우 입력 미디어에 표시된 다운로드 파일 경로를 복사해 호스트 앱에서 해당 파일을 엽니다.

![OpenCC 1.1.0 · 타임코드 미리보기](../screenshots/opencc-1.1.0-result-preview.png)

## 호스트에서 사용

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[사용 설명서 · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## 문제 해결

대상 창이 없으면 연동과 파일 경로를 확인합니다. Buzz로 보내려면 Buzz의 기록 창을 엽니다. 필요하면 SRT를 내보내거나 다른 창을 위해 새 결과를 생성합니다.

## 모델과 성능

- **음성 인식** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **자막 번역** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64는 CPU 및 NVIDIA CUDA를, Apple Silicon은 Metal을 사용합니다. 모델별 사용 가능 경로와 원본 추론 엔진, 입력, 측정 시간, 재현 명령을 확인할 수 있습니다. [모델 및 벤치마크](../benchmarks.md)

첫 사용 시 필요한 모델 가중치를 다운로드할 수 있습니다.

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [한국어](../releases/v1.0.0/ko.md)

## 소스와 라이선스

OpenCC 자체 소스에는 Apache-2.0이 적용됩니다. 호스트, 종속성, 모델 가중치는 각각의 이용 조건을 따릅니다. [빌드 안내](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [타사 고지](../../THIRD_PARTY_NOTICES.md) · [모델 이용 조건](../../MODEL-WEIGHTS.md)
