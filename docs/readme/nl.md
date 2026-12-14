# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · **Nederlands** · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
Kies OpenCC voor bestanden en OpenCC Live voor liveondertiteling, dicteren en vergaderingen. Beëindig de taak en ga terug naar het beginscherm om te wisselen.

- **[OpenCC · Offline](#opencc-offline)** — Maak en vertaal ondertitels met tijdcodes of splits bestanden en ondersteunde URL’s in zeven sporen.
- **[OpenCC Live](#opencc-live)** — Audio en video · Dicteren bij de cursor · Vergaderingen uitschrijven

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/nl/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/nl/macos.html) · [OpenCC 1.3.0 Gebruikershandleiding](https://lindazhang1220-rgb.github.io/OpenCC/nl/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="Bekijk de introductievideo van OpenCC" width="480">
</a>

[Bekijk de introductievideo van OpenCC](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · Offline

Maak en vertaal ondertitels met tijdcodes of splits bestanden en ondersteunde URL’s in zeven sporen.


Offline verwerkingssnelheid als veelvoud van realtime. **35,5×** betekent 35,5 seconden audio per seconde native inferentie. Windows gebruikt i7-14700KF en RTX 4090. Mac gebruikt Apple M5.

### Spraakherkenning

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

### Directe spraakvertaling

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3,0×** | 39,1× | 6,4× |
| Index-Echo S2TT 9B | **0,82×** | 12,6× | 2,0× |

### Ondertitelvertaling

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

### Spoorscheiding

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7,8×** | 25,1× | 16,0× |
| B62 | **2,4×** | 19,6× | 3,3× |
| BS-Karaoke + BS-SW | **0,92×** | 10,4× | 2,1× |

— betekent dat er geen meting is gepubliceerd. Bij vertaling wordt de tijdspanne van de bronondertitels gebruikt.

[Invoer, meetmethode en enginevergelijkingen](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · Liveondertiteling, dicteren en vergaderingen

Kies taal en apparaat. Je kunt het aanbevolen model wijzigen. Ontbrekende bestanden worden bij de start gedownload. Kies de downloadbron per werkruimte.

- **Audio en video** — Kies de app vóór of tijdens het afspelen en schakel ondertiteling in. Systeemaudio bevat ook andere apps en meldingen. Standaard sluit het venster bij stoppen zonder audio of ondertitels op te slaan.
- **Dicteren bij de cursor** — Stel de microfoon en sneltoets in. Zet de cursor in een veld, houd de sneltoets ingedrukt en spreek. Laat los om de tekst één keer in te voegen. Druk bij schakelen nogmaals om te stoppen. Esc annuleert.
- **Vergaderingen uitschrijven** — Kies de vergaderapp en je microfoon zonder bronnen dubbel te selecteren. Vraag toestemming en start. Stop en sla MP3 en SRT op. Zet bij video de opname vooraf aan.

Geef toegang tot de microfoon. Sta in macOS ook systeemaudio en toegankelijkheid voor tekstinvoer toe.

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/nl/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/nl/macos.html#live) · [Gegevens en methode](../live-performance.md)

### Ondertitels op het scherm

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — Geen aanhoudende toename tijdens de laatste vijf minuten.

Vertraging bij herkende zinseinden op normale snelheid (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### Eerste tekst / Definitief / Rekensnelheid

Mediane vertraging van de engine in seconden vanaf het begin van de spraak en vanaf het einde voor de definitieve tekst. Snelheid is audiolengte gedeeld door rekentijd.

| Model | Fragment | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* Minstens de helft van de overeenkomende fragmenten was aan het eind al definitief.

### Vergelijking met hetzelfde model

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | Rekensnelheid | CER |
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

## Downloads

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

## Installeren

Kies bij het openen van het OpenCC-installatieprogramma de installatietaal. De systeemtaal is vooraf geselecteerd als deze beschikbaar is.

### Windows x64

Voer het EXE-bestand uit op Windows x64. Open OpenCC daarna via het menu Start of vanuit een ondersteunde app.

### macOS 26 · Apple Silicon

Open op een Mac met Apple-chip en macOS 26 de arm64-DMG en daarna OpenCC Setup. Open OpenCC na de installatie via Apps.

**Open Anyway**

Open eerst de app. Sluit een eventuele blokkademelding met Gereed. Open Apple-menu → Systeeminstellingen → Privacy en beveiliging en ga naar Beveiliging. Klik op Open toch bij OpenCC Setup of OpenCC en bevestig. Vul desgevraagd uw Mac-inlogwachtwoord in het macOS-venster in en klik op OK. Probeer de app opnieuw te openen als de knop ontbreekt.

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## Ondertitels maken

Nauwkeurigheid en snelheid krijgen een score van 0 tot 5, weergegeven met twee decimalen.

Kies een bestand of plak een ondersteunde URL. Controleer de gesproken taal, aanbevolen model en sterren voor kwaliteit en snelheid. Klik op Generate. De voortgang noemt het bestand dat wordt opgehaald. Daarna werken lokale bestanden offline.

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## Versturen en opslaan

Kies boven de lijst Receiving window en klik op Send to host. Vanuit een app is het oorspronkelijke venster voorgeselecteerd. Anders moet het doel exact hetzelfde bestandspad openen, ook voor een download via URL. Sla een los SRT-bestand op met Save as a new subtitle file. Kopieer bij gebruik van een URL het pad van het gedownloade bestand onder de invoermedia en open dat bestand in de ontvangende app.

![OpenCC · Voorbeeld met tijdcodes](../screenshots/opencc-1.1.0-result-preview.png)

## Nieuws

**[2.0.0](../RELEASE-v2.0.0.md)** · Kies OpenCC voor bestanden en OpenCC Live voor liveondertiteling, dicteren en vergaderingen. Beëindig de taak en ga terug naar het beginscherm om te wisselen.

**[1.3.1](../RELEASE-v1.3.1.md)** · Als Studio leeg is, kies je StemDeck · New song in OpenCC en klik je op Send to host. StemDeck slaat een nieuw nummer met de ontvangen sporen op en opent het.

**[1.3.0](../RELEASE-v1.3.0.md)** · **Directe spraakvertaling**

Open een bestand of ondersteunde URL. Kies Transcriberen en vertalen, stel Chinees in als brontaal en kies Index-Echo S2TT 2B of 9B als transcriptiemodel. Kies Engels, Japans of Spaans. Echo doet beide taken en verbergt de aparte keuze voor het vertaalmodel.

Kies tweetalige ondertitels en start de verwerking. Controleer de paren en sla een SRT op of stuur het resultaat naar de host. Beide regels hebben dezelfde begin- en eindtijd.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/nl/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/nl/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **Tweetalige ondertitels**. Kies transcriberen en vertalen en selecteer tweetalige ondertitels bij de resultaatinhoud. De brontekst en de vertaling delen per ondertitel dezelfde tijdcodes. Stuur het resultaat naar het gekozen venster of sla een nieuw SRT-bestand op.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Tweetalige ondertitels">

**[1.2.1](../RELEASE-v1.2.1.md)** Splits audio uit lokale bestanden of ondersteunde URL’s in zeven sporen met B400, B62 of Ensemble. Exporteer de gekozen sporen als WAV of stuur ze naar StemDeck of Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/nl/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/nl/macos.html#stem-separation)

## OpenCC in andere apps

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/nl/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/nl/macos.html#autosubs)

Open media en klik bovenaan op OpenCC. Verstuur naar het oorspronkelijke venster, sla op en open opnieuw vanuit de geschiedenis.

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/nl/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/nl/macos.html#subtitle-edit)

Open de video en kies OpenCC bovenaan. Stuur naar het oorspronkelijke document, controleer de regels en sla het SRT-bestand op om opnieuw te openen.

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/nl/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/nl/macos.html#buzz)

Klik op OpenCC in de werkbalk en kies zo nodig een bestand. Sla het resultaat op in de Buzz-geschiedenis. Dubbelklik om te openen en exporteer indien nodig SRT.

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/nl/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/nl/macos.html#aegisub)

Open de video met Video → Open Video en gebruik het OpenCC-menu. Verstuur naar het huidige document, sla op als ASS en open het opnieuw.

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/nl/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/nl/macos.html#vlc)

Gebruik het OpenCC-menu. Speel na het versturen een stukje af om de tekst te zien. Laad na heropening zo nodig het opgeslagen SRT-bestand via het ondertitelmenu.

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/nl/windows.html#potplayer)

Klik met rechts op de video en kies Subtitles → Subtitle Searching → Search Subtitles on OpenCC. Verstuur en controleer bij afspelen, en heropen met het opgeslagen SRT-bestand.

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/nl/macos.html#iina)

Gebruik het OpenCC-menu en controleer na het versturen de weergave. Open dezelfde video opnieuw om het spoor te herstellen of exporteer een los SRT-bestand.

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/nl/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/nl/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/nl/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/nl/macos.html#stem-separation)

## OpenCC-instellingen

Selecteer het tandwiel rechtsboven. Boven in de instellingen staat OpenCC 2.0.0.

- Kies de interfacetaal of volg de host-app of het systeem. Het uiterlijk volgt het systeem.
- Kies Automatisch, Hugging Face of ModelScope. Elke modellenmap onthoudt zijn eigen bron. Een nieuwe map begint op Automatisch.
- Kies een modellenmap en open OpenCC opnieuw. Bestaande bestanden blijven waar ze zijn. Een lege map kan nieuwe downloads van modellen en mediagereedschap vereisen.
- Kies de startmap voor het opslaan van een nieuw ondertitelbestand. De wijziging geldt direct. Je kunt de standaardmap herstellen.

In de instellingen kun je de downloadmap voor audio en video wijzigen of rechtstreeks openen.

## Problemen oplossen

Ontbreekt een venster, controleer dan de koppeling en het bestandspad. Open in Buzz het geschiedenisvenster om daarheen te verzenden. Exporteer anders SRT of maak een nieuw resultaat voor een ander venster.

## Modellen en prestaties

- **Spraakherkenning** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **Ondertitelvertaling** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64 ondersteunt CPU en NVIDIA CUDA. Apple Silicon gebruikt Metal. De tabellen geven per model de beschikbare uitvoeringsopties, oorspronkelijke inferentie-engine, invoer, tijden en reproduceerbare opdrachten. [Modellen en benchmarks](../benchmarks.md)

De modelgewichten kunnen bij het eerste gebruik worden gedownload.

| Modellen en prestaties · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[Volledige benchmarks en meetmethode](../benchmarks.md)

### Zelfgetrainde BS-RoFormer voor zeven audiosporen

We trainden B400 om leadzang, achtergrondzang, gitaar, drums, bas, piano en andere instrumenten in één keer te scheiden. We controleren metingen van eerdere versies opnieuw met native hulpmiddelen zonder Python. [Metingen voor audioscheiding](../benchmarks.md#stem-separation)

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/)

## Broncode en licenties

De eigen OpenCC-broncode gebruikt Apache-2.0. Hosttoepassingen, afhankelijkheden en modelgewichten behouden hun eigen voorwaarden. [Bouwinstructies](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Meldingen van derden](../../THIRD_PARTY_NOTICES.md) · [Modelvoorwaarden](../../MODEL-WEIGHTS.md)
