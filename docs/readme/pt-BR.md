# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · **Português do Brasil** · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

O OpenCC é um aplicativo de desktop que gera legendas com marcações de tempo. Abra-o diretamente ou por um editor ou reprodutor compatível. Depois de baixar os modelos, os arquivos locais são processados no seu dispositivo.

**Conheça o OpenCC 1.3.0 em 61 segundos**

<table>
<tr><th>Português do Brasil</th><th>English</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/7c94f30e-498e-4d1b-af88-5e09321a812b

</td><td width="230">

https://github.com/user-attachments/assets/d2b990b9-9026-4f9d-8484-45a01640471d

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html) · [OpenCC 1.3.0 Manual do usuário](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/)

## Aceleração por CPU no Windows

**Hojo ASR v1.5 · Intel Core i7-14700KF · CPU** · CrispASR (v1.5) 48.08 s → OpenCC 17.60 s · **2.73×** · [RTF −63.40%](../benchmarks.md#hojo-asr-v15)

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

**[1.3.0](../RELEASE-v1.3.0.md)** · **Tradução direta de fala**

Abra um arquivo ou uma URL compatível. Escolha Transcrever e traduzir, defina chinês como idioma de origem e selecione Index-Echo S2TT 2B ou 9B como modelo de transcrição. Escolha inglês, japonês ou espanhol. O Echo faz as duas tarefas e oculta o seletor de modelo de tradução.

Selecione legendas bilíngues e inicie o processamento. Confira os pares e salve um SRT ou envie o resultado ao aplicativo de destino. As duas linhas têm os mesmos tempos.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **Legendas bilíngues**. Escolha transcrever e traduzir e selecione legendas bilíngues no conteúdo do resultado. O texto original e a tradução usam os mesmos tempos em cada legenda. Envie para a janela escolhida ou salve um novo arquivo SRT.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Legendas bilíngues">

**[1.2.1](../RELEASE-v1.2.1.md)** Separe arquivos locais ou mídias de URLs compatíveis em sete faixas com B400, B62 ou Ensemble. Exporte as faixas selecionadas em WAV ou envie para o StemDeck ou o Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/pt-BR/macos.html#stem-separation)

## Downloads

[OpenCC 1.3.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.3.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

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

Selecione a engrenagem no canto superior direito. O cabeçalho mostra OpenCC 1.3.0.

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
