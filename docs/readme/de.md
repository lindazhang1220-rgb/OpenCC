# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · **Deutsch** · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC ist eine Desktop-App für zeitcodierte Untertitel. Sie starten sie direkt oder aus einem kompatiblen Editor oder Player. Nach dem Modelldownload verarbeitet OpenCC lokale Dateien auf Ihrem Gerät.

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/de/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/de/macos.html) · [OpenCC 1.3.0 Benutzerhandbuch](https://lindazhang1220-rgb.github.io/OpenCC/de/)

## CPU-Beschleunigung unter Windows

Offline-Geschwindigkeit als Vielfaches der Echtzeit. **35,5×** entspricht 35,5 Sekunden Audio pro Sekunde nativer Inferenz. Windows verwendet i7-14700KF und RTX 4090. Der Mac verwendet Apple M5.

### Spracherkennung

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

### Direkte Sprachübersetzung

| | Index-Echo S2TT 2B | Index-Echo S2TT 9B |
| --- | ---: | ---: |
| **Windows CPU** | **3,0×** | **0,82×** |
| Windows CUDA | 39,1× | 12,6× |
| Mac Metal | 6,4× | 2,0× |

### Untertitelübersetzung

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

### Spurtrennung

| | B400 | B62 | BS-Karaoke + BS-SW |
| --- | ---: | ---: | ---: |
| **Windows CPU** | **7,9×** | **2,5×** | **0,94×** |
| Windows CUDA | — | — | — |
| Mac Metal | 8,4× | — | — |

† kennzeichnet archivierte native Aufrufe aus OpenCC 1.0.0. — kennzeichnet eine fehlende veröffentlichte Messung. Bei Untertiteln zählt die Zeitspanne der Originaluntertitel.

[Eingaben, Messmethode und Engine-Vergleiche](../benchmarks.md#offline-throughput)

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

## Installation

Wählen Sie beim Öffnen von OpenCC Setup die Sprache für die Installation. Die Systemsprache ist vorausgewählt, sofern sie verfügbar ist.

### Windows x64

Führen Sie die EXE unter Windows x64 aus. Öffnen Sie OpenCC nach der Installation im Startmenü oder im kompatiblen Programm.

### macOS 26 · Apple Silicon

Öffnen Sie auf einem Mac mit Apple-Chip und macOS 26 die arm64-DMG und danach OpenCC Setup. Öffnen Sie OpenCC nach der Installation über „Programme“.

**Open Anyway**

Versuchen Sie zuerst, die App zu öffnen. Wird sie blockiert, schließen Sie den Hinweis mit „Fertig“. Öffnen Sie im Apple-Menü „Systemeinstellungen“ → „Datenschutz & Sicherheit“ und scrollen Sie zu „Sicherheit“. Wählen Sie „Dennoch öffnen“ neben OpenCC Setup oder OpenCC und bestätigen Sie. Geben Sie bei der macOS-Abfrage Ihr Mac-Anmeldepasswort ein und klicken Sie auf „OK“. Fehlt die Schaltfläche, versuchen Sie erneut, die App zu öffnen.

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## Untertitel erstellen

Genauigkeit und Geschwindigkeit werden von 0 bis 5 bewertet. Die Werte haben zwei Dezimalstellen.

Wählen Sie eine lokale Datei oder eine unterstützte URL. Prüfen Sie die gesprochene Sprache, die Modellempfehlung und die Punktzahlen für Genauigkeit und Geschwindigkeit. Klicken Sie auf Generate. Beim Download wird die Ressource benannt. Lokale Dateien funktionieren mit geladenen Ressourcen offline.

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## Senden und speichern

Wählen Sie oberhalb der Untertitel das Ziel unter Receiving window und klicken Sie Send to host. Wenn Sie über eine Anwendung gestartet haben, ist deren Fenster vorausgewählt. Sonst muss das Ziel genau dieselbe Mediendatei einschließlich des Download-Pfads öffnen. Mit Save as a new subtitle file können Sie eine separate SRT-Datei speichern und später öffnen. Kopieren Sie bei einer URL den unter Eingabemedien angezeigten Pfad der heruntergeladenen Datei und öffnen Sie diese Datei in der Host-Anwendung.

![OpenCC · Vorschau mit Zeitcodes](../screenshots/opencc-1.1.0-result-preview.png)

**OpenCC 1.3.0 in 61 Sekunden**

https://github.com/user-attachments/assets/a8ac825c-628d-4888-a6e9-4069218e839d

## Neuigkeiten

**[1.3.0](../RELEASE-v1.3.0.md)** · **Direkte Sprachübersetzung**

Öffnen Sie eine Datei oder eine unterstützte URL. Wählen Sie Transkribieren und übersetzen, Chinesisch als Ausgangssprache und Index-Echo S2TT 2B oder 9B als Transkriptionsmodell. Als Ziel stehen Englisch, Japanisch und Spanisch zur Wahl. Echo übernimmt beide Schritte, daher entfällt die separate Modellauswahl für die Übersetzung.

Wählen Sie zweisprachige Untertitel und starten Sie die Verarbeitung. Prüfen Sie die Vorschau und speichern Sie eine SRT-Datei oder senden Sie das Ergebnis an die Hostanwendung. Beide Zeilen haben dieselben Zeitmarken.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/de/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/de/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **Zweisprachige Untertitel**. Wählen Sie Transkribieren und übersetzen und als Ergebnis zweisprachige Untertitel. Original und Übersetzung erhalten denselben Zeitcode. Senden Sie die Untertitel an das gewünschte Fenster oder speichern Sie eine neue SRT-Datei.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Zweisprachige Untertitel">

**[1.2.1](../RELEASE-v1.2.1.md)** Lokale Dateien und unterstützte URLs lassen sich mit B400, B62 oder Ensemble in sieben Spuren trennen. Ausgewählte Spuren als WAV exportieren oder an StemDeck und Audacity senden. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/de/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/de/macos.html#stem-separation)

## OpenCC in anderen Apps

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/de/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/de/macos.html#autosubs)

Laden Sie Medien, klicken Sie oben auf OpenCC und senden Sie an das ursprüngliche Fenster. Bestätigen Sie das Speichern und öffnen Sie den Eintrag im Verlauf erneut.

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/de/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/de/macos.html#subtitle-edit)

Öffnen Sie ein Video und wählen Sie oben OpenCC. Senden Sie an das Originaldokument, prüfen Sie die Zeilen und speichern und öffnen Sie eine SRT-Datei.

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/de/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/de/macos.html#buzz)

Klicken Sie in der Werkzeugleiste auf OpenCC. Wählen Sie bei Bedarf eine lokale Datei. Senden und speichern Sie im Verlauf, öffnen Sie den Eintrag per Doppelklick und exportieren Sie bei Bedarf SRT.

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/de/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/de/macos.html#aegisub)

Öffnen Sie das Video über Video → Open Video. Starten Sie über das OpenCC-Menü, senden Sie an das Dokument und speichern und öffnen Sie die ASS-Datei.

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/de/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/de/macos.html#vlc)

Starten Sie über das OpenCC-Menü und prüfen Sie die Untertitel bei der Wiedergabe. Nach dem erneuten Öffnen können Sie die gespeicherte SRT-Datei über das Untertitelmenü laden.

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/de/windows.html#potplayer)

Rechtsklick auf das Video. Wählen Sie Subtitles → Subtitle Searching → Search Subtitles on OpenCC. Prüfen Sie nach dem Senden die Anzeige. Öffnen Sie das Video mit der gespeicherten SRT-Datei erneut.

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/de/macos.html#iina)

Starten Sie über das OpenCC-Menü. Prüfen Sie nach der Übergabe die Anzeige und öffnen Sie das Video erneut, um die gespeicherte Spur zu laden. Exportieren Sie bei Bedarf eine separate SRT-Datei.

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/de/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/de/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/de/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/de/macos.html#stem-separation)

## OpenCC-Einstellungen

Klicken Sie oben rechts auf das Zahnrad. In den Einstellungen steht OpenCC 1.3.0.

- Wählen Sie die Oberflächensprache oder übernehmen Sie die Sprache des Hosts oder Systems. Das Erscheinungsbild folgt dem System.
- Wählen Sie Automatisch, Hugging Face oder ModelScope. Jeder Modellordner speichert seine Quelle. Neue Ordner beginnen mit Automatisch.
- Wählen Sie den Modellordner und öffnen Sie OpenCC erneut. Vorhandene Dateien bleiben im bisherigen Ordner. Ein leerer Ordner kann erneute Downloads von Modellen und Medienwerkzeugen erfordern.
- Wählen Sie den Startordner für das Speichern als neue Untertiteldatei. Er gilt sofort. Mit Standard verwenden setzen Sie den Ordner zurück.

In den Einstellungen lässt sich der Downloadordner für Audio und Video ändern oder direkt öffnen.

## Fehlerbehebung

Fehlt das Ziel, prüfen Sie Integration und Dateipfad. Öffnen Sie für Buzz dessen Verlaufsfenster. Exportieren Sie sonst die SRT-Datei oder erzeugen Sie für ein weiteres Fenster ein neues Ergebnis.

## Modelle und Leistung

- **Spracherkennung** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **Untertitelübersetzung** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64 unterstützt CPU und NVIDIA CUDA. Apple Silicon verwendet Metal. Die Tabellen dokumentieren verfügbare Modellrouten, ursprüngliche Inferenz-Engines, Eingaben, Laufzeiten und Befehle zur Reproduktion. [Modelle und Benchmarks](../benchmarks.md)

Modellgewichte können bei der ersten Verwendung heruntergeladen werden.

| Modelle und Leistung · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[Vollständige Benchmarks und Messverfahren](../benchmarks.md)

### Selbst trainierter BS-RoFormer für sieben Spuren

Wir haben B400 trainiert, um Hauptgesang, Begleitgesang, Gitarre, Schlagzeug, Bass, Klavier und weitere Instrumente in einem Durchlauf zu trennen. Die Messungen früherer Versionen werden mit nativen Werkzeugen ohne Python erneut geprüft. [Messwerte zur Trennung](../benchmarks.md#stem-separation)

## Oberfläche erstellen

Erstelle die OpenCC-Oberfläche auf der jeweiligen Plattform. Die Inferenz-Engine wird als kompilierte SDK-Bibliotheken bereitgestellt.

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

## Quellcode und Lizenzen

Der eigene Quellcode von OpenCC steht unter Apache-2.0. Für Host-Anwendungen, Abhängigkeiten und Modellgewichte gelten die jeweiligen Bedingungen. [Build-Anleitung](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Drittanbieterhinweise](../../THIRD_PARTY_NOTICES.md) · [Modellbedingungen](../../MODEL-WEIGHTS.md)
