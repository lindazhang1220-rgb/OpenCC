# OpenCC 1.0.0

OpenCC trascrive i contenuti multimediali e traduce i sottotitoli sul dispositivo. L’anteprima mostra 20 sottotitoli per pagina e consente di andare a un codice temporale. Puoi inviare o salvare l’intera traccia selezionata da qualsiasi pagina.

[English](../../../RELEASE-v1.0.0.md)

## Download

Installa prima l’applicazione host dal suo editore. Poi scarica il programma di installazione di OpenCC per aggiungere il plug-in. Il pacchetto contiene solo componenti OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- SHA-256 · `SHA256SUMS.txt`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.2–1.4.5 · Installa prima l’app Buzz originale, poi configura la connessione locale di OpenCC.

Il programma di installazione per Apple Silicon richiede macOS 15 o successivo. Alcune librerie di inferenza scaricate su richiesta richiedono macOS 26 o successivo.

## Installazione e utilizzo

1. Chiudi l’applicazione ospitante, apri il programma di installazione di OpenCC e segui le istruzioni.
2. Scegli il contenuto, avvia l’elaborazione e controlla l’anteprima. In Subtitle Edit invia il risultato all’editor attivo, dove puoi annullare l’operazione o salvare con un altro nome. In AutoSubs invialo alla finestra originale o alla cronologia.
3. Per rimuovere il componente aggiuntivo, ripristina l’applicazione ospitante con lo strumento di manutenzione OpenCC su Windows o con il programma di installazione su macOS. I sottotitoli e la cache dei modelli vengono conservati.

## Modelli e prestazioni

- **Riconoscimento vocale** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Traduzione dei sottotitoli** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 supporta CPU e NVIDIA CUDA. Apple Silicon usa Metal. Le tabelle riportano le configurazioni disponibili, i motori di inferenza originali, gli input, i tempi e i comandi per riprodurre le misurazioni. [Modelli e misurazioni](../../benchmarks.md)

## Codice sorgente e licenze

Il codice originale di OpenCC è concesso in licenza Apache-2.0. Le applicazioni ospitanti, le dipendenze e i pesi dei modelli mantengono le rispettive condizioni. [Istruzioni di compilazione](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [Avvisi di terze parti](../../../THIRD_PARTY_NOTICES.md) · [Condizioni dei modelli](../../../MODEL-WEIGHTS.md)

