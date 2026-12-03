# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · **Polski** · [Svenska](sv.md)

OpenCC to aplikacja komputerowa do tworzenia napisów z kodem czasowym. Uruchom ją samodzielnie lub z obsługiwanego edytora albo odtwarzacza. Po pobraniu modeli pliki lokalne są przetwarzane na urządzeniu.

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

## Przyspieszenie na CPU w Windows

Na tym samym procesorze Intel Core i7-14700KF OpenCC obniżył RTF natywnej inferencji o 47,20–70,83% w dziesięciu zoptymalizowanych konfiguracjach rozpoznawania w porównaniu z silnikami źródłowymi. Przy tłumaczeniu na CPU RTF spadł o 22,89% dla HY-MT2 1.8B i o 21,87% dla Index-Translate 2B.

| Model | Backend | Silnik źródłowy | Źródłowy RTF | RTF OpenCC | Poprawa RTF |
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

Przy tych samych danych wejściowych niższy RTF oznacza szybszą inferencję. Czas ładowania modelu jest mierzony osobno. [Pełne wyniki i metoda pomiaru](../benchmarks.md)

## Pobieranie

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## Instalacja

### Windows x64

Uruchom plik EXE w Windows x64. Po instalacji otwórz OpenCC z menu Start lub obsługiwanej aplikacji.

### macOS 26 · Apple Silicon

Na Macu z układem Apple i macOS 26 otwórz DMG arm64, a następnie OpenCC Setup. Po instalacji otwórz OpenCC z folderu Aplikacje.

Instalator wykrywa zainstalowane programy. Zapisz pracę i zamknij wskazane programy. Aby dodać aplikację później, użyj Scan for hosts.

**Open Anyway** · Spróbuj otworzyć aplikację. Jeśli macOS ją zablokuje, zamknij komunikat przyciskiem Gotowe. Otwórz menu Apple → Ustawienia systemowe → Prywatność i ochrona i przewiń do sekcji Ochrona. Kliknij Otwórz mimo to przy OpenCC Setup lub OpenCC i potwierdź. Jeśli system poprosi o uwierzytelnienie, wpisz hasło logowania do Maca w oknie macOS i kliknij OK. Jeśli przycisku nie ma, ponownie spróbuj otworzyć aplikację. [Apple Support](https://support.apple.com/en-us/102445)

## Tworzenie napisów

Wybierz plik lokalny lub wklej obsługiwany URL. Sprawdź język nagrania, zalecany model oraz gwiazdki jakości i szybkości. Kliknij Generate. Podczas pobierania pojawia się nazwa zasobu. Po instalacji zasobów pliki lokalne działają offline.

## Wysyłanie i zapisywanie

Nad listą wybierz Receiving window i kliknij Send to host. Przy starcie z programu wybrane jest okno źródłowe. W pozostałych przypadkach odbiorca musi otworzyć plik o tej samej ścieżce, również dla pobrania z URL. Użyj Save as a new subtitle file, aby zapisać osobny SRT. Jeśli używasz adresu URL, skopiuj ścieżkę pobranego pliku widoczną w sekcji mediów wejściowych i otwórz ten plik w aplikacji docelowej.

![OpenCC 1.1.0 · Podgląd tekstu i czasu](../screenshots/opencc-1.1.0-result-preview.png)

## Obsługa w innych aplikacjach

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[Instrukcja użytkownika · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## Rozwiązywanie problemów

Gdy brakuje okna, sprawdź integrację i ścieżkę. Aby wysłać wynik do Buzz, otwórz okno historii Buzz. Możesz też wyeksportować SRT lub wygenerować nowy wynik dla innego okna.

## Modele i wydajność

- **Rozpoznawanie mowy** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Tłumaczenie napisów** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 obsługuje CPU i NVIDIA CUDA, a Apple Silicon używa Metal. Tabele opisują dostępne warianty uruchomienia modeli, oryginalne silniki wnioskowania, wejścia, czasy i polecenia do odtworzenia pomiarów. [Modele i wyniki pomiarów](../benchmarks.md)

Wagi modelu mogą zostać pobrane podczas pierwszego użycia.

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [Polski](../releases/v1.0.0/pl.md)

## Kod źródłowy i licencje

Własny kod OpenCC jest dostępny na licencji Apache-2.0. Aplikacje hosta, zależności i wagi modeli podlegają własnym warunkom. [Instrukcja kompilacji](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Informacje o składnikach zewnętrznych](../../THIRD_PARTY_NOTICES.md) · [Warunki korzystania z modeli](../../MODEL-WEIGHTS.md)
