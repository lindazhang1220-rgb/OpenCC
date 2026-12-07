# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · **Українська** · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC — настільна програма для створення субтитрів із часовими мітками. Її можна відкрити окремо або з сумісного редактора чи програвача. Після завантаження моделей локальні файли обробляються на пристрої.

**Знайомство з OpenCC за 59 секунд**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/uk/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/uk/macos.html) · [OpenCC 1.2.2 Посібник користувача](https://lindazhang1220-rgb.github.io/OpenCC/uk/)

## Прискорення на CPU у Windows

На тому самому Intel Core i7-14700KF OpenCC знизив RTF нативного інференсу на 47,20–70,83 % у десяти оптимізованих конфігураціях розпізнавання порівняно з початковими рушіями. Для перекладу на CPU RTF знизився на 22,89 % у HY-MT2 1.8B і на 21,87 % у Index-Translate 2B.

| Модель | Бекенд | Початковий рушій | Початковий RTF | RTF OpenCC | Покращення RTF |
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

За однакових вхідних даних нижчий RTF означає швидший інференс. Завантаження моделі вимірюється окремо. [Усі результати й методика вимірювання](../benchmarks.md)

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

## Новини

**[1.2.2](../RELEASE-v1.2.2.md)** · **Двомовні субтитри**. Виберіть розпізнавання з перекладом, а у вмісті результату — двомовні субтитри. Оригінал і переклад кожної репліки мають спільні часові позначки. Надішліть результат у потрібне вікно або збережіть новий файл SRT.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Двомовні субтитри">

**[1.2.1](../RELEASE-v1.2.1.md)** B400, B62 та Ensemble розділяють локальні файли й аудіо за підтримуваними посиланнями на сім доріжок. Вибрані доріжки можна зберегти у WAV або надіслати до StemDeck чи Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/uk/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/uk/macos.html#stem-separation)

## Завантаження

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

## Встановлення

Відкривши програму встановлення OpenCC, виберіть мову встановлення. Якщо мова системи підтримується, її буде вибрано автоматично.

### Windows x64

Запустіть EXE у Windows x64. Після встановлення відкрийте OpenCC з меню «Пуск» або із сумісної програми.

### macOS 26 · Apple Silicon

На Mac із чипом Apple і macOS 26 відкрийте DMG arm64, а потім OpenCC Setup. Після встановлення відкрийте OpenCC із папки «Програми».

**Open Anyway**

Спочатку спробуйте відкрити програму. Якщо macOS заблокує її, закрийте попередження. Відкрийте меню Apple → «Системні параметри» → «Приватність і безпека» та прокрутіть до розділу «Безпека». Натисніть Open Anyway біля OpenCC Setup або OpenCC та підтвердьте. Якщо macOS просить пароль, уведіть пароль для входу на Mac у системному вікні й натисніть OK. Якщо кнопки немає, спробуйте відкрити програму знову.

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## Створення субтитрів

Точність і швидкість оцінюються за шкалою від 0 до 5. Оцінки відображаються з двома знаками після коми.

Виберіть локальний файл або вставте підтримувану URL-адресу. Перевірте мову мовлення, рекомендовану модель, оцінки якості та швидкості. Натисніть Generate. Під час завантаження показано назву ресурсу. З установленими ресурсами локальні файли можна обробляти офлайн.

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## Надсилання й збереження

Виберіть Receiving window над списком і натисніть Send to host. Після запуску з програми вибране вихідне вікно. Інакше відкрийте в одержувачі файл із тим самим шляхом, включно з оригіналом завантаження з URL. Save as a new subtitle file зберігає окремий SRT. Під час роботи з URL скопіюйте шлях до завантаженого файлу з розділу вхідних медіа й відкрийте цей файл у програмі-отримувачі.

![OpenCC · Перегляд тексту й часу](../screenshots/opencc-1.1.0-result-preview.png)

## Робота в інших програмах

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/uk/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/uk/macos.html#autosubs)

Відкрийте медіа, натисніть OpenCC вгорі й надішліть результат у вихідне вікно. Після збереження знову відкрийте запис з історії.

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/uk/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/uk/macos.html#subtitle-edit)

Відкрийте відео й виберіть OpenCC у верхньому меню. Надішліть результат до документа, перевірте рядки, збережіть і відкрийте SRT.

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/uk/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/uk/macos.html#buzz)

Натисніть OpenCC на панелі, виберіть файл за потреби й збережіть результат в історії Buzz. Подвійним клацанням відкрийте запис або експортуйте SRT.

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/uk/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/uk/macos.html#aegisub)

Відкрийте відео через Video → Open Video та виберіть меню OpenCC. Надішліть у поточний документ, збережіть і відкрийте ASS.

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/uk/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/uk/macos.html#vlc)

Скористайтеся меню OpenCC. Після надсилання відтворіть уривок. Якщо після повторного відкриття доріжку не вибрано, завантажте SRT через меню субтитрів.

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/uk/windows.html#potplayer)

Клацніть відео правою кнопкою й виберіть Subtitles → Subtitle Searching → Search Subtitles on OpenCC. Надішліть і перевірте відтворення, потім відкрийте відео зі збереженим SRT.

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/uk/macos.html#iina)

Скористайтеся меню OpenCC. Після надсилання перевірте субтитри. Знову відкрийте відео, щоб відновити доріжку, або експортуйте окремий SRT.

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/uk/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/uk/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/uk/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/uk/macos.html#stem-separation)

## Налаштування OpenCC

Натисніть шестірню праворуч угорі. У заголовку налаштувань відображається OpenCC 1.2.2.

- Виберіть мову інтерфейсу або використовуйте мову основної програми чи системи. Вигляд відповідає налаштуванням системи.
- Виберіть Автоматично, Hugging Face або ModelScope. Кожна папка моделей зберігає власне джерело. Для нової папки діє Автоматично.
- Виберіть папку моделей і знову відкрийте OpenCC. Наявні файли залишаться на місці. Для порожньої папки може знадобитися повторно завантажити моделі та медіаінструменти.
- Виберіть початкову папку для збереження нового файлу субтитрів. Зміна діє відразу. Типову папку можна відновити.

У налаштуваннях можна змінити папку для завантаження аудіо й відео або відкрити її безпосередньо.

## Вирішення проблем

Якщо вікна немає, перевірте інтеграцію та шлях. Щоб надіслати результат у Buzz, відкрийте вікно історії Buzz. За потреби експортуйте SRT або створіть результат для іншого вікна ще раз.

## Моделі й продуктивність

- **Розпізнавання мовлення** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Переклад субтитрів** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 підтримує CPU та NVIDIA CUDA. Apple Silicon використовує Metal. Таблиці містять доступні конфігурації моделей, вихідні рушії інференсу, вхідні дані, час і команди для відтворення вимірювань. [Моделі й вимірювання](../benchmarks.md)

Ваги моделі можуть завантажуватися під час першого використання.

| Моделі й продуктивність · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

Щоб перевірити опубліковані показники без завантаження моделей, виконайте ці команди з кореня репозиторію.

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### Власна модель BS-RoFormer для поділу на сім доріжок

Ми навчили B400 за один прохід виділяти основний вокал, бек-вокал, гітару, барабани, бас, фортепіано та інші інструменти. Це найкомпактніша й найшвидша семидоріжкова модель OpenCC. Ваги FP32 для Windows займають 206,4 МБ. Виміряна швидкість поділу становить 5,0× від реального часу на CPU Windows, 7,3× із CUDA та 17,3× на Apple M5 Metal. [Результати вимірювань](../../README.md#in-house-bs-roformer--seven-stem-separation)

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/)

## Вихідний код і ліцензії

Власний код OpenCC поширюється за Apache-2.0. Основні програми, залежності та ваги моделей мають власні умови використання. [Інструкції зі збирання](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Сторонні компоненти](../../THIRD_PARTY_NOTICES.md) · [Умови використання моделей](../../MODEL-WEIGHTS.md)
