# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · **Русский** · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
Для файлов выберите OpenCC, для живых субтитров, диктовки и встреч — OpenCC Live. Чтобы переключиться, завершите задачу и вернитесь на главный экран.

- **[OpenCC · Обработка файлов](#opencc-offline)** — Создавайте и переводите субтитры с таймкодами или разделяйте звук на семь дорожек из файлов и поддерживаемых URL.
- **[OpenCC Live](#opencc-live)** — Аудио и видео · Диктовка в поле ввода · Расшифровка встреч

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/ru/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ru/macos.html) · [OpenCC 1.3.0 Руководство пользователя](https://lindazhang1220-rgb.github.io/OpenCC/ru/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="Смотреть видео об OpenCC" width="480">
</a>

[Смотреть видео об OpenCC](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · Обработка файлов

Создавайте и переводите субтитры с таймкодами или разделяйте звук на семь дорожек из файлов и поддерживаемых URL.


Скорость обработки офлайн в кратности к реальному времени. **35,5×** означает 35,5 секунды аудио за секунду нативного вывода. Windows использует i7-14700KF и RTX 4090, Mac — Apple M5.

### Распознавание речи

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

### Прямой перевод речи

| Модель | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3,0×** | 39,1× | 6,4× |
| Index-Echo S2TT 9B | **0,82×** | 12,6× | 2,0× |

### Перевод субтитров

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

### Разделение дорожек

| Модель | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7,8×** | 25,1× | 16,0× |
| B62 | **2,4×** | 19,6× | 3,3× |
| BS-Karaoke + BS-SW | **0,92×** | 10,4× | 2,1× |

— означает, что измерение не опубликовано. Для перевода учитывается временной интервал исходных субтитров.

[Входные данные, методика и сравнения движков](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · Живые субтитры, диктовка и встречи

Выберите язык и устройство. Рекомендованную модель можно сменить. Нужные файлы загрузятся при запуске. Источник загрузки настраивается отдельно в каждом разделе.

- **Аудио и видео** — Выберите приложение до или во время воспроизведения и включите субтитры. Системный звук включает другие приложения и уведомления. По умолчанию при остановке звук и субтитры не сохраняются.
- **Диктовка в поле ввода** — Настройте микрофон и сочетание клавиш. Поставьте курсор в поле, удерживайте клавиши и говорите. Отпустите их для однократной вставки текста. В режиме переключения нажмите ещё раз. Esc отменяет ввод.
- **Расшифровка встреч** — Выберите приложение встречи и микрофон. Не дублируйте источники. Получите согласие и начните запись. После остановки сохраните MP3 и SRT. Для видео включите запись заранее.

Разрешите доступ к микрофону. В macOS также нужны разрешения на запись системного звука и на универсальный доступ для вставки текста.

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/ru/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ru/macos.html#live) · [Данные и методика](../live-performance.md)

### Субтитры на экране

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — В последние пять минут задержка не нарастала постоянно.

Задержка показа совпавших окончаний фраз при обычной скорости (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### Первый текст / Итог / Скорость расчёта

Медиана задержки движка в секундах от начала речи до первого текста и от конца до подтверждения. Скорость равна длительности записи, делённой на время расчёта.

| Модель | Запись | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* Не менее половины совпавших фрагментов подтверждены к концу речи.

### Сравнение одной модели

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | Скорость расчёта | CER |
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

## Загрузка

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

## Установка

При открытии программы установки OpenCC выберите язык установки. Если язык системы поддерживается, он будет выбран автоматически.

### Windows x64

Запустите EXE в Windows x64. После установки откройте OpenCC из меню «Пуск» или из совместимого приложения.

### macOS 26 · Apple Silicon

На Mac с чипом Apple и macOS 26 откройте DMG arm64, затем OpenCC Setup. После установки откройте OpenCC из папки «Программы».

**Open Anyway**

Сначала попробуйте открыть приложение. Если macOS заблокирует его, закройте предупреждение кнопкой «Готово». Откройте меню Apple → «Системные настройки» → «Конфиденциальность и безопасность» и прокрутите до раздела «Безопасность». Нажмите «Всё равно открыть» рядом с OpenCC Setup или OpenCC и подтвердите. Если macOS запросит пароль, введите пароль входа на Mac в системном окне и нажмите OK. Если кнопки нет, снова попробуйте открыть приложение.

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## Создание субтитров

Точность и скорость оцениваются по шкале от 0 до 5. Оценки отображаются с двумя знаками после запятой.

Выберите локальный файл или вставьте поддерживаемый URL. Проверьте язык речи, рекомендуемую модель и оценки качества и скорости. Нажмите Generate. Во время загрузки виден ресурс. Локальные файлы можно обрабатывать без сети после загрузки ресурсов.

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## Отправка и сохранение

В предварительном просмотре выберите Receiving window над списком и нажмите Send to host. При запуске из приложения исходное окно выбрано. Иначе откройте в получателе файл с тем же путём, включая скачанный исходник URL. Save as a new subtitle file сохраняет отдельный SRT. При работе с URL скопируйте путь к скачанному файлу из раздела исходного медиа и откройте этот файл в принимающем приложении.

![OpenCC · Просмотр текста и тайм-кодов](../screenshots/opencc-1.1.0-result-preview.png)

## Новости

**[2.0.0](../RELEASE-v2.0.0.md)** · Для файлов выберите OpenCC, для живых субтитров, диктовки и встреч — OpenCC Live. Чтобы переключиться, завершите задачу и вернитесь на главный экран.

**[1.3.1](../RELEASE-v1.3.1.md)** · Если в Studio нет открытой композиции, выберите в OpenCC StemDeck · New song и нажмите Send to host. StemDeck сохранит и откроет новую композицию с полученными дорожками.

**[1.3.0](../RELEASE-v1.3.0.md)** · **Прямой перевод речи**

Откройте файл или поддерживаемую ссылку. Выберите распознавание с переводом, укажите китайский язык и модель распознавания Index-Echo S2TT 2B или 9B. Выберите перевод на английский, японский или испанский. Echo выполняет обе задачи, поэтому отдельный выбор модели перевода скрывается.

Выберите двуязычные субтитры и запустите обработку. Проверьте пары и сохраните SRT или передайте результат в приложение. Время начала и конца обеих строк совпадает.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ru/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ru/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **Двуязычные субтитры**. Выберите распознавание с переводом, затем двуязычные субтитры в настройках результата. Оригинал и перевод каждой реплики имеют общие таймкоды. Отправьте результат в нужное окно или сохраните новый файл SRT.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Двуязычные субтитры">

**[1.2.1](../RELEASE-v1.2.1.md)** B400, B62 и Ensemble разделяют локальные файлы и аудио по поддерживаемым ссылкам на семь дорожек. Выбранные дорожки можно сохранить в WAV или отправить в StemDeck либо Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ru/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ru/macos.html#stem-separation)

## Работа в приложениях

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ru/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ru/macos.html#autosubs)

Откройте медиафайл, нажмите OpenCC сверху и отправьте результат в исходное окно. Сохраните и снова откройте запись из истории.

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ru/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ru/macos.html#subtitle-edit)

Откройте видео и выберите OpenCC в верхнем меню. Отправьте в исходный документ, проверьте строки, сохраните и откройте SRT.

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ru/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ru/macos.html#buzz)

Нажмите OpenCC на панели и при необходимости выберите файл. Сохраните результат в истории Buzz, откройте его двойным щелчком и при необходимости экспортируйте SRT.

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ru/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ru/macos.html#aegisub)

Откройте видео через Video → Open Video и запустите OpenCC из меню. Отправьте субтитры в текущий документ, сохраните и откройте ASS.

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ru/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ru/macos.html#vlc)

Используйте меню OpenCC. После отправки воспроизведите отрывок. Если при повторном открытии дорожка не выбрана, загрузите сохранённый SRT через меню субтитров.

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ru/windows.html#potplayer)

Щёлкните правой кнопкой по видео и выберите Subtitles → Subtitle Searching → Search Subtitles on OpenCC. Отправьте и проверьте субтитры. Сохранённый SRT можно использовать при повторном открытии видео.

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ru/macos.html#iina)

Используйте меню OpenCC и проверьте субтитры при воспроизведении. Снова откройте это видео, чтобы восстановить дорожку, или экспортируйте отдельный SRT.

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ru/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ru/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ru/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ru/macos.html#stem-separation)

## Настройки OpenCC

Нажмите на шестерёнку справа вверху. В заголовке настроек указано OpenCC 2.0.0.

- Выберите язык интерфейса или используйте язык программы-хоста либо системы. Оформление соответствует настройкам системы.
- Выберите Авто, Hugging Face или ModelScope. Источник сохраняется отдельно для каждой папки моделей. Для новой папки действует Авто.
- Выберите папку моделей и откройте OpenCC заново. Существующие файлы остаются на месте. В пустую папку может потребоваться снова загрузить модели и инструменты для медиа.
- Выберите начальную папку для сохранения нового файла субтитров. Изменение применяется сразу. Можно восстановить папку по умолчанию.

В настройках можно сменить папку для загрузки аудио и видео или открыть её напрямую.

## Устранение неполадок

Если окна нет, проверьте интеграцию и путь к файлу. Для отправки в Buzz откройте окно истории Buzz. При необходимости экспортируйте SRT или создайте новый результат для другого окна.

## Модели и производительность

- **Распознавание речи** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **Перевод субтитров** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

На Windows x64 поддерживаются CPU и NVIDIA CUDA. На Apple Silicon используется Metal. В таблицах указаны конфигурации моделей, исходные движки, входные данные, время и команды для воспроизведения. [Модели и результаты измерений](../benchmarks.md)

Веса модели могут скачиваться при первом использовании.

| Модели и производительность · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[Все результаты и методика измерений](../benchmarks.md)

### Собственная модель BS-RoFormer для разделения на семь дорожек

Мы обучили B400 разделять за один проход основной вокал, бэк-вокал, гитару, ударные, бас, фортепиано и прочие инструменты. Результаты измерений для предыдущих версий повторно проверяются нативными инструментами без Python. [Результаты измерений](../benchmarks.md#stem-separation)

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/)

## Исходный код и лицензии

Собственный код OpenCC распространяется по Apache-2.0. Для приложений, зависимостей и весов моделей действуют их собственные условия. [Инструкция по сборке](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Сторонние компоненты](../../THIRD_PARTY_NOTICES.md) · [Условия использования моделей](../../MODEL-WEIGHTS.md)
