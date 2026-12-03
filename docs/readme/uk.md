# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · **Українська** · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC — настільна програма для створення субтитрів із часовими мітками. Її можна відкрити окремо або з сумісного редактора чи програвача. Після завантаження моделей локальні файли обробляються на пристрої.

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

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## Встановлення

### Windows x64

Запустіть EXE у Windows x64. Після встановлення відкрийте OpenCC з меню «Пуск» або із сумісної програми.

### macOS 26 · Apple Silicon

На Mac із чипом Apple і macOS 26 відкрийте DMG arm64, а потім OpenCC Setup. Після встановлення відкрийте OpenCC із папки «Програми».

Інсталятор знаходить встановлені програми. Збережіть свою роботу й закрийте програми за запитом. Щоб підключити програму пізніше, скористайтеся Scan for hosts.

**Open Anyway** · Спочатку спробуйте відкрити програму. Якщо macOS заблокує її, закрийте попередження. Відкрийте меню Apple → «Системні параметри» → «Приватність і безпека» та прокрутіть до розділу «Безпека». Натисніть Open Anyway біля OpenCC Setup або OpenCC та підтвердьте. Якщо macOS просить пароль, уведіть пароль для входу на Mac у системному вікні й натисніть OK. Якщо кнопки немає, спробуйте відкрити програму знову. [Apple Support](https://support.apple.com/en-us/102445)

## Створення субтитрів

Виберіть локальний файл або вставте підтримувану URL-адресу. Перевірте мову мовлення, рекомендовану модель, оцінки якості та швидкості. Натисніть Generate. Під час завантаження показано назву ресурсу. З установленими ресурсами локальні файли можна обробляти офлайн.

## Надсилання й збереження

Виберіть Receiving window над списком і натисніть Send to host. Після запуску з програми вибране вихідне вікно. Інакше відкрийте в одержувачі файл із тим самим шляхом, включно з оригіналом завантаження з URL. Save as a new subtitle file зберігає окремий SRT. Під час роботи з URL скопіюйте шлях до завантаженого файлу з розділу вхідних медіа й відкрийте цей файл у програмі-отримувачі.

![OpenCC 1.1.0 · Перегляд тексту й часу](../screenshots/opencc-1.1.0-result-preview.png)

## Робота в інших програмах

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[Посібник користувача · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## Вирішення проблем

Якщо вікна немає, перевірте інтеграцію та шлях. Щоб надіслати результат у Buzz, відкрийте вікно історії Buzz. За потреби експортуйте SRT або створіть результат для іншого вікна ще раз.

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
