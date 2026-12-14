# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · **Italiano** · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
Scegli OpenCC per i file e OpenCC Live per sottotitoli in diretta, dettatura e riunioni. Termina l’attività e torna alla schermata iniziale per cambiare.

- **[OpenCC · Elaborazione offline](#opencc-offline)** — Crea e traduci sottotitoli con codici temporali o separa sette tracce da file e URL supportati.
- **[OpenCC Live](#opencc-live)** — Audio e video · Dettatura al cursore · Trascrizione delle riunioni

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/it/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/it/macos.html) · [OpenCC 1.3.0 Manuale utente](https://lindazhang1220-rgb.github.io/OpenCC/it/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="Guarda il video di presentazione di OpenCC" width="480">
</a>

[Guarda il video di presentazione di OpenCC](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · Elaborazione offline

Crea e traduci sottotitoli con codici temporali o separa sette tracce da file e URL supportati.


Velocità offline come multiplo del tempo reale. **35,5×** equivale a 35,5 secondi di audio per ogni secondo di inferenza nativa. Windows usa i7-14700KF e RTX 4090. Il Mac usa Apple M5.

### Riconoscimento vocale

| Modello | **Windows CPU** | Windows CUDA | Mac Metal |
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

### Traduzione vocale diretta

| Modello | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3,0×** | 39,1× | 6,4× |
| Index-Echo S2TT 9B | **0,82×** | 12,6× | 2,0× |

### Traduzione di sottotitoli

| Modello | **Windows CPU** | Windows CUDA | Mac Metal |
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

### Separazione delle tracce

| Modello | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7,8×** | 25,1× | 16,0× |
| B62 | **2,4×** | 19,6× | 3,3× |
| BS-Karaoke + BS-SW | **0,92×** | 10,4× | 2,1× |

— indica che manca una misurazione pubblicata. La traduzione usa l’intervallo dei sottotitoli originali.

[Input, metodo di misura e confronti](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · Sottotitoli in diretta, dettatura e riunioni

Seleziona lingua e dispositivo. Puoi cambiare il modello consigliato. I file necessari vengono scaricati all’avvio. Ogni area ha le proprie impostazioni di download.

- **Audio e video** — Seleziona l’app anche prima della riproduzione e attiva i sottotitoli. L’audio di sistema include anche altre app e notifiche. Per impostazione predefinita, quando interrompi non vengono salvati audio o sottotitoli.
- **Dettatura al cursore** — Scegli microfono e scorciatoia. Posiziona il cursore in un campo, tieni premuti i tasti mentre parli e rilasciali per inserire una sola volta il testo finale. In modalità alternata premi di nuovo per terminare. Esc annulla l’inserimento.
- **Trascrizione delle riunioni** — Seleziona l’app della riunione e il microfono senza duplicare le fonti. Avvia con il consenso dei partecipanti. Dopo l’arresto salva i file MP3 e SRT. Per i video attiva la registrazione prima di iniziare.

Autorizza il microfono. In macOS consenti anche la registrazione dell’audio di sistema e l’accessibilità per inserire il testo.

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/it/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/it/macos.html#live) · [Dati e metodo](../live-performance.md)

### Sottotitoli visibili

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — Nessun aumento costante del ritardo negli ultimi cinque minuti.

Ritardo delle frasi abbinate a fine frase durante la riproduzione normale (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### Primo testo / Testo finale / Velocità di calcolo

Ritardo mediano del motore in secondi dall’inizio del parlato per il primo testo e dalla fine per quello definitivo. La velocità è la durata audio divisa per il tempo di calcolo.

| Modello | Campione | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* Almeno metà dei segmenti corrispondenti era già definitiva alla fine del parlato.

### Confronto a parità di modello

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | Velocità di calcolo | CER |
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

## Download

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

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

## Novità

**[2.0.0](../RELEASE-v2.0.0.md)** · Scegli OpenCC per i file e OpenCC Live per sottotitoli in diretta, dettatura e riunioni. Termina l’attività e torna alla schermata iniziale per cambiare.

**[1.3.1](../RELEASE-v1.3.1.md)** · Se Studio è vuoto, seleziona StemDeck · New song in OpenCC e fai clic su Send to host. StemDeck salva e apre un nuovo brano con le tracce ricevute.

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

Seleziona l’ingranaggio in alto a destra. L’intestazione mostra OpenCC 2.0.0.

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
