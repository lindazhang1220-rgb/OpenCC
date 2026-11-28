# OpenCC 1.0.0

OpenCC transcrit les médias et traduit les sous-titres sur votre appareil. Prévisualisez 20 sous-titres par page, accédez à un code temporel et renvoyez ou enregistrez la piste sélectionnée entière depuis n’importe quelle page.

[English](../../../RELEASE-v1.0.0.md)

## Téléchargements

Installez d’abord l’application hôte depuis le site de son éditeur. Téléchargez ensuite le programme d’installation d’OpenCC pour ajouter le module. Il contient uniquement des composants OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- SHA-256 · `SHA256SUMS.txt`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.2–1.4.5 · Installez d’abord l’application Buzz d’origine, puis configurez la connexion locale OpenCC.

Le programme d’installation sur Apple Silicon nécessite macOS 15 ou une version ultérieure. Certaines bibliothèques d’inférence téléchargées à la demande nécessitent macOS 26 ou une version ultérieure.

## Installation et utilisation

1. Fermez l’application hôte, ouvrez le programme d’installation d’OpenCC et suivez les instructions.
2. Sélectionnez un média, lancez le traitement et vérifiez le résultat. Dans Subtitle Edit, renvoyez-le à l’éditeur actif pour l’annuler ou l’enregistrer sous un autre nom. Dans AutoSubs, renvoyez-le à la fenêtre d’origine ou à l’historique.
3. Pour retirer le module, restaurez l’application hôte avec l’outil de maintenance OpenCC sous Windows ou avec le programme d’installation sous macOS. Les sous-titres et le cache des modèles sont conservés.

## Modèles et performances

- **Reconnaissance vocale** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Traduction de sous-titres** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 prend en charge le CPU et NVIDIA CUDA. Apple Silicon utilise Metal. Les tableaux précisent les modes disponibles par modèle, le moteur d’inférence d’origine, les entrées, les temps et les commandes de reproduction. [Modèles et mesures](../../benchmarks.md)

## Code source et licences

Le code propre à OpenCC est sous Apache-2.0. Les applications hôtes, les dépendances et les poids des modèles conservent leurs conditions respectives. [Instructions de compilation](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [Mentions des tiers](../../../THIRD_PARTY_NOTICES.md) · [Conditions des modèles](../../../MODEL-WEIGHTS.md)

