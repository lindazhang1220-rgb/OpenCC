# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · **Deutsch** · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC ist eine Desktop-App für zeitcodierte Untertitel. Sie starten sie direkt oder aus einem kompatiblen Editor oder Player. Nach dem Modelldownload verarbeitet OpenCC lokale Dateien auf Ihrem Gerät.

**OpenCC in 59 Sekunden**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/de/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/de/macos.html) · [OpenCC 1.2.2 Benutzerhandbuch](https://lindazhang1220-rgb.github.io/OpenCC/de/)

## CPU-Beschleunigung unter Windows

Auf demselben Intel Core i7-14700KF senkte OpenCC den RTF der nativen Inferenz in zehn optimierten Spracherkennungskonfigurationen um 47,20 bis 70,83 % gegenüber den ursprünglichen Engines. Bei CPU-Übersetzungen sank der RTF für HY-MT2 1.8B um 22,89 % und für Index-Translate 2B um 21,87 %.

| Modell | Backend | Ursprüngliche Engine | Ursprünglicher RTF | OpenCC-RTF | RTF-Verbesserung |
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

Bei gleicher Eingabe bedeutet ein niedrigerer RTF eine schnellere Inferenz. Das Laden des Modells wird separat gemessen. [Vollständige Benchmarks und Messverfahren](../benchmarks.md)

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

## Neuigkeiten

**[1.2.2](../RELEASE-v1.2.2.md)** · **Zweisprachige Untertitel**. Wählen Sie Transkribieren und übersetzen und als Ergebnis zweisprachige Untertitel. Original und Übersetzung erhalten denselben Zeitcode. Senden Sie die Untertitel an das gewünschte Fenster oder speichern Sie eine neue SRT-Datei.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Zweisprachige Untertitel">

**[1.2.1](../RELEASE-v1.2.1.md)** Lokale Dateien und unterstützte URLs lassen sich mit B400, B62 oder Ensemble in sieben Spuren trennen. Ausgewählte Spuren als WAV exportieren oder an StemDeck und Audacity senden. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/de/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/de/macos.html#stem-separation)

## Downloads

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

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

Klicken Sie oben rechts auf das Zahnrad. In den Einstellungen steht OpenCC 1.2.2.

- Wählen Sie die Oberflächensprache oder übernehmen Sie die Sprache des Hosts oder Systems. Das Erscheinungsbild folgt dem System.
- Wählen Sie Automatisch, Hugging Face oder ModelScope. Jeder Modellordner speichert seine Quelle. Neue Ordner beginnen mit Automatisch.
- Wählen Sie den Modellordner und öffnen Sie OpenCC erneut. Vorhandene Dateien bleiben im bisherigen Ordner. Ein leerer Ordner kann erneute Downloads von Modellen und Medienwerkzeugen erfordern.
- Wählen Sie den Startordner für das Speichern als neue Untertiteldatei. Er gilt sofort. Mit Standard verwenden setzen Sie den Ordner zurück.

In den Einstellungen lässt sich der Downloadordner für Audio und Video ändern oder direkt öffnen.

## Fehlerbehebung

Fehlt das Ziel, prüfen Sie Integration und Dateipfad. Öffnen Sie für Buzz dessen Verlaufsfenster. Exportieren Sie sonst die SRT-Datei oder erzeugen Sie für ein weiteres Fenster ein neues Ergebnis.

## Modelle und Leistung

- **Spracherkennung** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Untertitelübersetzung** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 unterstützt CPU und NVIDIA CUDA. Apple Silicon verwendet Metal. Die Tabellen dokumentieren verfügbare Modellrouten, ursprüngliche Inferenz-Engines, Eingaben, Laufzeiten und Befehle zur Reproduktion. [Modelle und Benchmarks](../benchmarks.md)

Modellgewichte können bei der ersten Verwendung heruntergeladen werden.

| Modelle und Leistung · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

Mit diesen Befehlen im Stammverzeichnis des Repositorys lassen sich die veröffentlichten Zahlen ohne Modelldownload prüfen.

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### Selbst trainierter BS-RoFormer für sieben Spuren

Wir haben B400 trainiert, um Hauptgesang, Begleitgesang, Gitarre, Schlagzeug, Bass, Klavier und weitere Instrumente in einem Durchlauf zu trennen. B400 ist das kleinste und schnellste Sieben-Spur-Modell von OpenCC. Die FP32-Gewichte für Windows sind 206,4 MB groß. Die gemessene Trennung erreicht das 5,0-Fache der Echtzeit auf der Windows-CPU, 7,3× mit CUDA und 17,3× auf Apple M5 mit Metal. [Messwerte zur Trennung](../../README.md#in-house-bs-roformer--seven-stem-separation)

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
