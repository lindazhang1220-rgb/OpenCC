# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · **Русский** · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC — настольное приложение для создания субтитров с тайм-кодами. Его можно открыть напрямую или из совместимого редактора либо плеера. После загрузки моделей локальные файлы обрабатываются на устройстве.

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

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## Установка

### Windows x64

Запустите EXE в Windows x64. После установки откройте OpenCC из меню «Пуск» или из совместимого приложения.

### macOS 26 · Apple Silicon

На Mac с чипом Apple и macOS 26 откройте DMG arm64, затем OpenCC Setup. После установки откройте OpenCC из папки «Программы».

Установщик находит установленные приложения. Сохраните работу и закройте нужные приложения по запросу. Чтобы подключить программу позже, используйте Scan for hosts.

**Open Anyway** · Сначала попробуйте открыть приложение. Если macOS заблокирует его, закройте предупреждение кнопкой «Готово». Откройте меню Apple → «Системные настройки» → «Конфиденциальность и безопасность» и прокрутите до раздела «Безопасность». Нажмите «Всё равно открыть» рядом с OpenCC Setup или OpenCC и подтвердите. Если macOS запросит пароль, введите пароль входа на Mac в системном окне и нажмите OK. Если кнопки нет, снова попробуйте открыть приложение. [Apple Support](https://support.apple.com/en-us/102445)

## Создание субтитров

Выберите локальный файл или вставьте поддерживаемый URL. Проверьте язык речи, рекомендуемую модель и оценки качества и скорости. Нажмите Generate. Во время загрузки виден ресурс. Локальные файлы можно обрабатывать без сети после загрузки ресурсов.

## Отправка и сохранение

В предварительном просмотре выберите Receiving window над списком и нажмите Send to host. При запуске из приложения исходное окно выбрано. Иначе откройте в получателе файл с тем же путём, включая скачанный исходник URL. Save as a new subtitle file сохраняет отдельный SRT. При работе с URL скопируйте путь к скачанному файлу из раздела исходного медиа и откройте этот файл в принимающем приложении.

![OpenCC 1.1.0 · Просмотр текста и тайм-кодов](../screenshots/opencc-1.1.0-result-preview.png)

## Работа в приложениях

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[Руководство пользователя · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## Устранение неполадок

Если окна нет, проверьте интеграцию и путь к файлу. Для отправки в Buzz откройте окно истории Buzz. При необходимости экспортируйте SRT или создайте новый результат для другого окна.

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
