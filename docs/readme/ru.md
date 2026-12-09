# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · **Русский** · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC — настольное приложение для создания субтитров с тайм-кодами. Его можно открыть напрямую или из совместимого редактора либо плеера. После загрузки моделей локальные файлы обрабатываются на устройстве.

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/ru/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ru/macos.html) · [OpenCC 1.3.0 Руководство пользователя](https://lindazhang1220-rgb.github.io/OpenCC/ru/)

## Ускорение на CPU в Windows

Скорость обработки офлайн в кратности к реальному времени. **35,5×** означает 35,5 секунды аудио за секунду нативного вывода. Windows использует i7-14700KF и RTX 4090, Mac — Apple M5.

### Распознавание речи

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

### Прямой перевод речи

| | Index-Echo S2TT 2B | Index-Echo S2TT 9B |
| --- | ---: | ---: |
| **Windows CPU** | **3,0×** | **0,82×** |
| Windows CUDA | 39,1× | 12,6× |
| Mac Metal | 6,4× | 2,0× |

### Перевод субтитров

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

### Разделение дорожек

| | B400 | B62 | BS-Karaoke + BS-SW |
| --- | ---: | ---: | ---: |
| **Windows CPU** | **7,9×** | **2,5×** | **0,94×** |
| Windows CUDA | — | — | — |
| Mac Metal | 8,4× | — | — |

† отмечает архивные нативные вызовы OpenCC 1.0.0. — означает, что измерение не опубликовано. Для перевода учитывается временной интервал исходных субтитров.

[Входные данные, методика и сравнения движков](../benchmarks.md#offline-throughput)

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

[OpenCC 1.3.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.3.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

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

**Знакомство с OpenCC 1.3.0 за 61 секунд**

https://github.com/user-attachments/assets/47d75154-730e-4a56-8e2a-346c287354e7

## Новости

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

Нажмите на шестерёнку справа вверху. В заголовке настроек указано OpenCC 1.3.0.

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
