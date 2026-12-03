# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · **Español** · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC es una aplicación de escritorio que genera subtítulos con códigos de tiempo. Puedes abrirla directamente o desde un editor o reproductor compatible. Con los modelos instalados, procesa archivos locales en tu equipo.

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

## Aceleración por CPU en Windows

En el mismo Intel Core i7-14700KF, OpenCC redujo el RTF de inferencia nativa entre un 47,20 % y un 70,83 % en diez configuraciones de reconocimiento optimizadas frente a sus motores originales. En traducción por CPU, el RTF bajó un 22,89 % con HY-MT2 1.8B y un 21,87 % con Index-Translate 2B.

| Modelo | Backend | Motor original | RTF original | RTF de OpenCC | Mejora de RTF |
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

Para una misma entrada, un RTF menor significa una inferencia más rápida. La carga del modelo se mide por separado. [Resultados completos y método de medición](../benchmarks.md)

## Descargas

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## Instalación

### Windows x64

Ejecuta el EXE en Windows x64. Tras instalarlo, abre OpenCC desde Inicio o desde una aplicación compatible.

### macOS 26 · Apple Silicon

En un Mac con chip de Apple y macOS 26, abre el DMG arm64 y luego OpenCC Setup. Tras instalarlo, abre OpenCC en Aplicaciones.

El instalador detecta las aplicaciones instaladas. Guarda tu trabajo y cierra las aplicaciones cuando te lo pida. Si instalas una nueva más tarde, usa Scan for hosts.

**Open Anyway** · Intenta abrir la app. Si macOS la bloquea, cierra el aviso con OK. Abre el menú Apple → Ajustes del Sistema → Privacidad y seguridad y baja hasta Seguridad. Pulsa Abrir igualmente junto a OpenCC Setup u OpenCC y confirma. Cuando macOS te lo pida, introduce la contraseña de inicio de sesión del Mac en el diálogo del sistema y pulsa OK. Si el botón no aparece, vuelve a intentar abrir la app. [Apple Support](https://support.apple.com/en-us/102445)

## Crear subtítulos

Selecciona un archivo de audio o vídeo o pega una URL compatible. Elige el idioma hablado, consulta el modelo recomendado y las estrellas de calidad y velocidad, y pulsa Generate. La descarga muestra el recurso. Con los recursos instalados, los archivos locales funcionan sin conexión.

## Enviar y guardar

En la vista previa, elige Receiving window encima de la lista y pulsa Send to host. Si abriste OpenCC desde otra aplicación, se preselecciona su ventana. De lo contrario, abre exactamente el mismo archivo, incluida la copia descargada de la URL. Usa Save as a new subtitle file para guardar un SRT aparte y abrirlo después. Si usas una URL, copia la ruta del archivo descargado que aparece en el apartado de entrada y abre ese archivo en la aplicación receptora.

![OpenCC 1.1.0 · Vista previa con marcas de tiempo](../screenshots/opencc-1.1.0-result-preview.png)

## Usar OpenCC en otra aplicación

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[Manual de usuario · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## Solución de problemas

Si falta una ventana, comprueba la integración y la ruta. Para enviar a Buzz, abre su ventana de historial. También puedes exportar el SRT o generar un resultado nuevo para otro destino.

## Modelos y rendimiento

- **Reconocimiento de voz** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Traducción de subtítulos** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 admite CPU y NVIDIA CUDA. Apple Silicon utiliza Metal. Las tablas indican la ruta por modelo, el motor de inferencia original, las entradas, los tiempos y los comandos de reproducción. [Modelos y mediciones](../benchmarks.md)

Los pesos del modelo se pueden descargar cuando se utiliza por primera vez.

## Compilar la interfaz

Compila la interfaz de OpenCC en la plataforma correspondiente. El motor de inferencia se distribuye como bibliotecas SDK compiladas.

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [Español](../releases/v1.0.0/es.md)

## Código y licencias

El código propio de OpenCC usa Apache-2.0. Las aplicaciones anfitrionas, las dependencias y los pesos de los modelos conservan sus condiciones respectivas. [Instrucciones de compilación](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Avisos de terceros](../../THIRD_PARTY_NOTICES.md) · [Condiciones de los modelos](../../MODEL-WEIGHTS.md)
