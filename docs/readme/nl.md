# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · **Nederlands** · [Polski](pl.md) · [Svenska](sv.md)

**Versnelde lokale spraakherkenning en ondertitelvertaling op de Windows-CPU.**

OpenCC integreert lokale modellen in AutoSubs, Subtitle Edit en Buzz. Je kunt ondertitels maken en vertalen op een Windows-pc zonder afzonderlijke GPU.

OpenCC transcribeert media en vertaalt ondertitels op je apparaat. De voorvertoning toont 20 ondertitels per pagina en laat je naar een tijdcode springen. Je kunt het volledige geselecteerde ondertitelspoor vanaf elke pagina verzenden of opslaan.

## CPU-versnelling op Windows

Op dezelfde Intel Core i7-14700KF verlaagde OpenCC de RTF van native inferentie met 47,20 tot 70,83% in tien geoptimaliseerde herkenningsconfiguraties ten opzichte van de oorspronkelijke engines. Bij vertaling op de CPU daalde de RTF met 22,89% voor HY-MT2 1.8B en met 21,87% voor Index-Translate 2B.

| Model | Backend | Oorspronkelijke engine | Oorspronkelijke RTF | OpenCC-RTF | RTF-verbetering |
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

Bij dezelfde invoer betekent een lagere RTF snellere inferentie. Het laden van het model wordt apart gemeten. [Volledige benchmarks en meetmethode](../benchmarks.md)

## Downloads

Installeer eerst de hostapp bij de uitgever. Download daarna het OpenCC-installatieprogramma om de plug-in toe te voegen. Het bevat alleen OpenCC-onderdelen.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · Installeer eerst de originele Buzz-app en stel daarna de lokale OpenCC-verbinding in.

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[Releasedownloads](https://github.com/lindazhang1220-rgb/OpenCC/releases) · De SHA-256-controlesommen staan op de releasepagina.

## Installatie en gebruik

1. Sluit de hosttoepassing, open het OpenCC-installatieprogramma en volg de aanwijzingen.
2. Kies een mediabestand, start de verwerking en bekijk het resultaat. Stuur het in Subtitle Edit naar de huidige editor om het ongedaan te maken of apart op te slaan. Stuur het in AutoSubs naar het oorspronkelijke venster of de transcriptiegeschiedenis.
3. Herstel bij verwijdering van de plug-in de hosttoepassing met OpenCC-onderhoud op Windows of het installatieprogramma op macOS. Ondertitels en de modelcache blijven bewaard.

Open OpenCC in Buzz 1.4.5 via de werkbalk en sla het resultaat op in de Buzz-geschiedenis. Buzz 1.4.3–1.4.4 gebruikt een lokale verbinding. [Buzz](../../integrations/buzz-local/)

## Schermafbeeldingen

![Instellingen voor herkenning en vertaling](../screenshots/opencc-model-selection.png)

![Ondertitelvoorbeeld](../screenshots/opencc-subtitle-preview.png)

## Modellen en prestaties

- **Spraakherkenning** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Ondertitelvertaling** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 ondersteunt CPU en NVIDIA CUDA. Apple Silicon gebruikt Metal. De tabellen geven per model de beschikbare uitvoeringsopties, oorspronkelijke inferentie-engine, invoer, tijden en reproduceerbare opdrachten. [Modellen en benchmarks](../benchmarks.md)

De modelgewichten kunnen bij het eerste gebruik worden gedownload.

## De interface bouwen

Bouw de OpenCC-interface op het betreffende platform. De inferentie-engine wordt geleverd als gecompileerde SDK-bibliotheken.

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [Nederlands](../releases/v1.0.0/nl.md)

## Broncode en licenties

De eigen OpenCC-broncode gebruikt Apache-2.0. Hosttoepassingen, afhankelijkheden en modelgewichten behouden hun eigen voorwaarden. [Bouwinstructies](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Meldingen van derden](../../THIRD_PARTY_NOTICES.md) · [Modelvoorwaarden](../../MODEL-WEIGHTS.md)
