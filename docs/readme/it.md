# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · **Italiano** · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC è un’app desktop che crea sottotitoli con codici temporali. Puoi aprirla direttamente o da un editor o lettore compatibile. Dopo aver scaricato i modelli, i file locali vengono elaborati sul dispositivo.

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/it/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/it/macos.html) · [OpenCC 1.3.0 Manuale utente](https://lindazhang1220-rgb.github.io/OpenCC/it/)

## Accelerazione su CPU in Windows

Velocità offline come multiplo del tempo reale. **35,5×** equivale a 35,5 secondi di audio per ogni secondo di inferenza nativa. Windows usa i7-14700KF e RTX 4090. Il Mac usa Apple M5.

### Riconoscimento vocale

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

### Traduzione vocale diretta

| | Index-Echo S2TT 2B | Index-Echo S2TT 9B |
| --- | ---: | ---: |
| **Windows CPU** | **3,0×** | **0,82×** |
| Windows CUDA | 39,1× | 12,6× |
| Mac Metal | 6,4× | 2,0× |

### Traduzione di sottotitoli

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

### Separazione delle tracce

| | B400 | B62 | BS-Karaoke + BS-SW |
| --- | ---: | ---: | ---: |
| **Windows CPU** | **7,9×** | **2,5×** | **0,94×** |
| Windows CUDA | — | — | — |
| Mac Metal | 8,4× | — | — |

† indica chiamate native archiviate di OpenCC 1.0.0. — indica che manca una misurazione pubblicata. La traduzione usa l’intervallo dei sottotitoli originali.

[Input, metodo di misura e confronti](../benchmarks.md#offline-throughput)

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

## Download

[OpenCC 1.3.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.3.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

## Installazione

All’apertura del programma di installazione di OpenCC, scegli la lingua. Se disponibile, la lingua del sistema è già selezionata.

### Windows x64

Esegui il file EXE su Windows x64. Dopo l’installazione, apri OpenCC dal menu Start o da un’app compatibile.

### macOS 26 · Apple Silicon

Su un Mac con chip Apple e macOS 26, apri il DMG arm64 e poi OpenCC Setup. Dopo l’installazione, apri OpenCC da Applicazioni.

**Open Anyway**

Prova ad aprire l’app. Se macOS la blocca, chiudi l’avviso con Fine. Apri menu Apple → Impostazioni di Sistema → Privacy e sicurezza, quindi scorri fino a Sicurezza. Seleziona Apri comunque accanto a OpenCC Setup o OpenCC e conferma. Se richiesto, inserisci la password di accesso del Mac nella finestra di sistema e premi OK. Se il pulsante manca, prova a riaprire l’app.

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## Creare sottotitoli

Accuratezza e velocità sono valutate da 0 a 5. I punteggi sono mostrati con due decimali.

Scegli un file audio o video oppure incolla un URL supportato. Seleziona la lingua parlata e controlla il modello consigliato e le stelle di qualità e velocità. Premi Generate. Il download indica quale risorsa è in corso. Con le risorse installate, i file locali funzionano offline.

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## Inviare e salvare

Nell’anteprima scegli Receiving window sopra l’elenco, quindi Send to host. L’app di origine è preselezionata. Se apri direttamente OpenCC, la destinazione deve usare lo stesso percorso del file, anche per un URL scaricato. Save as a new subtitle file salva un SRT che puoi riaprire. Se usi un URL, copia il percorso del file scaricato mostrato nella sezione di input e apri quel file nell’app host.

![OpenCC · Anteprima con tempi](../screenshots/opencc-1.1.0-result-preview.png)

**Scopri OpenCC 1.3.0 in 61 secondi**

https://github.com/user-attachments/assets/0ba7fafa-aab6-4e33-8b81-cdf214c3cdff

## Novità

**[1.3.0](../RELEASE-v1.3.0.md)** · **Traduzione vocale diretta**

Apri un file o un URL supportato. Scegli Trascrivi e traduci, imposta il cinese come lingua di partenza e seleziona Index-Echo S2TT 2B o 9B per la trascrizione. Scegli inglese, giapponese o spagnolo. Echo svolge entrambe le operazioni e nasconde il selettore del modello di traduzione.

Scegli i sottotitoli bilingui e avvia il processo. Controlla le coppie e salva un file SRT o invia il risultato all’applicazione host. Le due righe condividono gli stessi tempi.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/it/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/it/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **Sottotitoli bilingui**. Scegli la trascrizione con traduzione, poi i sottotitoli bilingui nel contenuto del risultato. Originale e traduzione condividono gli stessi tempi. Seleziona la finestra di destinazione oppure salva un nuovo file SRT.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Sottotitoli bilingui">

**[1.2.1](../RELEASE-v1.2.1.md)** Separa i file locali o i contenuti degli URL supportati in sette tracce con B400, B62 o Ensemble. Esporta le tracce scelte in WAV o inviale a StemDeck o Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/it/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/it/macos.html#stem-separation)

## Usare OpenCC in un’altra applicazione

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/it/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/it/macos.html#autosubs)

Carica il media, premi OpenCC in alto, invia alla finestra iniziale e conferma il salvataggio. Riapri la voce dalla cronologia.

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/it/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/it/macos.html#subtitle-edit)

Apri il video e usa il comando OpenCC in alto. Invia al documento di origine, verifica le righe, salva e riapri l’SRT.

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/it/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/it/macos.html#buzz)

Premi OpenCC sulla barra e scegli il file se richiesto. Invia e salva nella cronologia di Buzz. Apri la voce con un doppio clic ed esporta SRT se serve.

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/it/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/it/macos.html#aegisub)

Apri il video con Video → Open Video e usa il menu OpenCC. Invia al documento, salva e riapri il file ASS.

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/it/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/it/macos.html#vlc)

Usa il menu OpenCC. Invia a VLC e verifica il testo riproducendo il video. Alla riapertura, se serve, carica l’SRT dal menu dei sottotitoli.

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/it/windows.html#potplayer)

Fai clic destro sul video e scegli Subtitles → Subtitle Searching → Search Subtitles on OpenCC. Invia, verifica il testo e riapri il video con l’SRT salvato.

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/it/macos.html#iina)

Usa il menu OpenCC, invia e verifica il testo sul video. Riapri lo stesso video per ritrovare la traccia o esporta un SRT separato.

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/it/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/it/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/it/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/it/macos.html#stem-separation)

## Impostazioni di OpenCC

Seleziona l’ingranaggio in alto a destra. L’intestazione mostra OpenCC 1.3.0.

- Scegli la lingua dell’interfaccia o segui quella dell’app host o del sistema. L’aspetto segue il sistema.
- Scegli Automatico, Hugging Face o ModelScope. Ogni cartella dei modelli conserva la propria fonte. Una nuova cartella usa Automatico.
- Scegli la cartella dei modelli e riapri OpenCC. I file esistenti restano dove sono. Con una cartella vuota potrebbe servire scaricare di nuovo modelli e strumenti multimediali.
- Scegli la cartella iniziale quando salvi un nuovo file di sottotitoli. La modifica è immediata. Puoi ripristinare la cartella predefinita.

Nelle impostazioni puoi cambiare la cartella di download dei file audio e video o aprirla direttamente.

## Risoluzione dei problemi

Se la finestra non compare, verifica l’integrazione e il percorso. Per inviare a Buzz, apri la finestra della cronologia. Puoi esportare SRT o generare un nuovo risultato per un’altra finestra.

## Modelli e prestazioni

- **Riconoscimento vocale** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **Traduzione dei sottotitoli** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64 supporta CPU e NVIDIA CUDA. Apple Silicon usa Metal. Le tabelle riportano le configurazioni disponibili, i motori di inferenza originali, gli input, i tempi e i comandi per riprodurre le misurazioni. [Modelli e misurazioni](../benchmarks.md)

I pesi del modello possono essere scaricati al primo utilizzo.

| Modelli e prestazioni · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[Benchmark completi e metodo di misurazione](../benchmarks.md)

### BS-RoFormer addestrato in casa per separare sette tracce

Abbiamo addestrato B400 per separare in un solo passaggio voce principale, cori, chitarra, batteria, basso, pianoforte e altri strumenti. Stiamo verificando le misurazioni delle versioni precedenti con strumenti nativi senza Python. [Misure di separazione](../benchmarks.md#stem-separation)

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/)

## Codice sorgente e licenze

Il codice originale di OpenCC è concesso in licenza Apache-2.0. Le applicazioni ospitanti, le dipendenze e i pesi dei modelli mantengono le rispettive condizioni. [Istruzioni di compilazione](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Avvisi di terze parti](../../THIRD_PARTY_NOTICES.md) · [Condizioni dei modelli](../../MODEL-WEIGHTS.md)
