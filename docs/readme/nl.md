# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · **Nederlands** · [Polski](pl.md) · [Svenska](sv.md)

OpenCC is een desktopapp voor ondertitels met tijdcodes. Open de app rechtstreeks of vanuit een geschikte editor of speler. Na het downloaden van de modellen worden lokale bestanden op uw apparaat verwerkt.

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

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## Installeren

### Windows x64

Voer het EXE-bestand uit op Windows x64. Open OpenCC daarna via het menu Start of vanuit een ondersteunde app.

### macOS 26 · Apple Silicon

Open op een Mac met Apple-chip en macOS 26 de arm64-DMG en daarna OpenCC Setup. Open OpenCC na de installatie via Apps.

Setup detecteert geïnstalleerde apps. Sla uw werk op en sluit de apps wanneer Setup daarom vraagt. Gebruik Scan for hosts als u later een app toevoegt.

**Open Anyway** · Open eerst de app. Sluit een eventuele blokkademelding met Gereed. Open Apple-menu → Systeeminstellingen → Privacy en beveiliging en ga naar Beveiliging. Klik op Open toch bij OpenCC Setup of OpenCC en bevestig. Vul desgevraagd uw Mac-inlogwachtwoord in het macOS-venster in en klik op OK. Probeer de app opnieuw te openen als de knop ontbreekt. [Apple Support](https://support.apple.com/en-us/102445)

## Ondertitels maken

Kies een bestand of plak een ondersteunde URL. Controleer de gesproken taal, aanbevolen model en sterren voor kwaliteit en snelheid. Klik op Generate. De voortgang noemt het bestand dat wordt opgehaald. Daarna werken lokale bestanden offline.

## Versturen en opslaan

Kies boven de lijst Receiving window en klik op Send to host. Vanuit een app is het oorspronkelijke venster voorgeselecteerd. Anders moet het doel exact hetzelfde bestandspad openen, ook voor een download via URL. Sla een los SRT-bestand op met Save as a new subtitle file. Kopieer bij gebruik van een URL het pad van het gedownloade bestand onder de invoermedia en open dat bestand in de ontvangende app.

![OpenCC 1.1.0 · Voorbeeld met tijdcodes](../screenshots/opencc-1.1.0-result-preview.png)

## OpenCC in andere apps

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[Gebruikershandleiding · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## Problemen oplossen

Ontbreekt een venster, controleer dan de koppeling en het bestandspad. Open in Buzz het geschiedenisvenster om daarheen te verzenden. Exporteer anders SRT of maak een nieuw resultaat voor een ander venster.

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
