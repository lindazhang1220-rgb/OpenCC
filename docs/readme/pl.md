# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · **Polski** · [Svenska](sv.md)

**Szybsze lokalne rozpoznawanie mowy i tłumaczenie napisów na CPU w Windows.**

OpenCC udostępnia lokalne modele w AutoSubs, Subtitle Edit i Buzz. Napisy można tworzyć i tłumaczyć na komputerze z Windows bez oddzielnej karty graficznej.

OpenCC transkrybuje multimedia i tłumaczy napisy na Twoim urządzeniu. Podgląd wyświetla 20 napisów na stronę i pozwala przejść do kodu czasowego. Całą wybraną ścieżkę można przesłać lub zapisać z dowolnej strony.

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

Najpierw zainstaluj aplikację hosta od jej wydawcy. Następnie pobierz instalator OpenCC, aby dodać wtyczkę. Instalator zawiera wyłącznie składniki OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · Najpierw zainstaluj oryginalną aplikację Buzz, a potem skonfiguruj połączenie lokalne OpenCC.

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[Pobierz wydanie](https://github.com/lindazhang1220-rgb/OpenCC/releases) · Sumy SHA-256 instalatorów znajdują się na stronie wydania.

## Instalacja i użytkowanie

1. Zamknij aplikację, otwórz instalator OpenCC i postępuj zgodnie z instrukcjami.
2. Wybierz plik, rozpocznij przetwarzanie i sprawdź podgląd. W Subtitle Edit wyślij wynik do bieżącego edytora, aby cofnąć operację lub osobno zapisać plik. W AutoSubs odeślij go do pierwotnego okna albo historii transkrypcji.
3. Aby usunąć dodatek, przywróć aplikację hosta przy użyciu funkcji konserwacji OpenCC w Windows lub instalatora w macOS. Napisy i pamięć podręczna modeli zostaną zachowane.

W Buzz 1.4.5 otwórz OpenCC z paska narzędzi i zapisz wynik w historii Buzz. Buzz 1.4.3–1.4.4 korzysta z połączenia lokalnego. [Buzz](../../integrations/buzz-local/)

## Zrzuty ekranu

![Ustawienia rozpoznawania i tłumaczenia](../screenshots/opencc-model-selection.png)

![Podgląd napisów](../screenshots/opencc-subtitle-preview.png)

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
