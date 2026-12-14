# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · **Українська** · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
Для файлів виберіть OpenCC, для субтитрів наживо, диктування й зустрічей — OpenCC Live. Для переходу завершіть завдання й поверніться на головну сторінку.

- **[OpenCC · Обробка файлів](#opencc-offline)** — Створюйте й перекладайте субтитри з часовими кодами або розділяйте звук на сім доріжок із файлів і підтримуваних URL.
- **[OpenCC Live](#opencc-live)** — Аудіо й відео · Диктування в полі вводу · Транскрибування зустрічей

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/uk/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/uk/macos.html) · [OpenCC 1.3.0 Посібник користувача](https://lindazhang1220-rgb.github.io/OpenCC/uk/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="Дивитися відео про OpenCC" width="480">
</a>

[Дивитися відео про OpenCC](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · Обробка файлів

Створюйте й перекладайте субтитри з часовими кодами або розділяйте звук на сім доріжок із файлів і підтримуваних URL.


Швидкість офлайн-обробки відносно реального часу. **35,5×** означає 35,5 секунди аудіо за секунду нативного інференсу. Windows використовує i7-14700KF і RTX 4090, Mac — Apple M5.

### Розпізнавання мовлення

| Модель | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Qwen3-ASR 0.6B | **12,6×** | 47,8× | 23,2× |
| Qwen3-ASR 1.7B | **9,2×** | 34,9× | 11,8× |
| Orukeet | **67,2×** | 77,7× | 78,9× |
| Whisper large-v3 | **2,3×** | 21,3× | 8,1× |
| Whisper large-v3-turbo | **8,6×** | 39,4× | 23,3× |
| Canary 1B v2 | **27,4×** | 27,8× | 36,8× |
| Cohere general | **20,2×** | 23,1× | 46,6× |
| Cohere Arabic | **14,7×** | 33,1× | 41,9× |
| SenseVoice-Small | **99,2×** | — | — |
| GigaAM v3 | **90,0×** | 82,5× | 207,4× |
| Fun-ASR-Nano | **11,4×** | — | — |
| Parakeet TDT 0.6B v3 | **56,9×** | 82,4× | 65,8× |
| Rumble-2-Flash 0.5B | **35,5×** | 139,2× | 64,7× |
| Fluid Speech Pro | **28,4×** | 322,0× | 220,5× |
| Hojo ASR v1.5 | **2,4×** | 42,6× | 6,1× |

### Прямий переклад мовлення

| Модель | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3,0×** | 39,1× | 6,4× |
| Index-Echo S2TT 9B | **0,82×** | 12,6× | 2,0× |

### Переклад субтитрів

| Модель | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Translate 2B | **6,0×** | 45,6× | 18,7× |
| Index-Translate 9B | **1,9×** | 30,6× | 7,3× |
| Hy-MT2 1.8B | **6,6×** | 46,9× | 19,7× |
| Hy-MT2 7B | **1,2×** | 22,9× | 5,3× |
| TranslateGemma 4B | — | 33,0× | 9,2× |
| TranslateGemma 12B | — | 21,4× | 4,3× |
| Hy-MT3 1.8B | **7,0×** | 65,4× | 15,1× |
| Hy-MT3 7B | **1,9×** | 29,5× | 4,2× |
| PLaMo 3 Translate 0.8B | **17,7×** | 145,7× | 35,1× |
| PLaMo 3 Translate 2B | **5,7×** | 74,8× | 12,7× |
| Index-NativeLong 9B v1.1 | **1,2×** | 24,9× | 3,2× |

### Поділ на доріжки

| Модель | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7,8×** | 25,1× | 16,0× |
| B62 | **2,4×** | 19,6× | 3,3× |
| BS-Karaoke + BS-SW | **0,92×** | 10,4× | 2,1× |

— означає відсутність опублікованого вимірювання. Для перекладу враховано часовий інтервал вихідних субтитрів.

[Вхідні дані, методика й порівняння рушіїв](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · Живі субтитри, диктування та зустрічі

Виберіть мову й пристрій. Рекомендовану модель можна змінити. Потрібні файли завантажаться під час запуску. Кожен розділ має власні налаштування завантаження.

- **Аудіо й відео** — Виберіть програму до або під час відтворення й увімкніть субтитри. Системний звук охоплює інші програми та сповіщення. Типово після зупинки звук і субтитри не зберігаються.
- **Диктування в полі вводу** — Налаштуйте мікрофон і клавіші. Поставте курсор у поле, утримуйте клавіші та говоріть. Відпустіть для одноразового вставлення тексту. У режимі перемикання натисніть знову. Esc скасовує введення.
- **Транскрибування зустрічей** — Виберіть програму зустрічі та мікрофон. Не дублюйте джерела. Отримайте згоду й почніть запис. Після зупинки збережіть MP3 і SRT. Для відео ввімкніть запис заздалегідь.

Дозвольте доступ до мікрофона. У macOS також дозвольте запис системного звуку й доступність для вставлення тексту.

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/uk/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/uk/macos.html#live) · [Дані й методика](../live-performance.md)

### Субтитри на екрані

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — За останні п’ять хвилин затримка не зростала безперервно.

Затримка показу зіставлених кінців фраз за звичайної швидкості (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### Перший текст / Остаточний текст / Швидкість обчислень

Медіана затримки рушія в секундах від початку мовлення до першого тексту й від кінця до підтвердження. Швидкість дорівнює тривалості аудіо, поділеній на час обчислень.

| Модель | Зразок | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* Щонайменше половину зіставлених фрагментів підтверджено до кінця мовлення.

### Порівняння однієї моделі

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | Швидкість обчислень | CER |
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

## Завантаження

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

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

## Новини

**[2.0.0](../RELEASE-v2.0.0.md)** · Для файлів виберіть OpenCC, для субтитрів наживо, диктування й зустрічей — OpenCC Live. Для переходу завершіть завдання й поверніться на головну сторінку.

**[1.3.1](../RELEASE-v1.3.1.md)** · Якщо у Studio немає відкритої композиції, виберіть в OpenCC StemDeck · New song і натисніть Send to host. StemDeck збереже й відкриє нову композицію з отриманими доріжками.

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

Натисніть шестірню праворуч угорі. У заголовку налаштувань відображається OpenCC 2.0.0.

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
