# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · **Українська** · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC — настільна програма для створення субтитрів із часовими мітками. Її можна відкрити окремо або з сумісного редактора чи програвача. Після завантаження моделей локальні файли обробляються на пристрої.

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/uk/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/uk/macos.html) · [OpenCC 1.3.0 Посібник користувача](https://lindazhang1220-rgb.github.io/OpenCC/uk/)

## Прискорення на CPU у Windows

Швидкість офлайн-обробки відносно реального часу. **35,5×** означає 35,5 секунди аудіо за секунду нативного інференсу. Windows використовує i7-14700KF і RTX 4090, Mac — Apple M5.

### Розпізнавання мовлення

| | Qwen3-ASR 0.6B | Qwen3-ASR 1.7B | Orukeet | Whisper large-v3 | Whisper large-v3-turbo |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **12,6×†** | **9,2×†** | **67,2×†** | **2,3×†** | **8,6×†** |
| Windows CUDA | 47,8×† | 34,9×† | 77,7×† | 21,3×† | 39,4×† |
| Mac Metal | 23,2×† | 11,8×† | 78,9×† | 8,1×† | 23,3×† |

| | Canary 1B v2 | Cohere general | Cohere Arabic | SenseVoice-Small | GigaAM v3 |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **27,4×†** | **20,2×†** | **14,7×†** | **99,2×†** | **90,0×†** |
| Windows CUDA | 27,8×† | 23,1×† | 33,1×† | — | 82,5×† |
| Mac Metal | 36,8×† | 46,6×† | 41,9×† | — | 207,4×† |

| | Fun-ASR-Nano | Parakeet TDT 0.6B v3 | Rumble-2-Flash 0.5B | Fluid Speech Pro | Hojo ASR v1.5 |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **11,4×†** | **56,9×†** | **35,5×** | **28,4×** | **2,4×** |
| Windows CUDA | — | 82,4×† | 139,2× | 322,0× | 42,6× |
| Mac Metal | — | 65,8×† | 64,7× | 220,5× | 6,1× |

### Прямий переклад мовлення

| | Index-Echo S2TT 2B | Index-Echo S2TT 9B |
| --- | ---: | ---: |
| **Windows CPU** | **3,0×** | **0,82×** |
| Windows CUDA | 39,1× | 12,6× |
| Mac Metal | 6,4× | 2,0× |

### Переклад субтитрів

| | Index-Translate 2B | Index-Translate 9B | Hy-MT2 1.8B | Hy-MT2 7B | TranslateGemma 4B | TranslateGemma 12B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **6,0×†** | **1,9×†** | **6,6×†** | **1,2×†** | — | — |
| Windows CUDA | 45,6×† | 30,6×† | 46,9×† | 22,9×† | 33,0×† | 21,4×† |
| Mac Metal | 18,7×† | 7,3×† | 19,7×† | 5,3×† | 9,2×† | 4,3×† |

| | Hy-MT3 1.8B | Hy-MT3 7B | PLaMo 3 Translate 0.8B | PLaMo 3 Translate 2B | Index-NativeLong 9B v1.1 |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **7,0×** | **1,9×** | **17,7×** | **5,7×** | **1,2×** |
| Windows CUDA | 65,4× | 29,5× | 145,7× | 74,8× | 24,9× |
| Mac Metal | 15,1× | 4,2× | 35,1× | 12,7× | 3,2× |

### Поділ на доріжки

| | B400 | B62 | BS-Karaoke + BS-SW |
| --- | ---: | ---: | ---: |
| **Windows CPU** | **7,9×** | **2,5×** | **0,94×** |
| Windows CUDA | — | — | — |
| Mac Metal | 8,4× | — | — |

† позначає архівні нативні виклики OpenCC 1.0.0. — означає відсутність опублікованого вимірювання. Для перекладу враховано часовий інтервал вихідних субтитрів.

[Вхідні дані, методика й порівняння рушіїв](../benchmarks.md#offline-throughput)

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

## Завантаження

[OpenCC 1.3.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.3.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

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

**Знайомство з OpenCC 1.3.0 за 61 секунд**

https://github.com/user-attachments/assets/fe7ffcce-9460-425f-b3ab-e7cd8fdcda50

## Новини

**[1.3.0](../RELEASE-v1.3.0.md)** · **Прямий переклад мовлення**

Відкрийте файл або підтримуване посилання. Виберіть розпізнавання з перекладом, китайську мову оригіналу та модель розпізнавання Index-Echo S2TT 2B або 9B. Виберіть англійську, японську чи іспанську мову перекладу. Echo виконує обидва завдання, тому окремий вибір моделі перекладу зникає.

Виберіть двомовні субтитри й запустіть обробку. Перевірте пари та збережіть SRT або надішліть результат до програми. Обидва рядки мають спільні часові межі.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/uk/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/uk/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **Двомовні субтитри**. Виберіть розпізнавання з перекладом, а у вмісті результату — двомовні субтитри. Оригінал і переклад кожної репліки мають спільні часові позначки. Надішліть результат у потрібне вікно або збережіть новий файл SRT.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Двомовні субтитри">

**[1.2.1](../RELEASE-v1.2.1.md)** B400, B62 та Ensemble розділяють локальні файли й аудіо за підтримуваними посиланнями на сім доріжок. Вибрані доріжки можна зберегти у WAV або надіслати до StemDeck чи Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/uk/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/uk/macos.html#stem-separation)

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

Натисніть шестірню праворуч угорі. У заголовку налаштувань відображається OpenCC 1.3.0.

- Виберіть мову інтерфейсу або використовуйте мову основної програми чи системи. Вигляд відповідає налаштуванням системи.
- Виберіть Автоматично, Hugging Face або ModelScope. Кожна папка моделей зберігає власне джерело. Для нової папки діє Автоматично.
- Виберіть папку моделей і знову відкрийте OpenCC. Наявні файли залишаться на місці. Для порожньої папки може знадобитися повторно завантажити моделі та медіаінструменти.
- Виберіть початкову папку для збереження нового файлу субтитрів. Зміна діє відразу. Типову папку можна відновити.

У налаштуваннях можна змінити папку для завантаження аудіо й відео або відкрити її безпосередньо.

## Вирішення проблем

Якщо вікна немає, перевірте інтеграцію та шлях. Щоб надіслати результат у Buzz, відкрийте вікно історії Buzz. За потреби експортуйте SRT або створіть результат для іншого вікна ще раз.

## Моделі й продуктивність

- **Розпізнавання мовлення** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **Переклад субтитрів** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64 підтримує CPU та NVIDIA CUDA. Apple Silicon використовує Metal. Таблиці містять доступні конфігурації моделей, вихідні рушії інференсу, вхідні дані, час і команди для відтворення вимірювань. [Моделі й вимірювання](../benchmarks.md)

Ваги моделі можуть завантажуватися під час першого використання.

| Моделі й продуктивність · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[Усі результати й методика вимірювання](../benchmarks.md)

### Власна модель BS-RoFormer для поділу на сім доріжок

Ми навчили B400 за один прохід виділяти основний вокал, бек-вокал, гітару, барабани, бас, фортепіано та інші інструменти. Вимірювання попередніх версій повторно перевіряємо нативними інструментами без Python. [Результати вимірювань](../benchmarks.md#stem-separation)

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
