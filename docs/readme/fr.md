# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · **Français** · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC est une application de bureau qui crée des sous-titres horodatés. Ouvrez-la directement ou depuis un éditeur ou lecteur compatible. Après le téléchargement des modèles, les fichiers locaux sont traités sur votre appareil.

**Découvrez OpenCC en 59 secondes**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/fr/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/fr/macos.html) · [OpenCC 1.2.2 Manuel d’utilisation](https://lindazhang1220-rgb.github.io/OpenCC/fr/)

## Accélération sur CPU sous Windows

Sur le même Intel Core i7-14700KF, le RTF de l’inférence native a baissé de 47,20 à 70,83 % pour dix configurations de reconnaissance optimisées par rapport à leurs moteurs d’origine. En traduction sur CPU, la baisse atteint 22,89 % pour HY-MT2 1.8B et 21,87 % pour Index-Translate 2B.

| Modèle | Backend | Moteur d’origine | RTF d’origine | RTF OpenCC | Amélioration du RTF |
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

Pour une entrée identique, un RTF plus faible indique une inférence plus rapide. Le chargement du modèle est mesuré séparément. [Résultats complets et méthode de mesure](../benchmarks.md)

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

## Nouveautés

**[1.2.2](../RELEASE-v1.2.2.md)** · **Sous-titres bilingues**. Choisissez la transcription avec traduction, puis les sous-titres bilingues dans le contenu du résultat. Chaque sous-titre affiche le texte original et sa traduction aux mêmes instants. Sélectionnez la fenêtre de destination ou enregistrez un nouveau fichier SRT.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Sous-titres bilingues">

**[1.2.1](../RELEASE-v1.2.1.md)** Séparez un fichier local ou un média en ligne compatible en sept pistes avec B400, B62 ou Ensemble. Exportez les pistes choisies en WAV ou envoyez-les vers StemDeck ou Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/fr/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/fr/macos.html#stem-separation)

## Téléchargements

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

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

Cliquez sur la roue dentée en haut à droite. L’en-tête affiche OpenCC 1.2.2.

- Choisissez la langue de l’interface ou suivez celle de l’application hôte ou du système. L’apparence suit le système.
- Choisissez Automatique, Hugging Face ou ModelScope. Chaque dossier de modèles conserve sa source. Un nouveau dossier utilise Automatique.
- Choisissez le dossier des modèles puis rouvrez OpenCC. Les fichiers existants restent à leur emplacement. Un dossier vide peut nécessiter de télécharger à nouveau les modèles et outils multimédias.
- Choisissez le dossier initial pour enregistrer un nouveau fichier de sous-titres. Le changement est immédiat. Vous pouvez rétablir le dossier par défaut.

Dans les réglages, vous pouvez choisir ou ouvrir directement le dossier de téléchargement des fichiers audio et vidéo.

## Dépannage

Si la fenêtre est absente, vérifiez l’intégration et le chemin. Pour envoyer le résultat à Buzz, ouvrez sa fenêtre d’historique. Vous pouvez aussi exporter un SRT ou générer un nouveau résultat pour une autre fenêtre.

## Modèles et performances

- **Reconnaissance vocale** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Traduction de sous-titres** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 prend en charge le CPU et NVIDIA CUDA. Apple Silicon utilise Metal. Les tableaux précisent les modes disponibles par modèle, le moteur d’inférence d’origine, les entrées, les temps et les commandes de reproduction. [Modèles et mesures](../benchmarks.md)

Les poids du modèle peuvent être téléchargés à la première utilisation.

| Modèles et performances · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

Depuis la racine du dépôt, ces commandes vérifient les chiffres publiés sans télécharger les modèles.

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### BS-RoFormer entraîné en interne pour séparer sept pistes

Nous avons entraîné B400 pour séparer en un passage voix principale, chœurs, guitare, batterie, basse, piano et autres instruments. C’est le modèle BS-RoFormer à sept pistes le plus léger et le plus rapide d’OpenCC. Ses poids FP32 pour Windows occupent 206,4 Mo. La séparation atteint 5,0× le temps réel sur CPU Windows, 7,3× sur CUDA et 17,3× sur Apple M5 Metal. [Mesures de séparation](../../README.md#in-house-bs-roformer--seven-stem-separation)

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
