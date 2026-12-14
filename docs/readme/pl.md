# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · **Polski** · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
Wybierz OpenCC do plików lub OpenCC Live do napisów na żywo, dyktowania i spotkań. Zakończ zadanie i wróć do ekranu głównego, aby przełączyć tryb.

- **[OpenCC · Przetwarzanie offline](#opencc-offline)** — Twórz i tłumacz napisy z kodami czasu lub rozdziel dźwięk na siedem ścieżek z plików i obsługiwanych adresów URL.
- **[OpenCC Live](#opencc-live)** — Dźwięk i wideo · Dyktowanie w miejscu kursora · Transkrypcja spotkań

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/pl/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pl/macos.html) · [OpenCC 1.3.0 Instrukcja użytkownika](https://lindazhang1220-rgb.github.io/OpenCC/pl/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="Obejrzyj film przedstawiający OpenCC" width="480">
</a>

[Obejrzyj film przedstawiający OpenCC](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · Przetwarzanie offline

Twórz i tłumacz napisy z kodami czasu lub rozdziel dźwięk na siedem ścieżek z plików i obsługiwanych adresów URL.


Szybkość przetwarzania offline jako wielokrotność czasu rzeczywistego. **35,5×** oznacza 35,5 sekundy dźwięku na sekundę natywnego wnioskowania. Windows używa i7-14700KF i RTX 4090, a Mac Apple M5.

### Rozpoznawanie mowy

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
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

### Bezpośrednie tłumaczenie mowy

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3,0×** | 39,1× | 6,4× |
| Index-Echo S2TT 9B | **0,82×** | 12,6× | 2,0× |

### Tłumaczenie napisów

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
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

### Rozdzielanie ścieżek

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7,8×** | 25,1× | 16,0× |
| B62 | **2,4×** | 19,6× | 3,3× |
| BS-Karaoke + BS-SW | **0,92×** | 10,4× | 2,1× |

— oznacza brak opublikowanego pomiaru. Dla tłumaczenia liczy się zakres czasu napisów źródłowych.

[Dane wejściowe, metoda pomiaru i porównania](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · Napisy na żywo, dyktowanie i spotkania

Wybierz język i urządzenie. Proponowany model można zmienić. Brakujące pliki zostaną pobrane po uruchomieniu. Źródło pobierania ustawia się osobno.

- **Dźwięk i wideo** — Wybierz aplikację przed odtwarzaniem lub w jego trakcie i włącz napisy. Dźwięk systemowy obejmuje też inne aplikacje i powiadomienia. Domyślnie zatrzymanie zamyka okno bez zapisywania dźwięku i napisów.
- **Dyktowanie w miejscu kursora** — Ustaw mikrofon i skrót. Umieść kursor w polu, przytrzymaj skrót i mów. Zwolnij klawisze, aby wstawić tekst jeden raz. W trybie przełączania naciśnij ponownie. Esc anuluje.
- **Transkrypcja spotkań** — Wybierz aplikację spotkania i mikrofon. Nie dubluj źródeł. Uzyskaj zgodę i rozpocznij. Po zatrzymaniu zapisz MP3 i SRT. W przypadku wideo włącz nagrywanie przed rozpoczęciem.

Zezwól na dostęp do mikrofonu. W macOS zezwól też na nagrywanie dźwięku systemowego i dostępność do wstawiania tekstu.

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/pl/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pl/macos.html#live) · [Dane i metoda](../live-performance.md)

### Napisy na ekranie

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — W ostatnich pięciu minutach opóźnienie nie rosło stale.

Opóźnienie wyświetlania dopasowanych końców zdań przy normalnej prędkości (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### Pierwszy tekst / Zatwierdzenie / Szybkość obliczeń

Mediana opóźnienia silnika w sekundach od początku mowy do pierwszego tekstu i od końca do zatwierdzenia. Szybkość to czas nagrania podzielony przez czas obliczeń.

| Model | Próbka | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* Co najmniej połowa pasujących fragmentów była zatwierdzona na końcu wypowiedzi.

### Porównanie tego samego modelu

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | Szybkość obliczeń | CER |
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

## Pobieranie

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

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

## Aktualności

**[2.0.0](../RELEASE-v2.0.0.md)** · Wybierz OpenCC do plików lub OpenCC Live do napisów na żywo, dyktowania i spotkań. Zakończ zadanie i wróć do ekranu głównego, aby przełączyć tryb.

**[1.3.1](../RELEASE-v1.3.1.md)** · Jeśli w Studio nie ma otwartego utworu, wybierz w OpenCC StemDeck · New song i kliknij Send to host. StemDeck zapisze i otworzy nowy utwór z otrzymanymi ścieżkami.

**[1.3.0](../RELEASE-v1.3.0.md)** · **Bezpośrednie tłumaczenie mowy**

Otwórz plik lub obsługiwany adres URL. Wybierz transkrypcję z tłumaczeniem, język chiński jako źródłowy i model transkrypcji Index-Echo S2TT 2B lub 9B. Wybierz angielski, japoński lub hiszpański. Echo wykonuje oba zadania, więc pole modelu tłumaczenia znika.

Wybierz napisy dwujęzyczne i rozpocznij przetwarzanie. Sprawdź pary i zapisz SRT lub wyślij wynik do aplikacji. Obie linie mają ten sam czas początku i końca.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pl/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pl/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **Napisy dwujęzyczne**. Wybierz transkrypcję z tłumaczeniem, a następnie napisy dwujęzyczne jako zawartość wyniku. Oryginał i tłumaczenie każdego napisu mają te same znaczniki czasu. Wyślij wynik do wybranego okna lub zapisz nowy plik SRT.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Napisy dwujęzyczne">

**[1.2.1](../RELEASE-v1.2.1.md)** Podziel dźwięk z pliku lokalnego lub obsługiwanego adresu URL na siedem ścieżek za pomocą B400, B62 lub Ensemble. Zapisz wybrane ścieżki jako WAV lub wyślij je do StemDeck albo Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pl/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pl/macos.html#stem-separation)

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

Kliknij koło zębate w prawym górnym rogu. Nagłówek ustawień pokazuje OpenCC 2.0.0.

- Wybierz język interfejsu lub użyj języka aplikacji nadrzędnej albo systemu. Wygląd odpowiada ustawieniom systemu.
- Wybierz Automatycznie, Hugging Face lub ModelScope. Każdy folder modeli zapamiętuje źródło. Nowe foldery używają opcji Automatycznie.
- Wybierz folder modeli i otwórz ponownie OpenCC. Dotychczasowe pliki pozostają na miejscu. Pusty folder może wymagać ponownego pobrania modeli i narzędzi multimedialnych.
- Wybierz folder początkowy przy zapisie nowego pliku napisów. Zmiana działa od razu. Możesz przywrócić folder domyślny.

W ustawieniach można zmienić folder pobierania plików audio i wideo lub bezpośrednio go otworzyć.

## Rozwiązywanie problemów

Gdy brakuje okna, sprawdź integrację i ścieżkę. Aby wysłać wynik do Buzz, otwórz okno historii Buzz. Możesz też wyeksportować SRT lub wygenerować nowy wynik dla innego okna.

## Modele i wydajność

- **Rozpoznawanie mowy** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **Tłumaczenie napisów** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64 obsługuje CPU i NVIDIA CUDA, a Apple Silicon używa Metal. Tabele opisują dostępne warianty uruchomienia modeli, oryginalne silniki wnioskowania, wejścia, czasy i polecenia do odtworzenia pomiarów. [Modele i wyniki pomiarów](../benchmarks.md)

Wagi modelu mogą zostać pobrane podczas pierwszego użycia.

| Modele i wydajność · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[Pełne wyniki i metoda pomiaru](../benchmarks.md)

### Samodzielnie wytrenowany BS-RoFormer do rozdzielania siedmiu ścieżek

Wytrenowaliśmy B400, by w jednym przebiegu rozdzielał wokal główny, chórki, gitarę, perkusję, bas, fortepian i pozostałe instrumenty. Wyniki poprzednich wersji są ponownie sprawdzane przy użyciu narzędzi natywnych bez Pythona. [Pomiary separacji](../benchmarks.md#stem-separation)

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
