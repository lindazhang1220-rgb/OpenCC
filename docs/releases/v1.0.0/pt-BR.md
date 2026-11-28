# OpenCC 1.0.0

O OpenCC transcreve mídia e traduz legendas no seu dispositivo. Visualize 20 legendas por página, vá até um código de tempo e envie ou salve toda a faixa selecionada a partir de qualquer página.

[English](../../../RELEASE-v1.0.0.md)

## Downloads

Instale primeiro o aplicativo hospedeiro a partir da fonte oficial. Em seguida, baixe o instalador do OpenCC para adicionar o plugin. O instalador contém apenas componentes do OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- SHA-256 · `SHA256SUMS.txt`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.2–1.4.5 · Instale primeiro o aplicativo original do Buzz e depois configure a conexão local do OpenCC.

O instalador para Apple Silicon exige macOS 15 ou posterior. Algumas bibliotecas de inferência baixadas sob demanda exigem macOS 26 ou posterior.

## Instalação e uso

1. Feche o aplicativo, abra o instalador do OpenCC e siga as instruções.
2. Selecione a mídia, execute o processamento e confira a prévia. No Subtitle Edit, envie o resultado ao editor atual para poder desfazer ou salvar com outro nome. No AutoSubs, envie para a janela original ou para o histórico.
3. Para remover o complemento, restaure o aplicativo hospedeiro pela manutenção do OpenCC no Windows ou pelo instalador no macOS. As legendas e o cache de modelos são preservados.

## Modelos e desempenho

- **Reconhecimento de fala** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Tradução de legendas** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 oferece CPU e NVIDIA CUDA. Apple Silicon usa Metal. As tabelas identificam as rotas disponíveis, os motores de inferência originais, as entradas, os tempos e os comandos para reprodução. [Modelos e resultados](../../benchmarks.md)

## Código-fonte e licenças

O código próprio do OpenCC usa Apache-2.0. Aplicativos hospedeiros, dependências e pesos dos modelos mantêm seus próprios termos. [Instruções de compilação](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [Avisos de terceiros](../../../THIRD_PARTY_NOTICES.md) · [Termos dos modelos](../../../MODEL-WEIGHTS.md)

