# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · **Français** · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
Choisissez OpenCC pour les fichiers et OpenCC Live pour les sous-titres en direct, la dictée et les réunions. Terminez la tâche puis revenez à l’accueil pour changer de mode.

- **[OpenCC · Hors ligne](#opencc-offline)** — Créez et traduisez des sous-titres horodatés ou séparez sept pistes à partir de fichiers et d’URL compatibles.
- **[OpenCC Live](#opencc-live)** — Audio et vidéo · Dictée au curseur · Transcription de réunion

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/fr/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/fr/macos.html) · [OpenCC 1.3.0 Manuel d’utilisation](https://lindazhang1220-rgb.github.io/OpenCC/fr/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="Voir la vidéo de présentation d’OpenCC" width="480">
</a>

[Voir la vidéo de présentation d’OpenCC](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · Hors ligne

Créez et traduisez des sous-titres horodatés ou séparez sept pistes à partir de fichiers et d’URL compatibles.


Vitesse hors ligne en multiples du temps réel. **35,5×** correspond à 35,5 secondes d’audio traitées par seconde d’inférence native. Windows utilise un i7-14700KF et une RTX 4090. Le Mac utilise une Apple M5.

### Reconnaissance vocale

| Modèle | **Windows CPU** | Windows CUDA | Mac Metal |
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

### Traduction directe de la parole

| Modèle | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3,0×** | 39,1× | 6,4× |
| Index-Echo S2TT 9B | **0,82×** | 12,6× | 2,0× |

### Traduction de sous-titres

| Modèle | **Windows CPU** | Windows CUDA | Mac Metal |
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

### Séparation des pistes

| Modèle | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7,8×** | 25,1× | 16,0× |
| B62 | **2,4×** | 19,6× | 3,3× |
| BS-Karaoke + BS-SW | **0,92×** | 10,4× | 2,1× |

— signale l’absence de mesure publiée. La traduction utilise la durée des sous-titres source.

[Entrées, méthode de mesure et comparaisons](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · Sous-titres en direct, dictée et réunions

Sélectionnez la langue et l’appareil. Vous pouvez changer le modèle proposé. Les fichiers nécessaires sont téléchargés au démarrage. Chaque espace a ses propres réglages de téléchargement.

- **Audio et vidéo** — Choisissez l’application avant ou pendant la lecture et activez les sous-titres. Le son du système inclut aussi les autres applications et les notifications. Par défaut, l’arrêt ferme la fenêtre sans enregistrer le son ni les sous-titres.
- **Dictée au curseur** — Réglez le micro et le raccourci. Placez le curseur dans un champ. Maintenez le raccourci en parlant, puis relâchez-le pour insérer le texte final une seule fois. En mode bascule, appuyez à nouveau pour terminer. Échap annule la saisie.
- **Transcription de réunion** — Sélectionnez l’application de réunion et le micro, sans doubler la même source. Démarrez avec l’accord des participants. Après l’arrêt, enregistrez les fichiers MP3 et SRT. Pour une vidéo, activez l’enregistrement avant de commencer.

Autorisez le micro. Sous macOS, autorisez aussi la capture du son système et l’accessibilité pour insérer le texte.

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/fr/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/fr/macos.html#live) · [Données et méthode](../live-performance.md)

### Sous-titres à l’écran

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — Aucune hausse continue du retard pendant les cinq dernières minutes.

Retard d’affichage des fins de phrase alignées à vitesse normale (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### Premier texte / Texte définitif / Vitesse de calcul

Délai médian du moteur en secondes depuis le début de la parole pour le premier texte et depuis la fin pour le texte définitif. La vitesse divise la durée audio par le temps de calcul.

| Modèle | Extrait | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* Au moins la moitié des segments alignés étaient déjà définitifs à leur fin.

### Comparaison à modèle identique

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | Vitesse de calcul | CER |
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

## Téléchargements

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

## Installation

À l’ouverture du programme d’installation d’OpenCC, choisissez la langue d’installation. La langue du système est présélectionnée si elle est disponible.

### Windows x64

Exécutez le fichier EXE sur Windows x64. Une fois l’installation terminée, ouvrez OpenCC depuis le menu Démarrer ou depuis une application compatible.

### macOS 26 · Apple Silicon

Sur un Mac à puce Apple sous macOS 26, ouvrez le DMG arm64, puis OpenCC Setup. Après l’installation, ouvrez OpenCC dans Applications.

**Open Anyway**

Essayez d’ouvrir l’app. Si macOS la bloque, fermez l’alerte avec Terminé. Dans le menu Apple, ouvrez Réglages Système → Confidentialité et sécurité, puis descendez jusqu’à Sécurité. Cliquez sur Ouvrir quand même pour OpenCC Setup ou OpenCC, puis confirmez. Si macOS le demande, saisissez le mot de passe de votre session Mac dans la fenêtre système, puis cliquez sur OK. Si le bouton n’apparaît pas, essayez de rouvrir l’app.

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## Créer des sous-titres

La précision et la vitesse sont notées de 0 à 5. Les notes sont affichées avec deux décimales.

Sélectionnez un fichier audio ou vidéo ou collez une URL prise en charge. Choisissez la langue parlée, consultez le modèle recommandé et ses notes de précision et de vitesse, puis cliquez sur Generate. La progression nomme la ressource téléchargée. Le traitement local peut ensuite se faire hors ligne.

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## Envoyer et enregistrer

Dans l’aperçu, choisissez Receiving window au-dessus de la liste puis Send to host. Si vous êtes parti d’une autre application, sa fenêtre est présélectionnée. Sinon, ouvrez exactement le même fichier, y compris l’original téléchargé depuis l’URL. Save as a new subtitle file crée un SRT que vous pouvez rouvrir. Avec une URL, copiez le chemin du fichier téléchargé affiché sous le média d’entrée et ouvrez ce fichier dans l’application hôte.

![OpenCC · Aperçu du texte et des temps](../screenshots/opencc-1.1.0-result-preview.png)

## Nouveautés

**[2.0.0](../RELEASE-v2.0.0.md)** · Choisissez OpenCC pour les fichiers et OpenCC Live pour les sous-titres en direct, la dictée et les réunions. Terminez la tâche puis revenez à l’accueil pour changer de mode.

**[1.3.1](../RELEASE-v1.3.1.md)** · Si Studio est vide, sélectionnez StemDeck · New song dans OpenCC, puis cliquez sur Send to host. StemDeck enregistre et ouvre un nouveau morceau avec les pistes reçues.

**[1.3.0](../RELEASE-v1.3.0.md)** · **Traduction directe de la parole**

Ouvrez un fichier ou une URL compatible. Choisissez Transcrire et traduire, puis le chinois comme langue source et Index-Echo S2TT 2B ou 9B comme modèle de transcription. Sélectionnez l’anglais, le japonais ou l’espagnol. Echo assure les deux tâches et le sélecteur de modèle de traduction disparaît.

Choisissez les sous-titres bilingues et lancez le traitement. Vérifiez chaque paire, puis enregistrez un fichier SRT ou envoyez le résultat à l’application hôte. Les deux lignes ont les mêmes repères temporels.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/fr/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/fr/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **Sous-titres bilingues**. Choisissez la transcription avec traduction, puis les sous-titres bilingues dans le contenu du résultat. Chaque sous-titre affiche le texte original et sa traduction aux mêmes instants. Sélectionnez la fenêtre de destination ou enregistrez un nouveau fichier SRT.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Sous-titres bilingues">

**[1.2.1](../RELEASE-v1.2.1.md)** Séparez un fichier local ou un média en ligne compatible en sept pistes avec B400, B62 ou Ensemble. Exportez les pistes choisies en WAV ou envoyez-les vers StemDeck ou Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/fr/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/fr/macos.html#stem-separation)

## Utiliser OpenCC dans une application

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/fr/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/fr/macos.html#autosubs)

Chargez le média et cliquez sur OpenCC en haut. Envoyez à la fenêtre d’origine, enregistrez, puis rouvrez l’entrée dans l’historique.

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/fr/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/fr/macos.html#subtitle-edit)

Ouvrez la vidéo puis utilisez la commande OpenCC en haut. Envoyez au document d’origine, vérifiez les lignes et enregistrez puis rouvrez le SRT.

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/fr/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/fr/macos.html#buzz)

Cliquez sur OpenCC dans la barre d’outils et choisissez le fichier au besoin. Envoyez et confirmez dans l’historique, puis double-cliquez sur l’entrée et exportez un SRT si nécessaire.

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/fr/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/fr/macos.html#aegisub)

Ouvrez la vidéo via Video → Open Video. Utilisez le menu OpenCC pour renvoyer au document courant. Enregistrez et rouvrez le fichier ASS.

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/fr/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/fr/macos.html#vlc)

Utilisez le menu OpenCC, envoyez, puis vérifiez une réplique à l’écran. Après réouverture, chargez le SRT enregistré via le menu des sous-titres si besoin.

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/fr/windows.html#potplayer)

Faites un clic droit sur la vidéo. Choisissez Subtitles → Subtitle Searching → Search Subtitles on OpenCC. Envoyez, vérifiez la lecture, puis rouvrez avec le SRT enregistré.

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/fr/macos.html#iina)

Utilisez le menu OpenCC et vérifiez le texte à l’écran. Rouvrez la même vidéo pour retrouver la piste. Exportez un SRT séparé si nécessaire.

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/fr/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/fr/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/fr/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/fr/macos.html#stem-separation)

## Paramètres d’OpenCC

Cliquez sur la roue dentée en haut à droite. L’en-tête affiche OpenCC 2.0.0.

- Choisissez la langue de l’interface ou suivez celle de l’application hôte ou du système. L’apparence suit le système.
- Choisissez Automatique, Hugging Face ou ModelScope. Chaque dossier de modèles conserve sa source. Un nouveau dossier utilise Automatique.
- Choisissez le dossier des modèles puis rouvrez OpenCC. Les fichiers existants restent à leur emplacement. Un dossier vide peut nécessiter de télécharger à nouveau les modèles et outils multimédias.
- Choisissez le dossier initial pour enregistrer un nouveau fichier de sous-titres. Le changement est immédiat. Vous pouvez rétablir le dossier par défaut.

Dans les réglages, vous pouvez choisir ou ouvrir directement le dossier de téléchargement des fichiers audio et vidéo.

## Dépannage

Si la fenêtre est absente, vérifiez l’intégration et le chemin. Pour envoyer le résultat à Buzz, ouvrez sa fenêtre d’historique. Vous pouvez aussi exporter un SRT ou générer un nouveau résultat pour une autre fenêtre.

## Modèles et performances

- **Reconnaissance vocale** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **Traduction de sous-titres** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64 prend en charge le CPU et NVIDIA CUDA. Apple Silicon utilise Metal. Les tableaux précisent les modes disponibles par modèle, le moteur d’inférence d’origine, les entrées, les temps et les commandes de reproduction. [Modèles et mesures](../benchmarks.md)

Les poids du modèle peuvent être téléchargés à la première utilisation.

| Modèles et performances · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[Résultats complets et méthode de mesure](../benchmarks.md)

### BS-RoFormer entraîné en interne pour séparer sept pistes

Nous avons entraîné B400 pour séparer en un passage voix principale, chœurs, guitare, batterie, basse, piano et autres instruments. Les mesures des versions précédentes sont en cours de validation avec des outils natifs sans Python. [Mesures de séparation](../benchmarks.md#stem-separation)

## Compiler l’interface

Compilez l’interface OpenCC sur la plateforme correspondante. Le moteur d’inférence est fourni sous forme de bibliothèques SDK compilées.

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

## Code source et licences

Le code propre à OpenCC est sous Apache-2.0. Les applications hôtes, les dépendances et les poids des modèles conservent leurs conditions respectives. [Instructions de compilation](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Mentions des tiers](../../THIRD_PARTY_NOTICES.md) · [Conditions des modèles](../../MODEL-WEIGHTS.md)
