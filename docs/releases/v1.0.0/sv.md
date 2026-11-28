# OpenCC 1.0.0

OpenCC transkriberar media och översätter undertexter på din enhet. Förhandsgranska 20 undertexter per sida och hoppa direkt till en tidskod. Du kan skicka eller spara hela det valda undertextspåret från vilken sida som helst.

[English](../../../RELEASE-v1.0.0.md)

## Nedladdningar

Installera först värdprogrammet från dess utgivare. Ladda sedan ned installationsprogrammet för OpenCC för att lägga till tillägget. Det innehåller enbart OpenCC-komponenter.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- SHA-256 · `SHA256SUMS.txt`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.2–1.4.5 · Installera först den officiella Buzz-appen och konfigurera sedan den lokala OpenCC-anslutningen.

Installationsprogrammet för Apple Silicon kräver macOS 15 eller senare. Vissa inferensbibliotek som hämtas vid behov kräver macOS 26 eller senare.

## Installation och användning

1. Stäng värdprogrammet, öppna OpenCC-installationsprogrammet och följ anvisningarna.
2. Välj media, kör bearbetningen och kontrollera förhandsgranskningen. I Subtitle Edit skickar du resultatet till den aktiva redigeraren för att kunna ångra eller spara separat. I AutoSubs skickar du tillbaka till ursprungsfönstret eller transkriptionshistoriken.
3. För att ta bort tillägget återställer du värdprogrammet med OpenCC:s underhållsfunktion i Windows eller installationsprogrammet i macOS. Undertexter och modellcache sparas.

## Modeller och prestanda

- **Taligenkänning** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Undertextöversättning** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 stöder CPU och NVIDIA CUDA. Apple Silicon använder Metal. Tabellerna anger alternativ per modell, ursprungliga inferensmotorer, indata, tider och kommandon för att upprepa mätningarna. [Modeller och mätresultat](../../benchmarks.md)

## Källkod och licenser

OpenCC:s egen källkod använder Apache-2.0. Värdprogram, beroenden och modellvikter har egna villkor. [Bygginstruktioner](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [Meddelanden om tredje part](../../../THIRD_PARTY_NOTICES.md) · [Modellvillkor](../../../MODEL-WEIGHTS.md)

