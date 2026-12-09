# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · **Español** · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC es una aplicación de escritorio que genera subtítulos con códigos de tiempo. Puedes abrirla directamente o desde un editor o reproductor compatible. Con los modelos instalados, procesa archivos locales en tu equipo.

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/es/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/es/macos.html) · [OpenCC 1.3.0 Manual de usuario](https://lindazhang1220-rgb.github.io/OpenCC/es/)

## Aceleración por CPU en Windows

Velocidad de procesamiento sin conexión como múltiplo del tiempo real. **35,5×** equivale a 35,5 segundos de audio por segundo de inferencia nativa. Windows usa i7-14700KF y RTX 4090. Mac usa Apple M5.

### Reconocimiento de voz

| | Qwen3-ASR 0.6B | Qwen3-ASR 1.7B | Orukeet | Whisper large-v3 | Whisper large-v3-turbo |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **12,6×†** | **9,2×†** | **67,2×†** | **2,3×†** | **8,6×†** |
| Windows CUDA | 47,8×† | 34,9×† | 77,7×† | 21,3×† | 39,4×† |
| Mac Metal | 23,2×† | 11,8×† | 78,9×† | 8,1×† | 23,3×† |

| | Canary 1B v2 | Cohere general | Cohere Arabic | SenseVoice-Small | GigaAM v3 |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **27,4×†** | **20,2×†** | **14,7×†** | **99,2×†** | **90,0×†** |
| Windows CUDA | 27,8×† | 23,1×† | 33,1×† | — | 82,5×† |
| Mac Metal | 36,8×† | 46,6×† | 41,9×† | — | 207,4×† |

| | Fun-ASR-Nano | Parakeet TDT 0.6B v3 | Rumble-2-Flash 0.5B | Fluid Speech Pro | Hojo ASR v1.5 |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **11,4×†** | **56,9×†** | **35,5×** | **28,4×** | **2,4×** |
| Windows CUDA | — | 82,4×† | 139,2× | 322,0× | 42,6× |
| Mac Metal | — | 65,8×† | 64,7× | 220,5× | 6,1× |

### Traducción directa de voz

| | Index-Echo S2TT 2B | Index-Echo S2TT 9B |
| --- | ---: | ---: |
| **Windows CPU** | **3,0×** | **0,82×** |
| Windows CUDA | 39,1× | 12,6× |
| Mac Metal | 6,4× | 2,0× |

### Traducción de subtítulos

| | Index-Translate 2B | Index-Translate 9B | Hy-MT2 1.8B | Hy-MT2 7B | TranslateGemma 4B | TranslateGemma 12B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **6,0×†** | **1,9×†** | **6,6×†** | **1,2×†** | — | — |
| Windows CUDA | 45,6×† | 30,6×† | 46,9×† | 22,9×† | 33,0×† | 21,4×† |
| Mac Metal | 18,7×† | 7,3×† | 19,7×† | 5,3×† | 9,2×† | 4,3×† |

| | Hy-MT3 1.8B | Hy-MT3 7B | PLaMo 3 Translate 0.8B | PLaMo 3 Translate 2B | Index-NativeLong 9B v1.1 |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Windows CPU** | **7,0×** | **1,9×** | **17,7×** | **5,7×** | **1,2×** |
| Windows CUDA | 65,4× | 29,5× | 145,7× | 74,8× | 24,9× |
| Mac Metal | 15,1× | 4,2× | 35,1× | 12,7× | 3,2× |

### Separación de pistas

| | B400 | B62 | BS-Karaoke + BS-SW |
| --- | ---: | ---: | ---: |
| **Windows CPU** | **7,9×** | **2,5×** | **0,94×** |
| Windows CUDA | — | — | — |
| Mac Metal | 8,4× | — | — |

† indica llamadas nativas archivadas de OpenCC 1.0.0. — indica que no hay medición publicada. La traducción usa el intervalo temporal de los subtítulos originales.

[Entradas, método y comparación de motores](../benchmarks.md#offline-throughput)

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

## Descargas

[OpenCC 1.3.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.3.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

## Instalación

Al abrir el instalador de OpenCC, elija el idioma de instalación. Si está disponible, se preselecciona el idioma del sistema.

### Windows x64

Ejecuta el EXE en Windows x64. Tras instalarlo, abre OpenCC desde Inicio o desde una aplicación compatible.

### macOS 26 · Apple Silicon

En un Mac con chip de Apple y macOS 26, abre el DMG arm64 y luego OpenCC Setup. Tras instalarlo, abre OpenCC en Aplicaciones.

**Open Anyway**

Intenta abrir la app. Si macOS la bloquea, cierra el aviso con OK. Abre el menú Apple → Ajustes del Sistema → Privacidad y seguridad y baja hasta Seguridad. Pulsa Abrir igualmente junto a OpenCC Setup u OpenCC y confirma. Cuando macOS te lo pida, introduce la contraseña de inicio de sesión del Mac en el diálogo del sistema y pulsa OK. Si el botón no aparece, vuelve a intentar abrir la app.

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## Crear subtítulos

La precisión y la velocidad se puntúan de 0 a 5. Las puntuaciones se muestran con dos decimales.

Selecciona un archivo de audio o vídeo o pega una URL compatible. Elige el idioma hablado, consulta el modelo recomendado y las puntuaciones de precisión y velocidad, y pulsa Generate. La descarga muestra el recurso. Con los recursos instalados, los archivos locales funcionan sin conexión.

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## Enviar y guardar

En la vista previa, elige Receiving window encima de la lista y pulsa Send to host. Si abriste OpenCC desde otra aplicación, se preselecciona su ventana. De lo contrario, abre exactamente el mismo archivo, incluida la copia descargada de la URL. Usa Save as a new subtitle file para guardar un SRT aparte y abrirlo después. Si usas una URL, copia la ruta del archivo descargado que aparece en el apartado de entrada y abre ese archivo en la aplicación receptora.

![OpenCC · Vista previa con marcas de tiempo](../screenshots/opencc-1.1.0-result-preview.png)

**Descubre OpenCC 1.3.0 en 61 segundos**

https://github.com/user-attachments/assets/afc64fe5-b6f6-4347-902c-ea874c6eadae

## Novedades

**[1.3.0](../RELEASE-v1.3.0.md)** · **Traducción directa de voz**

Abre un archivo o una URL compatible. Elige Transcribir y traducir, selecciona chino como idioma de origen e Index-Echo S2TT 2B o 9B como modelo de transcripción. Elige inglés, japonés o español como destino. Echo realiza ambas tareas y oculta el selector de modelo de traducción.

Selecciona subtítulos bilingües e inicia el proceso. Revisa cada par y guarda un SRT o envíalo a la aplicación de destino. Ambas líneas comparten los mismos tiempos.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/es/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/es/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **Subtítulos bilingües**. Elige transcribir y traducir y selecciona subtítulos bilingües en el contenido del resultado. El original y la traducción comparten los tiempos de cada subtítulo. Envía el resultado a la ventana elegida o guarda un archivo SRT nuevo.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Subtítulos bilingües">

**[1.2.1](../RELEASE-v1.2.1.md)** Separa archivos locales o medios de URL compatibles en siete pistas con B400, B62 o Ensemble. Exporta las pistas elegidas en WAV o envíalas a StemDeck o Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/es/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/es/macos.html#stem-separation)

## Usar OpenCC en otra aplicación

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/es/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/es/macos.html#autosubs)

Carga el medio y pulsa OpenCC en la barra superior. Envía a la ventana de origen, guarda y vuelve a abrir el resultado desde el historial.

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/es/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/es/macos.html#subtitle-edit)

Abre el vídeo y usa el comando OpenCC del menú superior. Envía al documento original, revisa las líneas y guarda y abre el SRT.

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/es/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/es/macos.html#buzz)

Pulsa OpenCC en la barra y selecciona el archivo si hace falta. Envía y confirma el guardado en el historial de Buzz. Haz doble clic en el resultado y, si lo necesitas, exporta un SRT.

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/es/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/es/macos.html#aegisub)

Abre el vídeo con Video → Open Video. Usa el menú OpenCC y envía al documento actual. Guarda y vuelve a abrir el ASS.

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/es/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/es/macos.html#vlc)

Usa el menú OpenCC. Envía a VLC y reproduce un fragmento con diálogo. Al volver a abrirlo, carga el SRT guardado desde el menú de subtítulos si hace falta.

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/es/windows.html#potplayer)

Haz clic derecho en el vídeo y elige Subtitles → Subtitle Searching → Search Subtitles on OpenCC. Envía, comprueba el texto en pantalla y vuelve a abrir el vídeo con el SRT guardado.

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/es/macos.html#iina)

Usa el menú OpenCC. Envía a IINA y comprueba la imagen. Vuelve a abrir el vídeo para recuperar la pista o exporta un SRT separado.

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/es/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/es/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/es/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/es/macos.html#stem-separation)

## Ajustes de OpenCC

Pulsa el engranaje en la parte superior derecha. En el encabezado verás OpenCC 1.3.0.

- Elige el idioma de la interfaz o sigue el de la aplicación anfitriona o el sistema. La apariencia sigue al sistema.
- Elige Automático, Hugging Face o ModelScope. Cada carpeta de modelos guarda su propia fuente. Las carpetas nuevas comienzan en Automático.
- Elige la carpeta de modelos y vuelve a abrir OpenCC. Los archivos existentes se quedan en su sitio. Una carpeta vacía puede requerir descargar de nuevo los modelos y las herramientas multimedia.
- Elige la carpeta inicial al guardar un archivo de subtítulos nuevo. Se aplica de inmediato. Usa la opción predeterminada para restablecerla.

En Ajustes puedes cambiar la carpeta de descarga de audio y vídeo o abrirla directamente.

## Solución de problemas

Si falta una ventana, comprueba la integración y la ruta. Para enviar a Buzz, abre su ventana de historial. También puedes exportar el SRT o generar un resultado nuevo para otro destino.

## Modelos y rendimiento

- **Reconocimiento de voz** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **Traducción de subtítulos** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64 admite CPU y NVIDIA CUDA. Apple Silicon utiliza Metal. Las tablas indican la ruta por modelo, el motor de inferencia original, las entradas, los tiempos y los comandos de reproducción. [Modelos y mediciones](../benchmarks.md)

Los pesos del modelo se pueden descargar cuando se utiliza por primera vez.

| Modelos y rendimiento · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[Resultados completos y método de medición](../benchmarks.md)

### BS-RoFormer propio para separar siete pistas

Entrenamos B400 para separar en un solo paso voz principal, coros, guitarra, batería, bajo, piano y otros instrumentos. Estamos verificando las mediciones de versiones anteriores con herramientas nativas sin Python. [Pruebas de separación](../benchmarks.md#stem-separation)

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/)

## Código y licencias

El código propio de OpenCC usa Apache-2.0. Las aplicaciones anfitrionas, las dependencias y los pesos de los modelos conservan sus condiciones respectivas. [Instrucciones de compilación](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Avisos de terceros](../../THIRD_PARTY_NOTICES.md) · [Condiciones de los modelos](../../MODEL-WEIGHTS.md)
