# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · **Deutsch** · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
Für Dateien wählst du OpenCC, für Live-Untertitel, Diktate und Besprechungen OpenCC Live. Beende die Aufgabe und wechsle über die Startseite.

- **[OpenCC · Offline](#opencc-offline)** — Erstelle Untertitel mit Zeitcodes, übersetze sie oder trenne sieben Spuren aus Dateien und unterstützten URLs.
- **[OpenCC Live](#opencc-live)** — Audio und Video · Am Cursor diktieren · Besprechung aufzeichnen

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/de/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/de/macos.html) · [OpenCC 1.3.0 Benutzerhandbuch](https://lindazhang1220-rgb.github.io/OpenCC/de/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="Das Video zu OpenCC ansehen" width="480">
</a>

[Das Video zu OpenCC ansehen](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · Offline

Erstelle Untertitel mit Zeitcodes, übersetze sie oder trenne sieben Spuren aus Dateien und unterstützten URLs.


Offline-Geschwindigkeit als Vielfaches der Echtzeit. **35,5×** entspricht 35,5 Sekunden Audio pro Sekunde nativer Inferenz. Windows verwendet i7-14700KF und RTX 4090. Der Mac verwendet Apple M5.

### Spracherkennung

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

### Direkte Sprachübersetzung

| Modell | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3,0×** | 39,1× | 6,4× |
| Index-Echo S2TT 9B | **0,82×** | 12,6× | 2,0× |

### Untertitelübersetzung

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

### Spurtrennung

| Modell | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7,8×** | 25,1× | 16,0× |
| B62 | **2,4×** | 19,6× | 3,3× |
| BS-Karaoke + BS-SW | **0,92×** | 10,4× | 2,1× |

— kennzeichnet eine fehlende veröffentlichte Messung. Bei Untertiteln zählt die Zeitspanne der Originaluntertitel.

[Eingaben, Messmethode und Engine-Vergleiche](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · Live-Untertitel, Diktat und Besprechungen

Wähle Sprache und Gerät. Du kannst das empfohlene Modell ändern. Fehlende Dateien werden beim Start geladen. Die Downloadquelle legst du in den jeweiligen Einstellungen fest.

- **Audio und Video** — Wähle die App, schalte Live-Untertitel ein und starte die Wiedergabe. Systemaudio enthält auch andere Apps und Hinweise. Standardmäßig schließt sich beim Stoppen das Fenster, ohne Ton oder Untertitel zu speichern.
- **Am Cursor diktieren** — Lege Mikrofon und Tastenkürzel fest. Setze den Cursor ins Textfeld. Halte die Tasten beim Sprechen gedrückt und lasse sie los, um den fertigen Text einmal einzufügen. Im Umschaltmodus erneut drücken. Esc bricht die Eingabe ab.
- **Besprechung aufzeichnen** — Wähle Konferenz-App und Mikrofon für beide Seiten, jede Quelle nur einmal. Hole die Zustimmung ein und starte. Klicke nach dem Stoppen auf Speichern, um MP3 und SRT zu erhalten. Für Videos aktiviere die Aufnahme vor dem Start.

Erlaube den Mikrofonzugriff. Unter macOS benötigt OpenCC außerdem Zugriff auf Systemaudio und zum Einfügen von Text die Bedienungshilfen.

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/de/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/de/macos.html#live) · [Daten und Messverfahren](../live-performance.md)

### Sichtbare Untertitel

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — In den letzten fünf Minuten stieg die Verzögerung nicht dauerhaft an.

Anzeigeverzögerung erkannter Satzenden bei normaler Wiedergabe (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### Erster Text / Endfassung / Rechentempo

Mediane Antwortzeit der Engine in Sekunden ab Sprachbeginn bzw. ab Sprachende. Das Tempo entspricht der Audiodauer geteilt durch die Rechenzeit.

| Modell | Audio | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* Bei mindestens der Hälfte der erkannten Abschnitte stand der Text am Ende bereits fest.

### Gleiches Modell im Vergleich

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | Rechentempo | CER |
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

## Neuigkeiten

**[2.0.0](../RELEASE-v2.0.0.md)** · Für Dateien wählst du OpenCC, für Live-Untertitel, Diktate und Besprechungen OpenCC Live. Beende die Aufgabe und wechsle über die Startseite.

**[1.3.1](../RELEASE-v1.3.1.md)** · Wenn in Studio kein Song geöffnet ist, wählen Sie in OpenCC StemDeck · New song und klicken Sie auf Send to host. StemDeck speichert und öffnet einen neuen Song mit den empfangenen Spuren.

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

Klicken Sie oben rechts auf das Zahnrad. In den Einstellungen steht OpenCC 2.0.0.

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
