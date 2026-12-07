# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · **Nederlands** · [Polski](pl.md) · [Svenska](sv.md)

OpenCC is een desktopapp voor ondertitels met tijdcodes. Open de app rechtstreeks of vanuit een geschikte editor of speler. Na het downloaden van de modellen worden lokale bestanden op uw apparaat verwerkt.

**Ontdek OpenCC in 59 seconden**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/nl/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/nl/macos.html) · [OpenCC 1.2.2 Gebruikershandleiding](https://lindazhang1220-rgb.github.io/OpenCC/nl/)

## CPU-versnelling op Windows

Op dezelfde Intel Core i7-14700KF verlaagde OpenCC de RTF van native inferentie met 47,20 tot 70,83% in tien geoptimaliseerde herkenningsconfiguraties ten opzichte van de oorspronkelijke engines. Bij vertaling op de CPU daalde de RTF met 22,89% voor HY-MT2 1.8B en met 21,87% voor Index-Translate 2B.

| Model | Backend | Oorspronkelijke engine | Oorspronkelijke RTF | OpenCC-RTF | RTF-verbetering |
| --- | --- | --- | ---: | ---: | ---: |
| Qwen3-ASR 1.7B | CPU | audio.cpp | 0.373154 | 0.108864 | 70.83% · 3.43× |
| GigaAM v3 | CPU | transcribe.cpp | 0.035065 | 0.011162 | 68.17% · 3.14× |
| Orukeet | CPU | NeMo-Speech.cpp | 0.044012 | 0.015038 | 65.83% · 2.93× |
| Qwen3-ASR 0.6B | CPU | audio.cpp | 0.232670 | 0.080140 | 65.56% · 2.90× |
| Whisper large-v3-turbo | CPU | whisper.cpp | 0.329879 | 0.118263 | 64.15% · 2.79× |
| Fun-ASR-Nano | CPU | audio.cpp | 0.244341 | 0.089762 | 63.26% · 2.72× |
| Parakeet TDT 0.6B v3 | CPU | audio.cpp | 0.047193 | 0.017946 | 61.97% · 2.63× |
| Cohere general | CPU | transcribe.cpp | 0.119428 | 0.049544 | 58.52% · 2.41× |
| Canary 1B v2 | CPU | transcribe.cpp | 0.071845 | 0.036601 | 49.06% · 1.96× |
| SenseVoice-Small | CPU | audio.cpp | 0.020381 | 0.010436 | 48.80% · 1.95× |
| Cohere Arabic | CPU | transcribe.cpp | 0.130701 | 0.069014 | 47.20% · 1.89× |
| Whisper large-v3 | CPU | whisper.cpp | 0.490913 | 0.433908 | 11.61% · 1.13× |
| Index-Translate 9B | CPU | llama.cpp | 0.928841 | 0.519266 | 44.10% · 1.79× |
| HY-MT2 7B | CPU | llama.cpp | 1.223741 | 0.833086 | 31.92% · 1.47× |
| HY-MT2 1.8B | CPU | llama.cpp | 0.201076 | 0.155043 | 22.89% · 1.30× |
| Index-Translate 2B | CPU | llama.cpp | 0.224440 | 0.175348 | 21.87% · 1.28× |

Bij dezelfde invoer betekent een lagere RTF snellere inferentie. Het laden van het model wordt apart gemeten. [Volledige benchmarks en meetmethode](../benchmarks.md)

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

## Nieuws

**[1.2.2](../RELEASE-v1.2.2.md)** · **Tweetalige ondertitels**. Kies transcriberen en vertalen en selecteer tweetalige ondertitels bij de resultaatinhoud. De brontekst en de vertaling delen per ondertitel dezelfde tijdcodes. Stuur het resultaat naar het gekozen venster of sla een nieuw SRT-bestand op.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Tweetalige ondertitels">

**[1.2.1](../RELEASE-v1.2.1.md)** Splits audio uit lokale bestanden of ondersteunde URL’s in zeven sporen met B400, B62 of Ensemble. Exporteer de gekozen sporen als WAV of stuur ze naar StemDeck of Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/nl/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/nl/macos.html#stem-separation)

## Downloads

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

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

Selecteer het tandwiel rechtsboven. Boven in de instellingen staat OpenCC 1.2.2.

- Kies de interfacetaal of volg de host-app of het systeem. Het uiterlijk volgt het systeem.
- Kies Automatisch, Hugging Face of ModelScope. Elke modellenmap onthoudt zijn eigen bron. Een nieuwe map begint op Automatisch.
- Kies een modellenmap en open OpenCC opnieuw. Bestaande bestanden blijven waar ze zijn. Een lege map kan nieuwe downloads van modellen en mediagereedschap vereisen.
- Kies de startmap voor het opslaan van een nieuw ondertitelbestand. De wijziging geldt direct. Je kunt de standaardmap herstellen.

In de instellingen kun je de downloadmap voor audio en video wijzigen of rechtstreeks openen.

## Problemen oplossen

Ontbreekt een venster, controleer dan de koppeling en het bestandspad. Open in Buzz het geschiedenisvenster om daarheen te verzenden. Exporteer anders SRT of maak een nieuw resultaat voor een ander venster.

## Modellen en prestaties

- **Spraakherkenning** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Ondertitelvertaling** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 ondersteunt CPU en NVIDIA CUDA. Apple Silicon gebruikt Metal. De tabellen geven per model de beschikbare uitvoeringsopties, oorspronkelijke inferentie-engine, invoer, tijden en reproduceerbare opdrachten. [Modellen en benchmarks](../benchmarks.md)

De modelgewichten kunnen bij het eerste gebruik worden gedownload.

| Modellen en prestaties · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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
| Index-Translate 2B | ✓ | ✓ | ✓ |
| Index-Translate 9B | ✓ | ✓ | ✓ |
| HY-MT2 1.8B | ✓ | ✓ | ✓ |
| HY-MT2 7B | ✓ | ✓ | ✓ |
| TranslateGemma 4B | — | ✓ | ✓ |
| TranslateGemma 12B | — | ✓ | ✓ |

| Windows | macOS |
| --- | --- |
| ![Windows](../screenshots/opencc-1.1.0-model-scores-windows.png) | ![macOS](../screenshots/opencc-1.1.0-model-scores-macos.png) |

Voer deze opdrachten uit vanuit de hoofdmap van de repository om de gepubliceerde cijfers te controleren zonder modellen te downloaden.

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### Zelfgetrainde BS-RoFormer voor zeven audiosporen

We trainden B400 om leadzang, achtergrondzang, gitaar, drums, bas, piano en andere instrumenten in één keer te scheiden. Het is het kleinste en snelste model voor zeven sporen in OpenCC. De FP32-gewichten voor Windows zijn 206,4 MB. De gemeten snelheid was 5,0× realtime op Windows-CPU, 7,3× met CUDA en 17,3× op Apple M5 Metal. [Metingen voor audioscheiding](../../README.md#in-house-bs-roformer--seven-stem-separation)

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
