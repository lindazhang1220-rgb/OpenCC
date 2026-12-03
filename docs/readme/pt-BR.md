# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · **Português do Brasil** · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

O OpenCC é um aplicativo de desktop que gera legendas com marcações de tempo. Abra-o diretamente ou por um editor ou reprodutor compatível. Depois de baixar os modelos, os arquivos locais são processados no seu dispositivo.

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

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## Instalação

### Windows x64

Execute o EXE no Windows x64. Após instalar, abra o OpenCC pelo menu Iniciar ou por um aplicativo compatível.

### macOS 26 · Apple Silicon

Em um Mac com chip da Apple e macOS 26, abra o DMG arm64 e depois o OpenCC Setup. Após instalar, abra o OpenCC em Aplicativos.

O instalador detecta os aplicativos instalados. Salve seu trabalho e feche os aplicativos quando solicitado. Para conectar um aplicativo instalado depois, use Scan for hosts.

**Open Anyway** · Tente abrir o app. Se o macOS bloquear, feche o alerta com Concluído. Abra menu Apple → Ajustes do Sistema → Privacidade e Segurança e role até Segurança. Clique em Abrir Mesmo Assim junto a OpenCC Setup ou OpenCC e confirme. Quando solicitado, digite a senha de início de sessão do Mac na janela do macOS e clique em OK. Se o botão não aparecer, tente abrir o app novamente. [Apple Support](https://support.apple.com/en-us/102445)

## Criar legendas

Escolha um arquivo ou cole uma URL compatível. Confira o idioma falado, o modelo recomendado e as estrelas de qualidade e velocidade. Clique em Generate. O progresso identifica o recurso baixado. Arquivos locais funcionam offline depois que os recursos forem instalados.

## Enviar e salvar

Na prévia, selecione Receiving window acima da lista e clique em Send to host. A janela de origem vem selecionada. Ao abrir OpenCC diretamente, o destino precisa ter aberto o mesmo arquivo, incluindo o caminho do download da URL. Use Save as a new subtitle file para salvar o SRT e abrir depois. Ao usar uma URL, copie o caminho do arquivo baixado mostrado na seção de mídia de entrada e abra esse arquivo no aplicativo de destino.

![OpenCC 1.1.0 · Prévia de texto e horários](../screenshots/opencc-1.1.0-result-preview.png)

## Usar OpenCC em outro aplicativo

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[Manual do usuário · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## Solução de problemas

Se a janela não aparecer, confira a integração e o caminho do arquivo. Para enviar ao Buzz, abra a janela de histórico. Você também pode exportar SRT ou gerar de novo para outra janela.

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
