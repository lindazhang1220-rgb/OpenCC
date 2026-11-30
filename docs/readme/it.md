# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · **Italiano** · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**Riconoscimento vocale e traduzione dei sottotitoli in locale, accelerati sulla CPU di Windows.**

OpenCC integra modelli locali in AutoSubs, Subtitle Edit e Buzz. Puoi generare e tradurre i sottotitoli anche su un PC Windows senza GPU dedicata.

OpenCC trascrive i contenuti multimediali e traduce i sottotitoli sul dispositivo. L’anteprima mostra 20 sottotitoli per pagina e consente di andare a un codice temporale. Puoi inviare o salvare l’intera traccia selezionata da qualsiasi pagina.

## Accelerazione su CPU in Windows

Sullo stesso Intel Core i7-14700KF, OpenCC ha ridotto l’RTF dell’inferenza nativa dal 47,20% al 70,83% in dieci configurazioni di riconoscimento ottimizzate rispetto ai motori originali. Nella traduzione su CPU l’RTF è sceso del 22,89% per HY-MT2 1.8B e del 21,87% per Index-Translate 2B.

| Modello | Backend | Motore originale | RTF originale | RTF OpenCC | Miglioramento RTF |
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

A parità di input, un RTF più basso indica un’inferenza più veloce. Il caricamento del modello si misura separatamente. [Benchmark completi e metodo di misurazione](../benchmarks.md)

## Download

Installa prima l’applicazione host dal suo editore. Poi scarica il programma di installazione di OpenCC per aggiungere il plug-in. Il pacchetto contiene solo componenti OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · Installa prima l’app Buzz originale, poi configura la connessione locale di OpenCC.

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[Scarica la versione](https://github.com/lindazhang1220-rgb/OpenCC/releases) · I valori SHA-256 degli installer sono nella pagina della versione.

## Installazione e utilizzo

1. Chiudi l’applicazione ospitante, apri il programma di installazione di OpenCC e segui le istruzioni.
2. Scegli il contenuto, avvia l’elaborazione e controlla l’anteprima. In Subtitle Edit invia il risultato all’editor attivo, dove puoi annullare l’operazione o salvare con un altro nome. In AutoSubs invialo alla finestra originale o alla cronologia.
3. Per rimuovere il componente aggiuntivo, ripristina l’applicazione ospitante con lo strumento di manutenzione OpenCC su Windows o con il programma di installazione su macOS. I sottotitoli e la cache dei modelli vengono conservati.

In Buzz 1.4.5, apri OpenCC dalla barra degli strumenti e salva il risultato nella cronologia di Buzz. Buzz 1.4.3–1.4.4 usa una connessione locale. [Buzz](../../integrations/buzz-local/)

## Schermate

![Impostazioni di riconoscimento e traduzione](../screenshots/opencc-model-selection.png)

![Anteprima dei sottotitoli](../screenshots/opencc-subtitle-preview.png)

## Modelli e prestazioni

- **Riconoscimento vocale** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Traduzione dei sottotitoli** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 supporta CPU e NVIDIA CUDA. Apple Silicon usa Metal. Le tabelle riportano le configurazioni disponibili, i motori di inferenza originali, gli input, i tempi e i comandi per riprodurre le misurazioni. [Modelli e misurazioni](../benchmarks.md)

I pesi del modello possono essere scaricati al primo utilizzo.

## Compilare l’interfaccia

Compila l’interfaccia OpenCC sulla piattaforma corrispondente. Il motore di inferenza è fornito come librerie SDK compilate.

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [Italiano](../releases/v1.0.0/it.md)

## Codice sorgente e licenze

Il codice originale di OpenCC è concesso in licenza Apache-2.0. Le applicazioni ospitanti, le dipendenze e i pesi dei modelli mantengono le rispettive condizioni. [Istruzioni di compilazione](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Avvisi di terze parti](../../THIRD_PARTY_NOTICES.md) · [Condizioni dei modelli](../../MODEL-WEIGHTS.md)
