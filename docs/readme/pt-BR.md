# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · **Português do Brasil** · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
Escolha OpenCC para arquivos e OpenCC Live para legendas ao vivo, ditado e reuniões. Encerre a tarefa e volte ao início para trocar.

- **[OpenCC · Processamento offline](#opencc-offline)** — Gere e traduza legendas com marcação de tempo ou separe sete faixas a partir de arquivos e URLs compatíveis.
- **[OpenCC Live](#opencc-live)** — Áudio e vídeo · Ditado no cursor · Transcrição de reuniões

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html) · [OpenCC 1.3.0 Manual do usuário](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="Assista ao vídeo de apresentação do OpenCC" width="480">
</a>

[Assista ao vídeo de apresentação do OpenCC](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · Processamento offline

Gere e traduza legendas com marcação de tempo ou separe sete faixas a partir de arquivos e URLs compatíveis.


Velocidade offline em relação ao tempo real. **35,5×** corresponde a 35,5 segundos de áudio por segundo de inferência nativa. No Windows, i7-14700KF e RTX 4090. No Mac, Apple M5.

### Reconhecimento de fala

| Modelo | **Windows CPU** | Windows CUDA | Mac Metal |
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

### Tradução direta de fala

| Modelo | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3,0×** | 39,1× | 6,4× |
| Index-Echo S2TT 9B | **0,82×** | 12,6× | 2,0× |

### Tradução de legendas

| Modelo | **Windows CPU** | Windows CUDA | Mac Metal |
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

### Separação de faixas

| Modelo | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7,8×** | 25,1× | 16,0× |
| B62 | **2,4×** | 19,6× | 3,3× |
| BS-Karaoke + BS-SW | **0,92×** | 10,4× | 2,1× |

— indica que não há medição publicada. A tradução usa o intervalo das legendas de origem.

[Entradas, método e comparações de motores](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · Legendas ao vivo, ditado e reuniões

Selecione o idioma e o dispositivo. Você pode trocar o modelo sugerido. Os arquivos necessários são baixados ao iniciar. Escolha a fonte de download nas configurações de cada área.

- **Áudio e vídeo** — Escolha o aplicativo mesmo antes da reprodução e ative as legendas. O áudio do sistema inclui outros aplicativos e notificações. Por padrão, ao parar, a janela fecha sem salvar áudio nem legendas.
- **Ditado no cursor** — Configure o microfone e o atalho. Posicione o cursor no campo, mantenha o atalho pressionado enquanto fala e solte para inserir o texto final uma única vez. No modo alternado, pressione de novo para terminar. Esc cancela a inserção.
- **Transcrição de reuniões** — Selecione o aplicativo da reunião e o microfone para incluir os dois lados, sem duplicar fontes. Obtenha consentimento e inicie. Pare e clique em Salvar para gerar MP3 e SRT. Para vídeos, ative a gravação antes de iniciar.

Autorize o microfone. No macOS, permita também a captura do áudio do sistema e o acesso à Acessibilidade para inserir texto.

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html#live) · [Dados e método](../live-performance.md)

### Legendas na tela

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — Sem aumento contínuo do atraso nos últimos cinco minutos.

Atraso na exibição dos finais de frase correspondentes em velocidade normal (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### Primeiro texto / Texto final / Velocidade de cálculo

A mediana da resposta do mecanismo, em segundos, conta do início da fala para o primeiro texto e do fim para o texto final. A velocidade divide a duração do áudio pelo tempo de cálculo.

| Modelo | Amostra | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* Pelo menos metade dos trechos correspondentes já estava confirmada ao fim da fala.

### Comparação com o mesmo modelo

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | Velocidade de cálculo | CER |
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

## Downloads

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

## Instalação

Ao abrir o instalador do OpenCC, escolha o idioma da instalação. O idioma do sistema já vem selecionado quando disponível.

### Windows x64

Execute o EXE no Windows x64. Após instalar, abra o OpenCC pelo menu Iniciar ou por um aplicativo compatível.

### macOS 26 · Apple Silicon

Em um Mac com chip da Apple e macOS 26, abra o DMG arm64 e depois o OpenCC Setup. Após instalar, abra o OpenCC em Aplicativos.

**Open Anyway**

Tente abrir o app. Se o macOS bloquear, feche o alerta com Concluído. Abra menu Apple → Ajustes do Sistema → Privacidade e Segurança e role até Segurança. Clique em Abrir Mesmo Assim junto a OpenCC Setup ou OpenCC e confirme. Quando solicitado, digite a senha de início de sessão do Mac na janela do macOS e clique em OK. Se o botão não aparecer, tente abrir o app novamente.

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## Criar legendas

A precisão e a velocidade recebem notas de 0 a 5, exibidas com duas casas decimais.

Escolha um arquivo ou cole uma URL compatível. Confira o idioma falado, o modelo recomendado e as notas de precisão e velocidade. Clique em Generate. O progresso identifica o recurso baixado. Arquivos locais funcionam offline depois que os recursos forem instalados.

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## Enviar e salvar

Na prévia, selecione Receiving window acima da lista e clique em Send to host. A janela de origem vem selecionada. Ao abrir OpenCC diretamente, o destino precisa ter aberto o mesmo arquivo, incluindo o caminho do download da URL. Use Save as a new subtitle file para salvar o SRT e abrir depois. Ao usar uma URL, copie o caminho do arquivo baixado mostrado na seção de mídia de entrada e abra esse arquivo no aplicativo de destino.

![OpenCC · Prévia de texto e horários](../screenshots/opencc-1.1.0-result-preview.png)

## Novidades

**[2.0.0](../RELEASE-v2.0.0.md)** · Escolha OpenCC para arquivos e OpenCC Live para legendas ao vivo, ditado e reuniões. Encerre a tarefa e volte ao início para trocar.

**[1.3.1](../RELEASE-v1.3.1.md)** · Se o Studio estiver vazio, selecione StemDeck · New song no OpenCC e clique em Send to host. O StemDeck salva e abre uma nova música com as faixas recebidas.

**[1.3.0](../RELEASE-v1.3.0.md)** · **Tradução direta de fala**

Abra um arquivo ou uma URL compatível. Escolha Transcrever e traduzir, defina chinês como idioma de origem e selecione Index-Echo S2TT 2B ou 9B como modelo de transcrição. Escolha inglês, japonês ou espanhol. O Echo faz as duas tarefas e oculta o seletor de modelo de tradução.

Selecione legendas bilíngues e inicie o processamento. Confira os pares e salve um SRT ou envie o resultado ao aplicativo de destino. As duas linhas têm os mesmos tempos.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **Legendas bilíngues**. Escolha transcrever e traduzir e selecione legendas bilíngues no conteúdo do resultado. O texto original e a tradução usam os mesmos tempos em cada legenda. Envie para a janela escolhida ou salve um novo arquivo SRT.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Legendas bilíngues">

**[1.2.1](../RELEASE-v1.2.1.md)** Separe arquivos locais ou mídias de URLs compatíveis em sete faixas com B400, B62 ou Ensemble. Exporte as faixas selecionadas em WAV ou envie para o StemDeck ou o Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html#stem-separation)

## Usar OpenCC em outro aplicativo

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html#autosubs)

Abra a mídia e clique em OpenCC na barra superior. Envie para a janela original, confirme e reabra a entrada no histórico.

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html#subtitle-edit)

Abra o vídeo e selecione o comando OpenCC no menu superior. Envie ao documento original, confira as linhas e salve e reabra o SRT.

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html#buzz)

Clique em OpenCC na barra e escolha o arquivo se necessário. Envie e salve no histórico do Buzz. Abra a entrada com dois cliques ou exporte SRT.

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html#aegisub)

Abra o vídeo por Video → Open Video e use o menu OpenCC. Envie ao documento atual, salve e reabra o ASS.

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html#vlc)

Use o menu OpenCC. Envie e reproduza um trecho para conferir. Se necessário, ao reabrir, carregue o SRT salvo pelo menu de legendas.

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html#potplayer)

Clique com o botão direito e escolha Subtitles → Subtitle Searching → Search Subtitles on OpenCC. Envie, veja a legenda na tela e reabra o vídeo com o SRT salvo.

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html#iina)

Use o menu OpenCC e confira a legenda durante a reprodução. Reabra o mesmo vídeo para restaurar a faixa ou exporte um SRT separado.

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html#stem-separation)

## Configurações do OpenCC

Selecione a engrenagem no canto superior direito. O cabeçalho mostra OpenCC 2.0.0.

- Escolha o idioma da interface ou siga o aplicativo hospedeiro ou o sistema. O visual acompanha o sistema.
- Escolha Automático, Hugging Face ou ModelScope. Cada pasta de modelos guarda sua própria fonte. Pastas novas começam em Automático.
- Escolha a pasta de modelos e reabra o OpenCC. Os arquivos existentes ficam no local original. Uma pasta vazia pode exigir novos downloads de modelos e ferramentas de mídia.
- Escolha a pasta inicial ao salvar um novo arquivo de legendas. A mudança vale na hora. Você pode restaurar a pasta padrão.

Nas configurações, você pode alterar a pasta de download de áudio e vídeo ou abri-la diretamente.

## Solução de problemas

Se a janela não aparecer, confira a integração e o caminho do arquivo. Para enviar ao Buzz, abra a janela de histórico. Você também pode exportar SRT ou gerar de novo para outra janela.

## Modelos e desempenho

- **Reconhecimento de fala** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **Tradução de legendas** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64 oferece CPU e NVIDIA CUDA. Apple Silicon usa Metal. As tabelas identificam as rotas disponíveis, os motores de inferência originais, as entradas, os tempos e os comandos para reprodução. [Modelos e resultados](../benchmarks.md)

Os pesos dos modelos podem ser baixados no primeiro uso.

| Modelos e desempenho · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[Benchmarks completos e método de medição](../benchmarks.md)

### BS-RoFormer treinado internamente para separar sete faixas

Treinamos o B400 para separar em uma única etapa voz principal, vocais de apoio, guitarra, bateria, baixo, piano e outros instrumentos. Estamos verificando as medições de versões anteriores com ferramentas nativas sem Python. [Testes de separação](../benchmarks.md#stem-separation)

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/)

## Código-fonte e licenças

O código próprio do OpenCC usa Apache-2.0. Aplicativos hospedeiros, dependências e pesos dos modelos mantêm seus próprios termos. [Instruções de compilação](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Avisos de terceiros](../../THIRD_PARTY_NOTICES.md) · [Termos dos modelos](../../MODEL-WEIGHTS.md)
