# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · **Svenska**

OpenCC är ett skrivbordsprogram som skapar tidskodade undertexter. Öppna programmet direkt eller från en kompatibel redigerare eller spelare. När modellerna har hämtats behandlas lokala filer på din enhet.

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

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## Installation

### Windows x64

Kör EXE-filen på Windows x64. Öppna sedan OpenCC från Start-menyn eller ett kompatibelt program.

### macOS 26 · Apple Silicon

Öppna arm64-DMG-filen på en Mac med Apple-chip och macOS 26, och öppna sedan OpenCC Setup. Efter installationen finns OpenCC i Program.

Installationsprogrammet hittar installerade appar. Spara arbetet och stäng de appar som anges. Använd Scan for hosts för appar du installerar senare.

**Open Anyway** · Försök att öppna appen. Stäng varningen med Klar om macOS blockerar den. Öppna Apple-menyn → Systeminställningar → Integritet och säkerhet och rulla till Säkerhet. Klicka på Öppna ändå för OpenCC Setup eller OpenCC och bekräfta. Ange inloggningslösenordet för din Mac i systemdialogrutan om du uppmanas och klicka på OK. Om knappen saknas, försök öppna appen igen. [Apple Support](https://support.apple.com/en-us/102445)

## Skapa undertexter

Välj en lokal fil eller klistra in en URL som stöds. Kontrollera talets språk, rekommenderad modell och stjärnorna för kvalitet och hastighet. Välj Generate. Under hämtningen visas resursnamnet. Lokala filer kan sedan bearbetas utan internet.

## Skicka och spara

Välj Receiving window ovanför listan och klicka på Send to host. Startar du från ett värdprogram är ursprungsfönstret förvalt. Annars behöver mottagaren öppna exakt samma sökväg, även för en fil hämtad från en URL. Spara en separat SRT med Save as a new subtitle file. När du använder en URL kopierar du sökvägen till den hämtade filen under indatamedier och öppnar den filen i värdprogrammet.

![OpenCC 1.1.0 · Förhandsvisning med tidskoder](../screenshots/opencc-1.1.0-result-preview.png)

## Arbeta i andra program

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[Användarhandbok · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## Felsökning

Saknas ett fönster, kontrollera kopplingen och sökvägen. Öppna historikfönstret i Buzz för att skicka dit. Exportera annars SRT eller generera ett nytt resultat för nästa fönster.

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
