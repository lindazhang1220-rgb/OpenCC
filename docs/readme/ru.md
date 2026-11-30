# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · **Русский** · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**Ускоренное локальное распознавание речи и перевод субтитров на CPU в Windows.**

OpenCC добавляет локальные модели в AutoSubs, Subtitle Edit и Buzz. Создавать и переводить субтитры можно на компьютере с Windows без дискретной видеокарты.

OpenCC расшифровывает медиафайлы и переводит субтитры на вашем устройстве. В предпросмотре по 20 субтитров на странице можно перейти к нужному тайм-коду. Вся выбранная дорожка отправляется или сохраняется с любой страницы.

## Ускорение на CPU в Windows

На одном и том же Intel Core i7-14700KF OpenCC снизил RTF нативного инференса на 47,20–70,83 % в десяти оптимизированных конфигурациях распознавания по сравнению с исходными движками. При переводе на CPU RTF снизился на 22,89 % для HY-MT2 1.8B и на 21,87 % для Index-Translate 2B.

| Модель | Бэкенд | Исходный движок | Исходный RTF | RTF OpenCC | Улучшение RTF |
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

При одинаковых входных данных меньший RTF означает более быстрый инференс. Время загрузки модели измеряется отдельно. [Все результаты и методика измерений](../benchmarks.md)

## Загрузка

Сначала установите основное приложение с сайта его разработчика. Затем скачайте установщик OpenCC и добавьте плагин. В установщик входят только компоненты OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · Сначала установите оригинальное приложение Buzz, затем настройте локальное подключение OpenCC.

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[Загрузки выпуска](https://github.com/lindazhang1220-rgb/OpenCC/releases) · Контрольные суммы SHA-256 указаны на странице выпуска.

## Установка и использование

1. Закройте приложение, запустите установщик OpenCC и следуйте инструкциям.
2. Выберите медиафайл, запустите обработку и просмотрите результат. В Subtitle Edit передайте его в текущий редактор, где можно отменить действие или сохранить копию. В AutoSubs верните результат в исходное окно или историю расшифровок.
3. Чтобы удалить дополнение, восстановите основное приложение через средство обслуживания OpenCC в Windows или через установщик в macOS. Субтитры и кэш моделей сохраняются.

В Buzz 1.4.5 откройте OpenCC на панели инструментов и сохраните результат в истории Buzz. Buzz 1.4.3–1.4.4 использует локальное подключение. [Buzz](../../integrations/buzz-local/)

## Снимки экрана

![Настройки распознавания и перевода](../screenshots/opencc-model-selection.png)

![Предпросмотр субтитров](../screenshots/opencc-subtitle-preview.png)

## Модели и производительность

- **Распознавание речи** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Перевод субтитров** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

На Windows x64 поддерживаются CPU и NVIDIA CUDA. На Apple Silicon используется Metal. В таблицах указаны конфигурации моделей, исходные движки, входные данные, время и команды для воспроизведения. [Модели и результаты измерений](../benchmarks.md)

Веса модели могут скачиваться при первом использовании.

## Сборка интерфейса

Соберите интерфейс OpenCC на целевой платформе. Движок инференса поставляется в виде скомпилированных библиотек SDK.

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [Русский](../releases/v1.0.0/ru.md)

## Исходный код и лицензии

Собственный код OpenCC распространяется по Apache-2.0. Для приложений, зависимостей и весов моделей действуют их собственные условия. [Инструкция по сборке](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Сторонние компоненты](../../THIRD_PARTY_NOTICES.md) · [Условия использования моделей](../../MODEL-WEIGHTS.md)
