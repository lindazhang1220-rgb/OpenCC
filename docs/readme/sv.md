# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · **Svenska**

**Snabbare lokal taligenkänning och undertextöversättning på en Windows-CPU.**

OpenCC integrerar lokala modeller i AutoSubs, Subtitle Edit och Buzz. Du kan skapa och översätta undertexter på en Windows-dator utan separat grafikkort.

OpenCC transkriberar media och översätter undertexter på din enhet. Förhandsgranska 20 undertexter per sida och hoppa direkt till en tidskod. Du kan skicka eller spara hela det valda undertextspåret från vilken sida som helst.

## CPU-acceleration i Windows

På samma Intel Core i7-14700KF sänkte OpenCC RTF för nativ inferens med 47,20–70,83 % i tio optimerade konfigurationer för taligenkänning jämfört med de ursprungliga motorerna. Vid översättning på CPU sjönk RTF med 22,89 % för HY-MT2 1.8B och med 21,87 % för Index-Translate 2B.

| Modell | Backend | Ursprunglig motor | Ursprunglig RTF | OpenCC RTF | RTF-förbättring |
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

För samma indata innebär ett lägre RTF snabbare inferens. Tiden för att läsa in modellen mäts separat. [Alla resultat och mätmetoden](../benchmarks.md)

## Nedladdningar

Installera först värdprogrammet från dess utgivare. Ladda sedan ned installationsprogrammet för OpenCC för att lägga till tillägget. Det innehåller enbart OpenCC-komponenter.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · Installera först den officiella Buzz-appen och konfigurera sedan den lokala OpenCC-anslutningen.

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[Hämta versionen](https://github.com/lindazhang1220-rgb/OpenCC/releases) · Installationsfilernas SHA-256-kontrollsummor finns på versionssidan.

## Installation och användning

1. Stäng värdprogrammet, öppna OpenCC-installationsprogrammet och följ anvisningarna.
2. Välj media, kör bearbetningen och kontrollera förhandsgranskningen. I Subtitle Edit skickar du resultatet till den aktiva redigeraren för att kunna ångra eller spara separat. I AutoSubs skickar du tillbaka till ursprungsfönstret eller transkriptionshistoriken.
3. För att ta bort tillägget återställer du värdprogrammet med OpenCC:s underhållsfunktion i Windows eller installationsprogrammet i macOS. Undertexter och modellcache sparas.

I Buzz 1.4.5 öppnar du OpenCC från verktygsfältet och sparar resultatet i Buzz-historiken. Buzz 1.4.3–1.4.4 använder en lokal anslutning. [Buzz](../../integrations/buzz-local/)

## Skärmbilder

![Inställningar för igenkänning och översättning](../screenshots/opencc-model-selection.png)

![Förhandsvisning av undertexter](../screenshots/opencc-subtitle-preview.png)

## Modeller och prestanda

- **Taligenkänning** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Undertextöversättning** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 stöder CPU och NVIDIA CUDA. Apple Silicon använder Metal. Tabellerna anger alternativ per modell, ursprungliga inferensmotorer, indata, tider och kommandon för att upprepa mätningarna. [Modeller och mätresultat](../benchmarks.md)

Modellvikterna kan hämtas första gången modellen används.

## Bygg gränssnittet

Bygg OpenCC:s gränssnitt på respektive plattform. Inferensmotorn levereras som kompilerade SDK-bibliotek.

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [Svenska](../releases/v1.0.0/sv.md)

## Källkod och licenser

OpenCC:s egen källkod använder Apache-2.0. Värdprogram, beroenden och modellvikter har egna villkor. [Bygginstruktioner](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Meddelanden om tredje part](../../THIRD_PARTY_NOTICES.md) · [Modellvillkor](../../MODEL-WEIGHTS.md)
