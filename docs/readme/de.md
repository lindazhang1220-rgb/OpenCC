# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · **Deutsch** · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**Beschleunigte lokale Spracherkennung und Untertitelübersetzung auf der Windows-CPU.**

OpenCC integriert lokale Modelle in AutoSubs, Subtitle Edit und Buzz. Damit lassen sich Untertitel auf einem Windows-PC ohne dedizierte GPU erstellen und übersetzen.

OpenCC transkribiert Medien und übersetzt Untertitel direkt auf dem Gerät. Die Vorschau zeigt 20 Untertitel pro Seite und erlaubt das Springen zu einem Timecode. Die gesamte ausgewählte Spur lässt sich von jeder Seite aus übergeben oder speichern.

## CPU-Beschleunigung unter Windows

Auf demselben Intel Core i7-14700KF senkte OpenCC den RTF der nativen Inferenz in zehn optimierten Spracherkennungskonfigurationen um 47,20 bis 70,83 % gegenüber den ursprünglichen Engines. Bei CPU-Übersetzungen sank der RTF für HY-MT2 1.8B um 22,89 % und für Index-Translate 2B um 21,87 %.

| Modell | Backend | Ursprüngliche Engine | Ursprünglicher RTF | OpenCC-RTF | RTF-Verbesserung |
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

Bei gleicher Eingabe bedeutet ein niedrigerer RTF eine schnellere Inferenz. Das Laden des Modells wird separat gemessen. [Vollständige Benchmarks und Messverfahren](../benchmarks.md)

## Downloads

Installiere zuerst die Hostanwendung beim jeweiligen Anbieter. Lade dann das OpenCC-Installationsprogramm herunter. Es enthält ausschließlich OpenCC-Komponenten.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · Installiere zuerst die Original-App Buzz und richte dann die lokale OpenCC-Verbindung ein.

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[Release herunterladen](https://github.com/lindazhang1220-rgb/OpenCC/releases) · Die SHA-256-Prüfsummen stehen auf der Release-Seite.

## Installation und Verwendung

1. Beende die Hostanwendung, öffne das OpenCC-Installationspaket und folge den Anweisungen.
2. Wähle die Mediendatei, starte die Verarbeitung und prüfe die Vorschau. In Subtitle Edit übergibst du das Ergebnis an den aktiven Editor und kannst es rückgängig machen oder separat speichern. In AutoSubs geht das Ergebnis an das ursprüngliche Fenster oder den Transkriptionsverlauf.
3. Verwende zur Deinstallation die OpenCC-Wartungsfunktion unter Windows oder das Installationsprogramm unter macOS, um die Host-Anwendung wiederherzustellen. Untertitel und Modellcache bleiben erhalten.

Öffne OpenCC in Buzz 1.4.5 über die Symbolleiste und speichere das Ergebnis im Buzz-Verlauf. Buzz 1.4.3–1.4.4 verwendet eine lokale Verbindung. [Buzz](../../integrations/buzz-local/)

## Bildschirmfotos

![Einstellungen für Erkennung und Übersetzung](../screenshots/opencc-model-selection.png)

![Untertitelvorschau](../screenshots/opencc-subtitle-preview.png)

## Modelle und Leistung

- **Spracherkennung** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Untertitelübersetzung** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 unterstützt CPU und NVIDIA CUDA. Apple Silicon verwendet Metal. Die Tabellen dokumentieren verfügbare Modellrouten, ursprüngliche Inferenz-Engines, Eingaben, Laufzeiten und Befehle zur Reproduktion. [Modelle und Benchmarks](../benchmarks.md)

Modellgewichte können bei der ersten Verwendung heruntergeladen werden.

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [Deutsch](../releases/v1.0.0/de.md)

## Quellcode und Lizenzen

Der eigene Quellcode von OpenCC steht unter Apache-2.0. Für Host-Anwendungen, Abhängigkeiten und Modellgewichte gelten die jeweiligen Bedingungen. [Build-Anleitung](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Drittanbieterhinweise](../../THIRD_PARTY_NOTICES.md) · [Modellbedingungen](../../MODEL-WEIGHTS.md)
