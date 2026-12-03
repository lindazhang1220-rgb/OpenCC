# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · **Italiano** · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC è un’app desktop che crea sottotitoli con codici temporali. Puoi aprirla direttamente o da un editor o lettore compatibile. Dopo aver scaricato i modelli, i file locali vengono elaborati sul dispositivo.

<table>
  <tbody>
    <tr>
      <td align="center" width="116"><a href="https://github.com/tmoroney/auto-subs"><img src="../host-icons/autosubs.png" width="44" height="44" alt=""><br>AutoSubs</a></td>
      <td align="center" width="116"><a href="https://github.com/SubtitleEdit/subtitleedit"><img src="../host-icons/subtitle-edit.png" width="44" height="44" alt=""><br>Subtitle&nbsp;Edit</a></td>
      <td align="center" width="116"><a href="https://github.com/chidiwilliams/buzz"><img src="../host-icons/buzz.png" width="44" height="44" alt=""><br>Buzz</a></td>
      <td align="center" width="116"><a href="https://github.com/TypesettingTools/Aegisub"><img src="../host-icons/aegisub.png" width="44" height="44" alt=""><br>Aegisub</a></td>
    </tr>
    <tr>
      <td align="center" width="116"><a href="https://www.videolan.org/vlc/"><img src="../host-icons/vlc.png" width="44" height="44" alt=""><br>VLC</a></td>
      <td align="center" width="116"><a href="https://potplayer.tv/"><img src="../host-icons/potplayer.png" width="44" height="44" alt=""><br>PotPlayer</a></td>
      <td align="center" width="116"><a href="https://github.com/iina/iina"><img src="../host-icons/iina.png" width="44" height="44" alt=""><br>IINA</a></td>
      <td></td>
    </tr>
  </tbody>
</table>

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

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## Installazione

### Windows x64

Esegui il file EXE su Windows x64. Dopo l’installazione, apri OpenCC dal menu Start o da un’app compatibile.

### macOS 26 · Apple Silicon

Su un Mac con chip Apple e macOS 26, apri il DMG arm64 e poi OpenCC Setup. Dopo l’installazione, apri OpenCC da Applicazioni.

Setup rileva le app installate. Salva il lavoro e chiudi le app quando richiesto. Per aggiungerne una in seguito, usa Scan for hosts.

**Open Anyway** · Prova ad aprire l’app. Se macOS la blocca, chiudi l’avviso con Fine. Apri menu Apple → Impostazioni di Sistema → Privacy e sicurezza, quindi scorri fino a Sicurezza. Seleziona Apri comunque accanto a OpenCC Setup o OpenCC e conferma. Se richiesto, inserisci la password di accesso del Mac nella finestra di sistema e premi OK. Se il pulsante manca, prova a riaprire l’app. [Apple Support](https://support.apple.com/en-us/102445)

## Creare sottotitoli

Scegli un file audio o video oppure incolla un URL supportato. Seleziona la lingua parlata e controlla il modello consigliato e le stelle di qualità e velocità. Premi Generate. Il download indica quale risorsa è in corso. Con le risorse installate, i file locali funzionano offline.

## Inviare e salvare

Nell’anteprima scegli Receiving window sopra l’elenco, quindi Send to host. L’app di origine è preselezionata. Se apri direttamente OpenCC, la destinazione deve usare lo stesso percorso del file, anche per un URL scaricato. Save as a new subtitle file salva un SRT che puoi riaprire. Se usi un URL, copia il percorso del file scaricato mostrato nella sezione di input e apri quel file nell’app host.

![OpenCC 1.1.0 · Anteprima con tempi](../screenshots/opencc-1.1.0-result-preview.png)

## Usare OpenCC in un’altra applicazione

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[Manuale utente · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## Risoluzione dei problemi

Se la finestra non compare, verifica l’integrazione e il percorso. Per inviare a Buzz, apri la finestra della cronologia. Puoi esportare SRT o generare un nuovo risultato per un’altra finestra.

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
