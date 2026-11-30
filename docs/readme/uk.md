# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · **Українська** · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**Прискорене локальне розпізнавання мовлення та переклад субтитрів на CPU у Windows.**

OpenCC інтегрує локальні моделі в AutoSubs, Subtitle Edit і Buzz. Створювати й перекладати субтитри можна на комп’ютері з Windows без дискретної відеокарти.

OpenCC транскрибує медіафайли й перекладає субтитри на вашому пристрої. У попередньому перегляді показано 20 субтитрів на сторінку з переходом за таймкодом. Усю вибрану доріжку можна передати або зберегти з будь-якої сторінки.

## Прискорення на CPU у Windows

На тому самому Intel Core i7-14700KF OpenCC знизив RTF нативного інференсу на 47,20–70,83 % у десяти оптимізованих конфігураціях розпізнавання порівняно з початковими рушіями. Для перекладу на CPU RTF знизився на 22,89 % у HY-MT2 1.8B і на 21,87 % у Index-Translate 2B.

| Модель | Бекенд | Початковий рушій | Початковий RTF | RTF OpenCC | Покращення RTF |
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

За однакових вхідних даних нижчий RTF означає швидший інференс. Завантаження моделі вимірюється окремо. [Усі результати й методика вимірювання](../benchmarks.md)

## Завантаження

Спочатку встановіть основну програму з сайту її розробника. Потім завантажте інсталятор OpenCC, щоб додати плагін. Інсталятор містить лише компоненти OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · Спочатку встановіть оригінальну програму Buzz, а потім налаштуйте локальне підключення OpenCC.

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[Завантажити випуск](https://github.com/lindazhang1220-rgb/OpenCC/releases) · Контрольні суми SHA-256 вказано на сторінці випуску.

## Встановлення та використання

1. Закрийте застосунок, відкрийте інсталятор OpenCC і дотримуйтеся вказівок.
2. Виберіть медіафайл, запустіть обробку та перегляньте результат. У Subtitle Edit передайте його до поточного редактора, де дію можна скасувати або зберегти копію. В AutoSubs поверніть результат до початкового вікна або історії.
3. Щоб видалити доповнення, відновіть основну програму через обслуговування OpenCC у Windows або інсталятор у macOS. Субтитри й кеш моделей буде збережено.

У Buzz 1.4.5 відкрийте OpenCC на панелі інструментів і збережіть результат в історії Buzz. Buzz 1.4.3–1.4.4 використовує локальне підключення. [Buzz](../../integrations/buzz-local/)

## Знімки екрана

![Налаштування розпізнавання й перекладу](../screenshots/opencc-model-selection.png)

![Попередній перегляд субтитрів](../screenshots/opencc-subtitle-preview.png)

## Моделі й продуктивність

- **Розпізнавання мовлення** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Переклад субтитрів** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 підтримує CPU та NVIDIA CUDA. Apple Silicon використовує Metal. Таблиці містять доступні конфігурації моделей, вихідні рушії інференсу, вхідні дані, час і команди для відтворення вимірювань. [Моделі й вимірювання](../benchmarks.md)

Ваги моделі можуть завантажуватися під час першого використання.

## Збирання інтерфейсу

Зберіть інтерфейс OpenCC на відповідній платформі. Рушій інференсу постачається як скомпільовані бібліотеки SDK.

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [Українська](../releases/v1.0.0/uk.md)

## Вихідний код і ліцензії

Власний код OpenCC поширюється за Apache-2.0. Основні програми, залежності та ваги моделей мають власні умови використання. [Інструкції зі збирання](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Сторонні компоненти](../../THIRD_PARTY_NOTICES.md) · [Умови використання моделей](../../MODEL-WEIGHTS.md)
