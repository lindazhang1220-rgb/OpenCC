# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · **Polski** · [Svenska](sv.md)

OpenCC to aplikacja komputerowa do tworzenia napisów z kodem czasowym. Uruchom ją samodzielnie lub z obsługiwanego edytora albo odtwarzacza. Po pobraniu modeli pliki lokalne są przetwarzane na urządzeniu.

**Poznaj OpenCC w 59 sekund**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/pl/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pl/macos.html) · [OpenCC 1.2.2 Instrukcja użytkownika](https://lindazhang1220-rgb.github.io/OpenCC/pl/)

## Przyspieszenie na CPU w Windows

Na tym samym procesorze Intel Core i7-14700KF OpenCC obniżył RTF natywnej inferencji o 47,20–70,83% w dziesięciu zoptymalizowanych konfiguracjach rozpoznawania w porównaniu z silnikami źródłowymi. Przy tłumaczeniu na CPU RTF spadł o 22,89% dla HY-MT2 1.8B i o 21,87% dla Index-Translate 2B.

| Model | Backend | Silnik źródłowy | Źródłowy RTF | RTF OpenCC | Poprawa RTF |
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

Przy tych samych danych wejściowych niższy RTF oznacza szybszą inferencję. Czas ładowania modelu jest mierzony osobno. [Pełne wyniki i metoda pomiaru](../benchmarks.md)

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

## Aktualności

**[1.2.2](../RELEASE-v1.2.2.md)** · **Napisy dwujęzyczne**. Wybierz transkrypcję z tłumaczeniem, a następnie napisy dwujęzyczne jako zawartość wyniku. Oryginał i tłumaczenie każdego napisu mają te same znaczniki czasu. Wyślij wynik do wybranego okna lub zapisz nowy plik SRT.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Napisy dwujęzyczne">

**[1.2.1](../RELEASE-v1.2.1.md)** Podziel dźwięk z pliku lokalnego lub obsługiwanego adresu URL na siedem ścieżek za pomocą B400, B62 lub Ensemble. Zapisz wybrane ścieżki jako WAV lub wyślij je do StemDeck albo Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pl/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pl/macos.html#stem-separation)

## Pobieranie

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

## Instalacja

Po otwarciu instalatora OpenCC wybierz język instalacji. Jeśli język systemu jest dostępny, będzie już wybrany.

### Windows x64

Uruchom plik EXE w Windows x64. Po instalacji otwórz OpenCC z menu Start lub obsługiwanej aplikacji.

### macOS 26 · Apple Silicon

Na Macu z układem Apple i macOS 26 otwórz DMG arm64, a następnie OpenCC Setup. Po instalacji otwórz OpenCC z folderu Aplikacje.

**Open Anyway**

Spróbuj otworzyć aplikację. Jeśli macOS ją zablokuje, zamknij komunikat przyciskiem Gotowe. Otwórz menu Apple → Ustawienia systemowe → Prywatność i ochrona i przewiń do sekcji Ochrona. Kliknij Otwórz mimo to przy OpenCC Setup lub OpenCC i potwierdź. Jeśli system poprosi o uwierzytelnienie, wpisz hasło logowania do Maca w oknie macOS i kliknij OK. Jeśli przycisku nie ma, ponownie spróbuj otworzyć aplikację.

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## Tworzenie napisów

Dokładność i szybkość są oceniane w skali od 0 do 5, z dokładnością do dwóch miejsc po przecinku.

Wybierz plik lokalny lub wklej obsługiwany URL. Sprawdź język nagrania, zalecany model oraz gwiazdki jakości i szybkości. Kliknij Generate. Podczas pobierania pojawia się nazwa zasobu. Po instalacji zasobów pliki lokalne działają offline.

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## Wysyłanie i zapisywanie

Nad listą wybierz Receiving window i kliknij Send to host. Przy starcie z programu wybrane jest okno źródłowe. W pozostałych przypadkach odbiorca musi otworzyć plik o tej samej ścieżce, również dla pobrania z URL. Użyj Save as a new subtitle file, aby zapisać osobny SRT. Jeśli używasz adresu URL, skopiuj ścieżkę pobranego pliku widoczną w sekcji mediów wejściowych i otwórz ten plik w aplikacji docelowej.

![OpenCC · Podgląd tekstu i czasu](../screenshots/opencc-1.1.0-result-preview.png)

## Obsługa w innych aplikacjach

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pl/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pl/macos.html#autosubs)

Otwórz multimedia i kliknij OpenCC u góry. Wyślij do okna źródłowego, zapisz i otwórz wpis ponownie z historii.

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pl/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pl/macos.html#subtitle-edit)

Otwórz wideo i wybierz OpenCC w górnym menu. Wyślij do dokumentu, sprawdź wiersze, zapisz i otwórz SRT.

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pl/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pl/macos.html#buzz)

Kliknij OpenCC na pasku i w razie potrzeby wybierz plik. Zapisz w historii Buzz, kliknij wpis dwukrotnie i w razie potrzeby wyeksportuj SRT.

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pl/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pl/macos.html#aegisub)

Otwórz wideo przez Video → Open Video i użyj menu OpenCC. Wyślij do bieżącego dokumentu, zapisz i ponownie otwórz ASS.

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pl/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pl/macos.html#vlc)

Użyj menu OpenCC. Po wysłaniu sprawdź napisy podczas odtwarzania. Po ponownym otwarciu w razie potrzeby wczytaj SRT przez menu napisów.

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pl/windows.html#potplayer)

Kliknij prawym przyciskiem i wybierz Subtitles → Subtitle Searching → Search Subtitles on OpenCC. Wyślij, sprawdź obraz i ponownie otwórz wideo z zapisanym plikiem SRT.

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pl/macos.html#iina)

Użyj menu OpenCC. Sprawdź napisy podczas odtwarzania. Ponownie otwórz to samo wideo, aby przywrócić ścieżkę, lub wyeksportuj osobny SRT.

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pl/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pl/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pl/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pl/macos.html#stem-separation)

## Ustawienia OpenCC

Kliknij koło zębate w prawym górnym rogu. Nagłówek ustawień pokazuje OpenCC 1.2.2.

- Wybierz język interfejsu lub użyj języka aplikacji nadrzędnej albo systemu. Wygląd odpowiada ustawieniom systemu.
- Wybierz Automatycznie, Hugging Face lub ModelScope. Każdy folder modeli zapamiętuje źródło. Nowe foldery używają opcji Automatycznie.
- Wybierz folder modeli i otwórz ponownie OpenCC. Dotychczasowe pliki pozostają na miejscu. Pusty folder może wymagać ponownego pobrania modeli i narzędzi multimedialnych.
- Wybierz folder początkowy przy zapisie nowego pliku napisów. Zmiana działa od razu. Możesz przywrócić folder domyślny.

W ustawieniach można zmienić folder pobierania plików audio i wideo lub bezpośrednio go otworzyć.

## Rozwiązywanie problemów

Gdy brakuje okna, sprawdź integrację i ścieżkę. Aby wysłać wynik do Buzz, otwórz okno historii Buzz. Możesz też wyeksportować SRT lub wygenerować nowy wynik dla innego okna.

## Modele i wydajność

- **Rozpoznawanie mowy** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Tłumaczenie napisów** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 obsługuje CPU i NVIDIA CUDA, a Apple Silicon używa Metal. Tabele opisują dostępne warianty uruchomienia modeli, oryginalne silniki wnioskowania, wejścia, czasy i polecenia do odtworzenia pomiarów. [Modele i wyniki pomiarów](../benchmarks.md)

Wagi modelu mogą zostać pobrane podczas pierwszego użycia.

| Modele i wydajność · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

Aby sprawdzić opublikowane wyniki bez pobierania modeli, uruchom te polecenia w katalogu głównym repozytorium.

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### Samodzielnie wytrenowany BS-RoFormer do rozdzielania siedmiu ścieżek

Wytrenowaliśmy B400, by w jednym przebiegu rozdzielał wokal główny, chórki, gitarę, perkusję, bas, fortepian i pozostałe instrumenty. To najmniejszy i najszybszy model siedmiościeżkowy OpenCC. Wagi FP32 dla Windows zajmują 206,4 MB. Zmierzona prędkość wynosi 5,0× w czasie rzeczywistym na CPU Windows, 7,3× z CUDA oraz 17,3× na Apple M5 Metal. [Pomiary separacji](../../README.md#in-house-bs-roformer--seven-stem-separation)

## Kompilacja interfejsu

Skompiluj interfejs OpenCC na odpowiedniej platformie. Silnik inferencji jest dostarczany jako skompilowane biblioteki SDK.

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

## Kod źródłowy i licencje

Własny kod OpenCC jest dostępny na licencji Apache-2.0. Aplikacje hosta, zależności i wagi modeli podlegają własnym warunkom. [Instrukcja kompilacji](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Informacje o składnikach zewnętrznych](../../THIRD_PARTY_NOTICES.md) · [Warunki korzystania z modeli](../../MODEL-WEIGHTS.md)
