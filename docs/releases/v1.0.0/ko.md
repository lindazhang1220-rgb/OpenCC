# OpenCC 1.0.0

OpenCC는 기기에서 미디어를 전사하고 자막을 번역합니다. 한 페이지에 자막 20개를 미리 보고 타임코드로 이동할 수 있습니다. 어느 페이지에서든 선택한 자막 트랙 전체를 보내거나 저장할 수 있습니다.

[English](../../../RELEASE-v1.0.0.md)

## 다운로드

먼저 제작사에서 호스트 앱을 설치하세요. 그런 다음 OpenCC 설치 프로그램을 내려받아 플러그인을 추가하세요. 설치 프로그램에는 OpenCC 구성 요소만 들어 있습니다.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases)

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · 공식 Buzz 앱을 먼저 설치한 다음 OpenCC 로컬 연결을 설정하세요.

Apple Silicon · [macOS 26 · Metal](../../macos-requirements.md)

## 설치 및 사용

1. 호스트 앱을 종료하고 OpenCC 설치 프로그램을 연 다음 안내를 따르세요.
2. 미디어를 선택하고 처리한 뒤 결과를 미리 보세요. Subtitle Edit에서는 현재 편집기로 보내고, 실행을 취소하거나 다른 이름으로 저장할 수 있습니다. AutoSubs에서는 원래 창 또는 전사 기록으로 반환합니다.
3. 플러그인을 제거할 때는 Windows의 OpenCC 유지 관리 기능 또는 macOS 설치 프로그램에서 호스트를 복원하세요. 모델 캐시와 자막은 유지됩니다.

## 모델과 성능

- **음성 인식** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **자막 번역** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64는 CPU 및 NVIDIA CUDA를, Apple Silicon은 Metal을 사용합니다. 모델별 사용 가능 경로와 원본 추론 엔진, 입력, 측정 시간, 재현 명령을 확인할 수 있습니다. [모델 및 벤치마크](../../benchmarks.md)

## 소스와 라이선스

OpenCC 자체 소스에는 Apache-2.0이 적용됩니다. 호스트, 종속성, 모델 가중치는 각각의 이용 조건을 따릅니다. [빌드 안내](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [타사 고지](../../../THIRD_PARTY_NOTICES.md) · [모델 이용 조건](../../../MODEL-WEIGHTS.md)
