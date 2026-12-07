# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · **Italiano** · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC è un’app desktop che crea sottotitoli con codici temporali. Puoi aprirla direttamente o da un editor o lettore compatibile. Dopo aver scaricato i modelli, i file locali vengono elaborati sul dispositivo.

**Scopri OpenCC in 59 secondi**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/it/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/it/macos.html) · [OpenCC 1.2.2 Manuale utente](https://lindazhang1220-rgb.github.io/OpenCC/it/)

## Accelerazione su CPU in Windows

Sullo stesso Intel Core i7-14700KF, OpenCC ha ridotto l’RTF dell’inferenza nativa dal 47,20% al 70,83% in dieci configurazioni di riconoscimento ottimizzate rispetto ai motori originali. Nella traduzione su CPU l’RTF è sceso del 22,89% per HY-MT2 1.8B e del 21,87% per Index-Translate 2B.

| Modello | Backend | Motore originale | RTF originale | RTF OpenCC | Miglioramento RTF |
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

A parità di input, un RTF più basso indica un’inferenza più veloce. Il caricamento del modello si misura separatamente. [Benchmark completi e metodo di misurazione](../benchmarks.md)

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

## Novità

**[1.2.2](../RELEASE-v1.2.2.md)** · **Sottotitoli bilingui**. Scegli la trascrizione con traduzione, poi i sottotitoli bilingui nel contenuto del risultato. Originale e traduzione condividono gli stessi tempi. Seleziona la finestra di destinazione oppure salva un nuovo file SRT.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Sottotitoli bilingui">

**[1.2.1](../RELEASE-v1.2.1.md)** Separa i file locali o i contenuti degli URL supportati in sette tracce con B400, B62 o Ensemble. Esporta le tracce scelte in WAV o inviale a StemDeck o Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/it/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/it/macos.html#stem-separation)

## Download

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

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

Seleziona l’ingranaggio in alto a destra. L’intestazione mostra OpenCC 1.2.2.

- Scegli la lingua dell’interfaccia o segui quella dell’app host o del sistema. L’aspetto segue il sistema.
- Scegli Automatico, Hugging Face o ModelScope. Ogni cartella dei modelli conserva la propria fonte. Una nuova cartella usa Automatico.
- Scegli la cartella dei modelli e riapri OpenCC. I file esistenti restano dove sono. Con una cartella vuota potrebbe servire scaricare di nuovo modelli e strumenti multimediali.
- Scegli la cartella iniziale quando salvi un nuovo file di sottotitoli. La modifica è immediata. Puoi ripristinare la cartella predefinita.

Nelle impostazioni puoi cambiare la cartella di download dei file audio e video o aprirla direttamente.

## Risoluzione dei problemi

Se la finestra non compare, verifica l’integrazione e il percorso. Per inviare a Buzz, apri la finestra della cronologia. Puoi esportare SRT o generare un nuovo risultato per un’altra finestra.

## Modelli e prestazioni

- **Riconoscimento vocale** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Traduzione dei sottotitoli** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 supporta CPU e NVIDIA CUDA. Apple Silicon usa Metal. Le tabelle riportano le configurazioni disponibili, i motori di inferenza originali, gli input, i tempi e i comandi per riprodurre le misurazioni. [Modelli e misurazioni](../benchmarks.md)

I pesi del modello possono essere scaricati al primo utilizzo.

| Modelli e prestazioni · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

Per verificare i dati pubblicati senza scaricare i modelli, esegui questi comandi dalla directory principale del repository.

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### BS-RoFormer addestrato in casa per separare sette tracce

Abbiamo addestrato B400 per separare in un solo passaggio voce principale, cori, chitarra, batteria, basso, pianoforte e altri strumenti. È il modello a sette tracce più piccolo e veloce di OpenCC. I pesi FP32 per Windows occupano 206,4 MB. La separazione misurata raggiunge 5,0× il tempo reale su CPU Windows, 7,3× su CUDA e 17,3× su Apple M5 Metal. [Misure di separazione](../../README.md#in-house-bs-roformer--seven-stem-separation)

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
