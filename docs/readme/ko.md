# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · **한국어** · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**Windows CPU로 로컬 음성 인식과 자막 번역을 가속합니다.**

OpenCC는 AutoSubs, Subtitle Edit, Buzz에서 로컬 모델을 실행합니다. 별도의 GPU가 없는 Windows PC에서도 자막을 만들고 번역할 수 있습니다.

OpenCC는 기기에서 미디어를 전사하고 자막을 번역합니다. 한 페이지에 자막 20개를 미리 보고 타임코드로 이동할 수 있습니다. 어느 페이지에서든 선택한 자막 트랙 전체를 보내거나 저장할 수 있습니다.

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

먼저 제작사에서 호스트 앱을 설치하세요. 그런 다음 OpenCC 설치 프로그램을 내려받아 플러그인을 추가하세요. 설치 프로그램에는 OpenCC 구성 요소만 들어 있습니다.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · 공식 Buzz 앱을 먼저 설치한 다음 OpenCC 로컬 연결을 설정하세요.

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[릴리스 다운로드](https://github.com/lindazhang1220-rgb/OpenCC/releases) · 설치 파일의 SHA-256은 릴리스 페이지에서 확인할 수 있습니다.

## 설치 및 사용

1. 호스트 앱을 종료하고 OpenCC 설치 프로그램을 연 다음 안내를 따르세요.
2. 미디어를 선택하고 처리한 뒤 결과를 미리 보세요. Subtitle Edit에서는 현재 편집기로 보내고, 실행을 취소하거나 다른 이름으로 저장할 수 있습니다. AutoSubs에서는 원래 창 또는 전사 기록으로 반환합니다.
3. 플러그인을 제거할 때는 Windows의 OpenCC 유지 관리 기능 또는 macOS 설치 프로그램에서 호스트를 복원하세요. 모델 캐시와 자막은 유지됩니다.

Buzz 1.4.5에서는 도구 모음에서 OpenCC를 열고 결과를 Buzz 기록에 저장할 수 있습니다. Buzz 1.4.3~1.4.4는 로컬 연결을 사용합니다. [Buzz](../../integrations/buzz-local/)

## 화면 예시

![음성 인식 및 번역 설정](../screenshots/opencc-model-selection.png)

![자막 미리 보기](../screenshots/opencc-subtitle-preview.png)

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
