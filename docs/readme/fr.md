# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · **Français** · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**Reconnaissance vocale et traduction de sous-titres en local, accélérées sur le CPU de Windows.**

OpenCC intègre des modèles locaux dans AutoSubs, Subtitle Edit et Buzz. Vous pouvez créer et traduire des sous-titres sur un PC Windows dépourvu de GPU dédié.

OpenCC transcrit les médias et traduit les sous-titres sur votre appareil. Prévisualisez 20 sous-titres par page, accédez à un code temporel et renvoyez ou enregistrez la piste sélectionnée entière depuis n’importe quelle page.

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

Installez d’abord l’application hôte depuis le site de son éditeur. Téléchargez ensuite le programme d’installation d’OpenCC pour ajouter le module. Il contient uniquement des composants OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · Installez d’abord l’application Buzz d’origine, puis configurez la connexion locale OpenCC.

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[Télécharger la version](https://github.com/lindazhang1220-rgb/OpenCC/releases) · Les sommes SHA-256 figurent sur la page de la version.

## Installation et utilisation

1. Fermez l’application hôte, ouvrez le programme d’installation d’OpenCC et suivez les instructions.
2. Sélectionnez un média, lancez le traitement et vérifiez le résultat. Dans Subtitle Edit, renvoyez-le à l’éditeur actif pour l’annuler ou l’enregistrer sous un autre nom. Dans AutoSubs, renvoyez-le à la fenêtre d’origine ou à l’historique.
3. Pour retirer le module, restaurez l’application hôte avec l’outil de maintenance OpenCC sous Windows ou avec le programme d’installation sous macOS. Les sous-titres et le cache des modèles sont conservés.

Dans Buzz 1.4.5, ouvrez OpenCC depuis la barre d’outils et enregistrez le résultat dans l’historique de Buzz. Buzz 1.4.3–1.4.4 utilise une connexion locale. [Buzz](../../integrations/buzz-local/)

## Captures d’écran

![Réglages de reconnaissance et de traduction](../screenshots/opencc-model-selection.png)

![Aperçu des sous-titres](../screenshots/opencc-subtitle-preview.png)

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
