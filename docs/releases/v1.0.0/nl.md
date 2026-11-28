# OpenCC 1.0.0

OpenCC transcribeert media en vertaalt ondertitels op je apparaat. De voorvertoning toont 20 ondertitels per pagina en laat je naar een tijdcode springen. Je kunt het volledige geselecteerde ondertitelspoor vanaf elke pagina verzenden of opslaan.

[English](../../../RELEASE-v1.0.0.md)

## Downloads

Installeer eerst de hostapp bij de uitgever. Download daarna het OpenCC-installatieprogramma om de plug-in toe te voegen. Het bevat alleen OpenCC-onderdelen.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- SHA-256 · `SHA256SUMS.txt`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.2–1.4.5 · Installeer eerst de originele Buzz-app en stel daarna de lokale OpenCC-verbinding in.

Het installatieprogramma voor Apple Silicon vereist macOS 15 of hoger. Sommige inferentiebibliotheken die op aanvraag worden gedownload, vereisen macOS 26 of hoger.

## Installatie en gebruik

1. Sluit de hosttoepassing, open het OpenCC-installatieprogramma en volg de aanwijzingen.
2. Kies een mediabestand, start de verwerking en bekijk het resultaat. Stuur het in Subtitle Edit naar de huidige editor om het ongedaan te maken of apart op te slaan. Stuur het in AutoSubs naar het oorspronkelijke venster of de transcriptiegeschiedenis.
3. Herstel bij verwijdering van de plug-in de hosttoepassing met OpenCC-onderhoud op Windows of het installatieprogramma op macOS. Ondertitels en de modelcache blijven bewaard.

## Modellen en prestaties

- **Spraakherkenning** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Ondertitelvertaling** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 ondersteunt CPU en NVIDIA CUDA. Apple Silicon gebruikt Metal. De tabellen geven per model de beschikbare uitvoeringsopties, oorspronkelijke inferentie-engine, invoer, tijden en reproduceerbare opdrachten. [Modellen en benchmarks](../../benchmarks.md)

## Broncode en licenties

De eigen OpenCC-broncode gebruikt Apache-2.0. Hosttoepassingen, afhankelijkheden en modelgewichten behouden hun eigen voorwaarden. [Bouwinstructies](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [Meldingen van derden](../../../THIRD_PARTY_NOTICES.md) · [Modelvoorwaarden](../../../MODEL-WEIGHTS.md)

