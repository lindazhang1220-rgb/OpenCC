# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · **Nederlands** · [Polski](pl.md) · [Svenska](sv.md)

OpenCC is een desktopapp voor ondertitels met tijdcodes. Open de app rechtstreeks of vanuit een geschikte editor of speler. Na het downloaden van de modellen worden lokale bestanden op uw apparaat verwerkt.

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/nl/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/nl/macos.html) · [OpenCC 1.3.0 Gebruikershandleiding](https://lindazhang1220-rgb.github.io/OpenCC/nl/)

## CPU-versnelling op Windows

Offline verwerkingssnelheid als veelvoud van realtime. **35,5×** betekent 35,5 seconden audio per seconde native inferentie. Windows gebruikt i7-14700KF en RTX 4090. Mac gebruikt Apple M5.

### Spraakherkenning

| | Qwen3-ASR 0.6B | Qwen3-ASR 1.7B | Orukeet | Whisper large-v3 | Whisper large-v3-turbo |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **12,6×†** | **9,2×†** | **67,2×†** | **2,3×†** | **8,6×†** |
| Windows CUDA | 47,8×† | 34,9×† | 77,7×† | 21,3×† | 39,4×† |
| Mac Metal | 23,2×† | 11,8×† | 78,9×† | 8,1×† | 23,3×† |

| | Canary 1B v2 | Cohere general | Cohere Arabic | SenseVoice-Small | GigaAM v3 |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **27,4×†** | **20,2×†** | **14,7×†** | **99,2×†** | **90,0×†** |
| Windows CUDA | 27,8×† | 23,1×† | 33,1×† | — | 82,5×† |
| Mac Metal | 36,8×† | 46,6×† | 41,9×† | — | 207,4×† |

| | Fun-ASR-Nano | Parakeet TDT 0.6B v3 | Rumble-2-Flash 0.5B | Fluid Speech Pro | Hojo ASR v1.5 |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **11,4×†** | **56,9×†** | **35,5×** | **28,4×** | **2,4×** |
| Windows CUDA | — | 82,4×† | 139,2× | 322,0× | 42,6× |
| Mac Metal | — | 65,8×† | 64,7× | 220,5× | 6,1× |

### Directe spraakvertaling

| | Index-Echo S2TT 2B | Index-Echo S2TT 9B |
| --- | ---: | ---: |
| **Windows CPU** | **3,0×** | **0,82×** |
| Windows CUDA | 39,1× | 12,6× |
| Mac Metal | 6,4× | 2,0× |

### Ondertitelvertaling

| | Index-Translate 2B | Index-Translate 9B | Hy-MT2 1.8B | Hy-MT2 7B | TranslateGemma 4B | TranslateGemma 12B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **6,0×†** | **1,9×†** | **6,6×†** | **1,2×†** | — | — |
| Windows CUDA | 45,6×† | 30,6×† | 46,9×† | 22,9×† | 33,0×† | 21,4×† |
| Mac Metal | 18,7×† | 7,3×† | 19,7×† | 5,3×† | 9,2×† | 4,3×† |

| | Hy-MT3 1.8B | Hy-MT3 7B | PLaMo 3 Translate 0.8B | PLaMo 3 Translate 2B | Index-NativeLong 9B v1.1 |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **7,0×** | **1,9×** | **17,7×** | **5,7×** | **1,2×** |
| Windows CUDA | 65,4× | 29,5× | 145,7× | 74,8× | 24,9× |
| Mac Metal | 15,1× | 4,2× | 35,1× | 12,7× | 3,2× |

### Spoorscheiding

| | B400 | B62 | BS-Karaoke + BS-SW |
| --- | ---: | ---: | ---: |
| **Windows CPU** | **7,9×** | **2,5×** | **0,94×** |
| Windows CUDA | — | — | — |
| Mac Metal | 8,4× | — | — |

† markeert gearchiveerde native aanroepen van OpenCC 1.0.0. — betekent dat er geen meting is gepubliceerd. Bij vertaling wordt de tijdspanne van de bronondertitels gebruikt.

[Invoer, meetmethode en enginevergelijkingen](../benchmarks.md#offline-throughput)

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

[OpenCC 1.3.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.3.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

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

**Ontdek OpenCC 1.3.0 in 61 seconden**

https://github.com/user-attachments/assets/9b826c15-4262-402e-a048-3ddce37799a3

## Nieuws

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

Selecteer het tandwiel rechtsboven. Boven in de instellingen staat OpenCC 1.3.0.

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
