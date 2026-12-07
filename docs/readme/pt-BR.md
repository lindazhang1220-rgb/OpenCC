# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · **Português do Brasil** · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

O OpenCC é um aplicativo de desktop que gera legendas com marcações de tempo. Abra-o diretamente ou por um editor ou reprodutor compatível. Depois de baixar os modelos, os arquivos locais são processados no seu dispositivo.

**Conheça o OpenCC em 59 segundos**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html) · [OpenCC 1.2.2 Manual do usuário](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/)

## Aceleração por CPU no Windows

No mesmo Intel Core i7-14700KF, o OpenCC reduziu o RTF da inferência nativa em 47,20% a 70,83% em dez configurações de reconhecimento otimizadas, em relação aos motores originais. Na tradução por CPU, a redução foi de 22,89% para HY-MT2 1.8B e de 21,87% para Index-Translate 2B.

| Modelo | Backend | Motor original | RTF original | RTF do OpenCC | Melhoria do RTF |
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

Com a mesma entrada, um RTF menor indica inferência mais rápida. O carregamento do modelo é medido separadamente. [Benchmarks completos e método de medição](../benchmarks.md)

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

## Novidades

**[1.2.2](../RELEASE-v1.2.2.md)** · **Legendas bilíngues**. Escolha transcrever e traduzir e selecione legendas bilíngues no conteúdo do resultado. O texto original e a tradução usam os mesmos tempos em cada legenda. Envie para a janela escolhida ou salve um novo arquivo SRT.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Legendas bilíngues">

**[1.2.1](../RELEASE-v1.2.1.md)** Separe arquivos locais ou mídias de URLs compatíveis em sete faixas com B400, B62 ou Ensemble. Exporte as faixas selecionadas em WAV ou envie para o StemDeck ou o Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html#stem-separation)

## Downloads

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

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

Selecione a engrenagem no canto superior direito. O cabeçalho mostra OpenCC 1.2.2.

- Escolha o idioma da interface ou siga o aplicativo hospedeiro ou o sistema. O visual acompanha o sistema.
- Escolha Automático, Hugging Face ou ModelScope. Cada pasta de modelos guarda sua própria fonte. Pastas novas começam em Automático.
- Escolha a pasta de modelos e reabra o OpenCC. Os arquivos existentes ficam no local original. Uma pasta vazia pode exigir novos downloads de modelos e ferramentas de mídia.
- Escolha a pasta inicial ao salvar um novo arquivo de legendas. A mudança vale na hora. Você pode restaurar a pasta padrão.

Nas configurações, você pode alterar a pasta de download de áudio e vídeo ou abri-la diretamente.

## Solução de problemas

Se a janela não aparecer, confira a integração e o caminho do arquivo. Para enviar ao Buzz, abra a janela de histórico. Você também pode exportar SRT ou gerar de novo para outra janela.

## Modelos e desempenho

- **Reconhecimento de fala** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Tradução de legendas** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 oferece CPU e NVIDIA CUDA. Apple Silicon usa Metal. As tabelas identificam as rotas disponíveis, os motores de inferência originais, as entradas, os tempos e os comandos para reprodução. [Modelos e resultados](../benchmarks.md)

Os pesos dos modelos podem ser baixados no primeiro uso.

| Modelos e desempenho · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

Execute estes comandos na raiz do repositório para conferir os números publicados sem baixar os modelos.

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### BS-RoFormer treinado internamente para separar sete faixas

Treinamos o B400 para separar em uma única etapa voz principal, vocais de apoio, guitarra, bateria, baixo, piano e outros instrumentos. É o modelo de sete faixas mais compacto e rápido do OpenCC. Os pesos FP32 para Windows ocupam 206,4 MB. A separação atingiu 5,0× o tempo real na CPU do Windows, 7,3× em CUDA e 17,3× em Apple M5 Metal. [Testes de separação](../../README.md#in-house-bs-roformer--seven-stem-separation)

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
