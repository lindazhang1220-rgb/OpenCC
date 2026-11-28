# OpenCC 1.0.0

OpenCC transkrybuje multimedia i tłumaczy napisy na Twoim urządzeniu. Podgląd wyświetla 20 napisów na stronę i pozwala przejść do kodu czasowego. Całą wybraną ścieżkę można przesłać lub zapisać z dowolnej strony.

[English](../../../RELEASE-v1.0.0.md)

## Pobieranie

Najpierw zainstaluj aplikację hosta od jej wydawcy. Następnie pobierz instalator OpenCC, aby dodać wtyczkę. Instalator zawiera wyłącznie składniki OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- SHA-256 · `SHA256SUMS.txt`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.2–1.4.5 · Najpierw zainstaluj oryginalną aplikację Buzz, a potem skonfiguruj połączenie lokalne OpenCC.

Instalator dla Apple Silicon wymaga systemu macOS 15 lub nowszego. Niektóre biblioteki inferencji pobierane na żądanie wymagają systemu macOS 26 lub nowszego.

## Instalacja i użytkowanie

1. Zamknij aplikację, otwórz instalator OpenCC i postępuj zgodnie z instrukcjami.
2. Wybierz plik, rozpocznij przetwarzanie i sprawdź podgląd. W Subtitle Edit wyślij wynik do bieżącego edytora, aby cofnąć operację lub osobno zapisać plik. W AutoSubs odeślij go do pierwotnego okna albo historii transkrypcji.
3. Aby usunąć dodatek, przywróć aplikację hosta przy użyciu funkcji konserwacji OpenCC w Windows lub instalatora w macOS. Napisy i pamięć podręczna modeli zostaną zachowane.

## Modele i wydajność

- **Rozpoznawanie mowy** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Tłumaczenie napisów** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 obsługuje CPU i NVIDIA CUDA, a Apple Silicon używa Metal. Tabele opisują dostępne warianty uruchomienia modeli, oryginalne silniki wnioskowania, wejścia, czasy i polecenia do odtworzenia pomiarów. [Modele i wyniki pomiarów](../../benchmarks.md)

## Kod źródłowy i licencje

Własny kod OpenCC jest dostępny na licencji Apache-2.0. Aplikacje hosta, zależności i wagi modeli podlegają własnym warunkom. [Instrukcja kompilacji](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [Informacje o składnikach zewnętrznych](../../../THIRD_PARTY_NOTICES.md) · [Warunki korzystania z modeli](../../../MODEL-WEIGHTS.md)

