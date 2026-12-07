# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · **Русский** · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC — настольное приложение для создания субтитров с тайм-кодами. Его можно открыть напрямую или из совместимого редактора либо плеера. После загрузки моделей локальные файлы обрабатываются на устройстве.

**Знакомство с OpenCC за 59 секунд**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/ru/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ru/macos.html) · [OpenCC 1.2.2 Руководство пользователя](https://lindazhang1220-rgb.github.io/OpenCC/ru/)

## Ускорение на CPU в Windows

На одном и том же Intel Core i7-14700KF OpenCC снизил RTF нативного инференса на 47,20–70,83 % в десяти оптимизированных конфигурациях распознавания по сравнению с исходными движками. При переводе на CPU RTF снизился на 22,89 % для HY-MT2 1.8B и на 21,87 % для Index-Translate 2B.

| Модель | Бэкенд | Исходный движок | Исходный RTF | RTF OpenCC | Улучшение RTF |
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

При одинаковых входных данных меньший RTF означает более быстрый инференс. Время загрузки модели измеряется отдельно. [Все результаты и методика измерений](../benchmarks.md)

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

## Новости

**[1.2.2](../RELEASE-v1.2.2.md)** · **Двуязычные субтитры**. Выберите распознавание с переводом, затем двуязычные субтитры в настройках результата. Оригинал и перевод каждой реплики имеют общие таймкоды. Отправьте результат в нужное окно или сохраните новый файл SRT.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Двуязычные субтитры">

**[1.2.1](../RELEASE-v1.2.1.md)** B400, B62 и Ensemble разделяют локальные файлы и аудио по поддерживаемым ссылкам на семь дорожек. Выбранные дорожки можно сохранить в WAV или отправить в StemDeck либо Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ru/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ru/macos.html#stem-separation)

## Загрузка

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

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

Нажмите на шестерёнку справа вверху. В заголовке настроек указано OpenCC 1.2.2.

- Выберите язык интерфейса или используйте язык программы-хоста либо системы. Оформление соответствует настройкам системы.
- Выберите Авто, Hugging Face или ModelScope. Источник сохраняется отдельно для каждой папки моделей. Для новой папки действует Авто.
- Выберите папку моделей и откройте OpenCC заново. Существующие файлы остаются на месте. В пустую папку может потребоваться снова загрузить модели и инструменты для медиа.
- Выберите начальную папку для сохранения нового файла субтитров. Изменение применяется сразу. Можно восстановить папку по умолчанию.

В настройках можно сменить папку для загрузки аудио и видео или открыть её напрямую.

## Устранение неполадок

Если окна нет, проверьте интеграцию и путь к файлу. Для отправки в Buzz откройте окно истории Buzz. При необходимости экспортируйте SRT или создайте новый результат для другого окна.

## Модели и производительность

- **Распознавание речи** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Перевод субтитров** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

На Windows x64 поддерживаются CPU и NVIDIA CUDA. На Apple Silicon используется Metal. В таблицах указаны конфигурации моделей, исходные движки, входные данные, время и команды для воспроизведения. [Модели и результаты измерений](../benchmarks.md)

Веса модели могут скачиваться при первом использовании.

| Модели и производительность · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

Чтобы проверить опубликованные показатели без скачивания моделей, выполните эти команды из корня репозитория.

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### Собственная модель BS-RoFormer для разделения на семь дорожек

Мы обучили B400 разделять за один проход основной вокал, бэк-вокал, гитару, ударные, бас, фортепиано и прочие инструменты. Это самая компактная и быстрая семидорожечная модель OpenCC. Веса FP32 для Windows занимают 206,4 МБ. Измеренная скорость разделения составила 5,0× от реального времени на CPU Windows, 7,3× с CUDA и 17,3× на Apple M5 Metal. [Результаты измерений](../../README.md#in-house-bs-roformer--seven-stem-separation)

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
