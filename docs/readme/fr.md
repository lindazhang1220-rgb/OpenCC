# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · **Français** · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC est une application de bureau qui crée des sous-titres horodatés. Ouvrez-la directement ou depuis un éditeur ou lecteur compatible. Après le téléchargement des modèles, les fichiers locaux sont traités sur votre appareil.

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

## Accélération sur CPU sous Windows

Sur le même Intel Core i7-14700KF, le RTF de l’inférence native a baissé de 47,20 à 70,83 % pour dix configurations de reconnaissance optimisées par rapport à leurs moteurs d’origine. En traduction sur CPU, la baisse atteint 22,89 % pour HY-MT2 1.8B et 21,87 % pour Index-Translate 2B.

| Modèle | Backend | Moteur d’origine | RTF d’origine | RTF OpenCC | Amélioration du RTF |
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

Pour une entrée identique, un RTF plus faible indique une inférence plus rapide. Le chargement du modèle est mesuré séparément. [Résultats complets et méthode de mesure](../benchmarks.md)

## Téléchargements

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## Installation

### Windows x64

Exécutez le fichier EXE sur Windows x64. Une fois l’installation terminée, ouvrez OpenCC depuis le menu Démarrer ou depuis une application compatible.

### macOS 26 · Apple Silicon

Sur un Mac à puce Apple sous macOS 26, ouvrez le DMG arm64, puis OpenCC Setup. Après l’installation, ouvrez OpenCC dans Applications.

Le programme d’installation détecte les applications installées. Enregistrez votre travail et fermez les applications à la demande. Pour intégrer une autre application plus tard, utilisez Scan for hosts.

**Open Anyway** · Essayez d’ouvrir l’app. Si macOS la bloque, fermez l’alerte avec Terminé. Dans le menu Apple, ouvrez Réglages Système → Confidentialité et sécurité, puis descendez jusqu’à Sécurité. Cliquez sur Ouvrir quand même pour OpenCC Setup ou OpenCC, puis confirmez. Si macOS le demande, saisissez le mot de passe de votre session Mac dans la fenêtre système, puis cliquez sur OK. Si le bouton n’apparaît pas, essayez de rouvrir l’app. [Apple Support](https://support.apple.com/en-us/102445)

## Créer des sous-titres

Sélectionnez un fichier audio ou vidéo ou collez une URL prise en charge. Choisissez la langue parlée, consultez le modèle recommandé et ses étoiles de qualité et de vitesse, puis cliquez sur Generate. La progression nomme la ressource téléchargée. Le traitement local peut ensuite se faire hors ligne.

## Envoyer et enregistrer

Dans l’aperçu, choisissez Receiving window au-dessus de la liste puis Send to host. Si vous êtes parti d’une autre application, sa fenêtre est présélectionnée. Sinon, ouvrez exactement le même fichier, y compris l’original téléchargé depuis l’URL. Save as a new subtitle file crée un SRT que vous pouvez rouvrir. Avec une URL, copiez le chemin du fichier téléchargé affiché sous le média d’entrée et ouvrez ce fichier dans l’application hôte.

![OpenCC 1.1.0 · Aperçu du texte et des temps](../screenshots/opencc-1.1.0-result-preview.png)

## Utiliser OpenCC dans une application

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[Manuel d’utilisation · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## Dépannage

Si la fenêtre est absente, vérifiez l’intégration et le chemin. Pour envoyer le résultat à Buzz, ouvrez sa fenêtre d’historique. Vous pouvez aussi exporter un SRT ou générer un nouveau résultat pour une autre fenêtre.

## Modèles et performances

- **Reconnaissance vocale** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Traduction de sous-titres** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 prend en charge le CPU et NVIDIA CUDA. Apple Silicon utilise Metal. Les tableaux précisent les modes disponibles par modèle, le moteur d’inférence d’origine, les entrées, les temps et les commandes de reproduction. [Modèles et mesures](../benchmarks.md)

Les poids du modèle peuvent être téléchargés à la première utilisation.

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [Français](../releases/v1.0.0/fr.md)

## Code source et licences

Le code propre à OpenCC est sous Apache-2.0. Les applications hôtes, les dépendances et les poids des modèles conservent leurs conditions respectives. [Instructions de compilation](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Mentions des tiers](../../THIRD_PARTY_NOTICES.md) · [Conditions des modèles](../../MODEL-WEIGHTS.md)
