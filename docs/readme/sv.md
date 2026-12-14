# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · **Svenska**

OpenCC är ett skrivbordsprogram som skapar tidskodade undertexter. Öppna programmet direkt eller från en kompatibel redigerare eller spelare. När modellerna har hämtats behandlas lokala filer på din enhet.

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/sv/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/sv/macos.html) · [OpenCC 1.3.0 Användarhandbok](https://lindazhang1220-rgb.github.io/OpenCC/sv/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="Se introduktionsvideon för OpenCC" width="480">
</a>

[Se introduktionsvideon för OpenCC](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<!-- OpenCC Live 2.0.0 -->
Välj OpenCC för filer och OpenCC Live för direkttextning, diktering och möten. Avsluta uppgiften och gå tillbaka till startsidan för att byta.

[OpenCC Live · Windows](https://lindazhang1220-rgb.github.io/OpenCC/sv/windows.html#live) · [OpenCC Live · macOS](https://lindazhang1220-rgb.github.io/OpenCC/sv/macos.html#live)

## CPU-acceleration i Windows

Bearbetningshastighet offline som en multipel av realtid. **35,5×** betyder 35,5 sekunder ljud per sekund inbyggd inferens. Windows använder i7-14700KF och RTX 4090, Mac använder Apple M5.

### Taligenkänning

| Modell | **Windows CPU** | Windows CUDA | Mac Metal |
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

### Direkt talöversättning

| Modell | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3,0×** | 39,1× | 6,4× |
| Index-Echo S2TT 9B | **0,82×** | 12,6× | 2,0× |

### Översättning av undertexter

| Modell | **Windows CPU** | Windows CUDA | Mac Metal |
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

### Spårseparering

| Modell | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7,8×** | 25,1× | 16,0× |
| B62 | **2,4×** | 19,6× | 3,3× |
| BS-Karaoke + BS-SW | **0,92×** | 10,4× | 2,1× |

— markerar att ingen mätning har publicerats. Vid översättning används källundertexternas tidsspann.

[Indata, mätmetod och motorjämförelser](../benchmarks.md#offline-throughput)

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

## Nedladdningar

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

## Installation

Välj installationsspråk när du öppnar installationsprogrammet för OpenCC. Systemspråket är förvalt om det är tillgängligt.

### Windows x64

Kör EXE-filen på Windows x64. Öppna sedan OpenCC från Start-menyn eller ett kompatibelt program.

### macOS 26 · Apple Silicon

Öppna arm64-DMG-filen på en Mac med Apple-chip och macOS 26, och öppna sedan OpenCC Setup. Efter installationen finns OpenCC i Program.

**Open Anyway**

Försök att öppna appen. Stäng varningen med Klar om macOS blockerar den. Öppna Apple-menyn → Systeminställningar → Integritet och säkerhet och rulla till Säkerhet. Klicka på Öppna ändå för OpenCC Setup eller OpenCC och bekräfta. Ange inloggningslösenordet för din Mac i systemdialogrutan om du uppmanas och klicka på OK. Om knappen saknas, försök öppna appen igen.

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## Skapa undertexter

Noggrannhet och hastighet betygsätts från 0 till 5. Betygen visas med två decimaler.

Välj en lokal fil eller klistra in en URL som stöds. Kontrollera talets språk, rekommenderad modell och stjärnorna för kvalitet och hastighet. Välj Generate. Under hämtningen visas resursnamnet. Lokala filer kan sedan bearbetas utan internet.

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## Skicka och spara

Välj Receiving window ovanför listan och klicka på Send to host. Startar du från ett värdprogram är ursprungsfönstret förvalt. Annars behöver mottagaren öppna exakt samma sökväg, även för en fil hämtad från en URL. Spara en separat SRT med Save as a new subtitle file. När du använder en URL kopierar du sökvägen till den hämtade filen under indatamedier och öppnar den filen i värdprogrammet.

![OpenCC · Förhandsvisning med tidskoder](../screenshots/opencc-1.1.0-result-preview.png)

## Nyheter

**[2.0.0](../RELEASE-v2.0.0.md)** · Välj OpenCC för filer och OpenCC Live för direkttextning, diktering och möten. Avsluta uppgiften och gå tillbaka till startsidan för att byta.

**[1.3.1](../RELEASE-v1.3.1.md)** · Om Studio är tomt väljer du StemDeck · New song i OpenCC och klickar på Send to host. StemDeck sparar och öppnar en ny låt med de mottagna spåren.

**[1.3.0](../RELEASE-v1.3.0.md)** · **Direkt talöversättning**

Öppna en fil eller en webbadress som stöds. Välj Transkribera och översätt, ange kinesiska som källspråk och välj Index-Echo S2TT 2B eller 9B som transkriptionsmodell. Välj engelska, japanska eller spanska. Echo utför båda stegen och döljer valet av separat översättningsmodell.

Välj tvåspråkiga undertexter och starta bearbetningen. Granska paren och spara en SRT-fil eller skicka resultatet till värdprogrammet. Båda raderna har samma start- och sluttid.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/sv/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/sv/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **Tvåspråkiga undertexter**. Välj transkribering med översättning och välj sedan tvåspråkiga undertexter som resultatinnehåll. Original och översättning har samma tidskoder för varje replik. Skicka resultatet till valt fönster eller spara en ny SRT-fil.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Tvåspråkiga undertexter">

**[1.2.1](../RELEASE-v1.2.1.md)** Dela upp ljud från en lokal fil eller en webbadress som stöds i sju spår med B400, B62 eller Ensemble. Exportera valda spår som WAV eller skicka dem till StemDeck eller Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/sv/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/sv/macos.html#stem-separation)

## Arbeta i andra program

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/sv/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/sv/macos.html#autosubs)

Öppna mediet och klicka på OpenCC överst. Skicka tillbaka, spara och öppna posten på nytt från historiken.

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/sv/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/sv/macos.html#subtitle-edit)

Öppna videon och välj OpenCC i övre menyn. Skicka till dokumentet, granska raderna, spara och öppna SRT-filen igen.

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/sv/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/sv/macos.html#buzz)

Klicka på OpenCC i verktygsfältet och välj fil vid behov. Spara i Buzz-historiken, dubbelklicka på posten och exportera SRT vid behov.

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/sv/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/sv/macos.html#aegisub)

Öppna videon via Video → Open Video och använd OpenCC-menyn. Skicka till dokumentet, spara och öppna ASS-filen igen.

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/sv/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/sv/macos.html#vlc)

Använd OpenCC-menyn. Spela upp en del efter att du skickat. Om det behövs laddar du SRT-filen via undertextmenyn när du öppnar videon igen.

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/sv/windows.html#potplayer)

Högerklicka på videon och välj Subtitles → Subtitle Searching → Search Subtitles on OpenCC. Skicka och kontrollera uppspelningen. Öppna videon igen med den sparade SRT-filen.

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/sv/macos.html#iina)

Använd OpenCC-menyn och kontrollera uppspelningen. Öppna samma video igen för att få tillbaka spåret eller exportera en separat SRT.

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/sv/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/sv/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/sv/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/sv/macos.html#stem-separation)

## Inställningar för OpenCC

Välj kugghjulet uppe till höger. I inställningarnas rubrik står OpenCC 1.3.0.

- Välj gränssnittsspråk eller följ värdprogrammet eller systemet. Utseendet följer systemet.
- Välj Automatiskt, Hugging Face eller ModelScope. Varje modellmapp sparar sin egen källa. Nya mappar använder Automatiskt.
- Välj modellmapp och öppna OpenCC igen. Befintliga filer ligger kvar. En tom mapp kan kräva att modeller och medieverktyg hämtas på nytt.
- Välj startmapp när du sparar en ny undertextfil. Ändringen gäller direkt. Du kan återställa standardmappen.

I inställningarna kan du byta mapp för hämtade ljud- och videofiler eller öppna mappen direkt.

## Felsökning

Saknas ett fönster, kontrollera kopplingen och sökvägen. Öppna historikfönstret i Buzz för att skicka dit. Exportera annars SRT eller generera ett nytt resultat för nästa fönster.

## Modeller och prestanda

- **Taligenkänning** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **Undertextöversättning** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64 stöder CPU och NVIDIA CUDA. Apple Silicon använder Metal. Tabellerna anger alternativ per modell, ursprungliga inferensmotorer, indata, tider och kommandon för att upprepa mätningarna. [Modeller och mätresultat](../benchmarks.md)

Modellvikterna kan hämtas första gången modellen används.

| Modeller och prestanda · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[Alla resultat och mätmetoden](../benchmarks.md)

### Eget tränad BS-RoFormer för separering i sju spår

Vi tränade B400 för att i en körning separera huvudsång, körsång, gitarr, trummor, bas, piano och andra instrument. Mätningarna från tidigare versioner kontrolleras på nytt med inbyggda verktyg utan Python. [Mätningar av separering](../benchmarks.md#stem-separation)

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/)

## Källkod och licenser

OpenCC:s egen källkod använder Apache-2.0. Värdprogram, beroenden och modellvikter har egna villkor. [Bygginstruktioner](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Meddelanden om tredje part](../../THIRD_PARTY_NOTICES.md) · [Modellvillkor](../../MODEL-WEIGHTS.md)
