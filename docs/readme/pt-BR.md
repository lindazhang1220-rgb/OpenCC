# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · **Português do Brasil** · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**Reconhecimento de fala e tradução de legendas locais com aceleração na CPU do Windows.**

O OpenCC integra modelos locais ao AutoSubs, Subtitle Edit e Buzz. Você pode gerar e traduzir legendas em um PC com Windows sem GPU dedicada.

O OpenCC transcreve mídia e traduz legendas no seu dispositivo. Visualize 20 legendas por página, vá até um código de tempo e envie ou salve toda a faixa selecionada a partir de qualquer página.

## Aceleração por CPU no Windows

No mesmo Intel Core i7-14700KF, o OpenCC reduziu o RTF da inferência nativa em 47,20% a 70,83% em dez configurações de reconhecimento otimizadas, em relação aos motores originais. Na tradução por CPU, a redução foi de 22,89% para HY-MT2 1.8B e de 21,87% para Index-Translate 2B.

| Modelo | Backend | Motor original | RTF original | RTF do OpenCC | Melhoria do RTF |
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

Com a mesma entrada, um RTF menor indica inferência mais rápida. O carregamento do modelo é medido separadamente. [Benchmarks completos e método de medição](../benchmarks.md)

## Downloads

Instale primeiro o aplicativo hospedeiro a partir da fonte oficial. Em seguida, baixe o instalador do OpenCC para adicionar o plugin. O instalador contém apenas componentes do OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · Instale primeiro o aplicativo original do Buzz e depois configure a conexão local do OpenCC.

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[Downloads da versão](https://github.com/lindazhang1220-rgb/OpenCC/releases) · Os valores SHA-256 dos instaladores estão na página da versão.

## Instalação e uso

1. Feche o aplicativo, abra o instalador do OpenCC e siga as instruções.
2. Selecione a mídia, execute o processamento e confira a prévia. No Subtitle Edit, envie o resultado ao editor atual para poder desfazer ou salvar com outro nome. No AutoSubs, envie para a janela original ou para o histórico.
3. Para remover o complemento, restaure o aplicativo hospedeiro pela manutenção do OpenCC no Windows ou pelo instalador no macOS. As legendas e o cache de modelos são preservados.

No Buzz 1.4.5, abra o OpenCC pela barra de ferramentas e salve o resultado no histórico do Buzz. O Buzz 1.4.3–1.4.4 usa uma conexão local. [Buzz](../../integrations/buzz-local/)

## Capturas de tela

![Configurações de reconhecimento e tradução](../screenshots/opencc-model-selection.png)

![Prévia das legendas](../screenshots/opencc-subtitle-preview.png)

## Modelos e desempenho

- **Reconhecimento de fala** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Tradução de legendas** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 oferece CPU e NVIDIA CUDA. Apple Silicon usa Metal. As tabelas identificam as rotas disponíveis, os motores de inferência originais, as entradas, os tempos e os comandos para reprodução. [Modelos e resultados](../benchmarks.md)

Os pesos dos modelos podem ser baixados no primeiro uso.

## Compilar a interface

Compile a interface do OpenCC na plataforma correspondente. O motor de inferência é fornecido como bibliotecas SDK compiladas.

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [Português do Brasil](../releases/v1.0.0/pt-BR.md)

## Código-fonte e licenças

O código próprio do OpenCC usa Apache-2.0. Aplicativos hospedeiros, dependências e pesos dos modelos mantêm seus próprios termos. [Instruções de compilação](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Avisos de terceiros](../../THIRD_PARTY_NOTICES.md) · [Termos dos modelos](../../MODEL-WEIGHTS.md)
