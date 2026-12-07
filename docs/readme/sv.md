# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · **Svenska**

OpenCC är ett skrivbordsprogram som skapar tidskodade undertexter. Öppna programmet direkt eller från en kompatibel redigerare eller spelare. När modellerna har hämtats behandlas lokala filer på din enhet.

**Se OpenCC på 59 sekunder**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/sv/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/sv/macos.html) · [OpenCC 1.2.2 Användarhandbok](https://lindazhang1220-rgb.github.io/OpenCC/sv/)

## CPU-acceleration i Windows

På samma Intel Core i7-14700KF sänkte OpenCC RTF för nativ inferens med 47,20–70,83 % i tio optimerade konfigurationer för taligenkänning jämfört med de ursprungliga motorerna. Vid översättning på CPU sjönk RTF med 22,89 % för HY-MT2 1.8B och med 21,87 % för Index-Translate 2B.

| Modell | Backend | Ursprunglig motor | Ursprunglig RTF | OpenCC RTF | RTF-förbättring |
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

För samma indata innebär ett lägre RTF snabbare inferens. Tiden för att läsa in modellen mäts separat. [Alla resultat och mätmetoden](../benchmarks.md)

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

## Nyheter

**[1.2.2](../RELEASE-v1.2.2.md)** · **Tvåspråkiga undertexter**. Välj transkribering med översättning och välj sedan tvåspråkiga undertexter som resultatinnehåll. Original och översättning har samma tidskoder för varje replik. Skicka resultatet till valt fönster eller spara en ny SRT-fil.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Tvåspråkiga undertexter">

**[1.2.1](../RELEASE-v1.2.1.md)** Dela upp ljud från en lokal fil eller en webbadress som stöds i sju spår med B400, B62 eller Ensemble. Exportera valda spår som WAV eller skicka dem till StemDeck eller Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/sv/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/sv/macos.html#stem-separation)

## Nedladdningar

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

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

Välj kugghjulet uppe till höger. I inställningarnas rubrik står OpenCC 1.2.2.

- Välj gränssnittsspråk eller följ värdprogrammet eller systemet. Utseendet följer systemet.
- Välj Automatiskt, Hugging Face eller ModelScope. Varje modellmapp sparar sin egen källa. Nya mappar använder Automatiskt.
- Välj modellmapp och öppna OpenCC igen. Befintliga filer ligger kvar. En tom mapp kan kräva att modeller och medieverktyg hämtas på nytt.
- Välj startmapp när du sparar en ny undertextfil. Ändringen gäller direkt. Du kan återställa standardmappen.

I inställningarna kan du byta mapp för hämtade ljud- och videofiler eller öppna mappen direkt.

## Felsökning

Saknas ett fönster, kontrollera kopplingen och sökvägen. Öppna historikfönstret i Buzz för att skicka dit. Exportera annars SRT eller generera ett nytt resultat för nästa fönster.

## Modeller och prestanda

- **Taligenkänning** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Undertextöversättning** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 stöder CPU och NVIDIA CUDA. Apple Silicon använder Metal. Tabellerna anger alternativ per modell, ursprungliga inferensmotorer, indata, tider och kommandon för att upprepa mätningarna. [Modeller och mätresultat](../benchmarks.md)

Modellvikterna kan hämtas första gången modellen används.

| Modeller och prestanda · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

Kör följande kommandon från projektets rotkatalog för att kontrollera de publicerade siffrorna utan att ladda ned modeller.

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### Eget tränad BS-RoFormer för separering i sju spår

Vi tränade B400 för att i en körning separera huvudsång, körsång, gitarr, trummor, bas, piano och andra instrument. Det är OpenCC:s minsta och snabbaste sjuspårsmodell. FP32-vikterna för Windows är 206,4 MB. Uppmätt hastighet är 5,0× realtid på Windows CPU, 7,3× med CUDA och 17,3× på Apple M5 Metal. [Mätningar av separering](../../README.md#in-house-bs-roformer--seven-stem-separation)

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
