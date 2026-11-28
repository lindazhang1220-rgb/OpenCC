# OpenCC 1.0.0

OpenCC transkribiert Medien und übersetzt Untertitel direkt auf dem Gerät. Die Vorschau zeigt 20 Untertitel pro Seite und erlaubt das Springen zu einem Timecode. Die gesamte ausgewählte Spur lässt sich von jeder Seite aus übergeben oder speichern.

[English](../../../RELEASE-v1.0.0.md)

## Downloads

Installiere zuerst die Hostanwendung beim jeweiligen Anbieter. Lade dann das OpenCC-Installationsprogramm herunter. Es enthält ausschließlich OpenCC-Komponenten.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- SHA-256 · `SHA256SUMS.txt`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.2–1.4.5 · Installiere zuerst die Original-App Buzz und richte dann die lokale OpenCC-Verbindung ein.

Das Installationsprogramm für Apple Silicon benötigt macOS 15 oder neuer. Einige bei Bedarf heruntergeladene Inferenzbibliotheken benötigen macOS 26 oder neuer.

## Installation und Verwendung

1. Beende die Hostanwendung, öffne das OpenCC-Installationspaket und folge den Anweisungen.
2. Wähle die Mediendatei, starte die Verarbeitung und prüfe die Vorschau. In Subtitle Edit übergibst du das Ergebnis an den aktiven Editor und kannst es rückgängig machen oder separat speichern. In AutoSubs geht das Ergebnis an das ursprüngliche Fenster oder den Transkriptionsverlauf.
3. Verwende zur Deinstallation die OpenCC-Wartungsfunktion unter Windows oder das Installationsprogramm unter macOS, um die Host-Anwendung wiederherzustellen. Untertitel und Modellcache bleiben erhalten.

## Modelle und Leistung

- **Spracherkennung** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Untertitelübersetzung** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 unterstützt CPU und NVIDIA CUDA. Apple Silicon verwendet Metal. Die Tabellen dokumentieren verfügbare Modellrouten, ursprüngliche Inferenz-Engines, Eingaben, Laufzeiten und Befehle zur Reproduktion. [Modelle und Benchmarks](../../benchmarks.md)

## Quellcode und Lizenzen

Der eigene Quellcode von OpenCC steht unter Apache-2.0. Für Host-Anwendungen, Abhängigkeiten und Modellgewichte gelten die jeweiligen Bedingungen. [Build-Anleitung](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [Drittanbieterhinweise](../../../THIRD_PARTY_NOTICES.md) · [Modellbedingungen](../../../MODEL-WEIGHTS.md)

