# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · **Español** · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
Elige OpenCC para archivos y OpenCC Live para subtítulos en directo, dictado y reuniones. Termina la tarea y vuelve al inicio para cambiar.

- **[OpenCC · Procesamiento sin conexión](#opencc-offline)** — Crea y traduce subtítulos con códigos de tiempo o separa siete pistas de archivos y URL compatibles.
- **[OpenCC Live](#opencc-live)** — Audio y vídeo · Dictado en el cursor · Transcripción de reuniones

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/es/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/es/macos.html) · [OpenCC 1.3.0 Manual de usuario](https://lindazhang1220-rgb.github.io/OpenCC/es/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="Ver el video de presentación de OpenCC" width="480">
</a>

[Ver el video de presentación de OpenCC](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · Procesamiento sin conexión

Crea y traduce subtítulos con códigos de tiempo o separa siete pistas de archivos y URL compatibles.


Velocidad de procesamiento sin conexión como múltiplo del tiempo real. **35,5×** equivale a 35,5 segundos de audio por segundo de inferencia nativa. Windows usa i7-14700KF y RTX 4090. Mac usa Apple M5.

### Reconocimiento de voz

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

### Traducción directa de voz

| Modelo | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3,0×** | 39,1× | 6,4× |
| Index-Echo S2TT 9B | **0,82×** | 12,6× | 2,0× |

### Traducción de subtítulos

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

### Separación de pistas

| Modelo | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7,8×** | 25,1× | 16,0× |
| B62 | **2,4×** | 19,6× | 3,3× |
| BS-Karaoke + BS-SW | **0,92×** | 10,4× | 2,1× |

— indica que no hay medición publicada. La traducción usa el intervalo temporal de los subtítulos originales.

[Entradas, método y comparación de motores](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · Subtítulos en directo, dictado y reuniones

Elige el idioma y el dispositivo. Puedes cambiar el modelo recomendado. Al iniciar se descargan los archivos necesarios. Cada espacio tiene su propia configuración de descarga.

- **Audio y vídeo** — Elige la aplicación antes o durante la reproducción y activa los subtítulos. El audio del sistema incluye otras aplicaciones y avisos. De forma predeterminada, al parar se cierra la ventana sin guardar audio ni subtítulos.
- **Dictado en el cursor** — Configura el micrófono y el atajo. Coloca el cursor en un campo, mantén pulsado el atajo mientras hablas y suéltalo para insertar el texto final una sola vez. En modo alterno, vuelve a pulsar para terminar. Esc cancela la entrada.
- **Transcripción de reuniones** — Elige la aplicación de reunión y tu micrófono para incluir ambas partes sin duplicar fuentes. Pide permiso antes de empezar. Detén la sesión y pulsa Guardar para obtener MP3 y SRT. Para vídeos, activa la grabación antes de empezar.

Permite el uso del micrófono. En macOS, permite también capturar el audio del sistema y usar Accesibilidad para insertar texto.

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/es/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/es/macos.html#live) · [Datos y método](../live-performance.md)

### Subtítulos en pantalla

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — El retraso no aumentó de forma sostenida en los últimos cinco minutos.

Retardo de los finales de frase coincidentes a velocidad normal (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### Primer texto / Texto final / Velocidad de cálculo

Mediana del tiempo del motor en segundos desde el inicio del habla hasta el primer texto y desde el final hasta el texto definitivo. La velocidad es la duración del audio dividida por el tiempo de cálculo.

| Modelo | Muestra | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* Al menos la mitad de los segmentos coincidentes ya estaban confirmados al terminar.

### Comparación con el mismo modelo

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | Velocidad de cálculo | CER |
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

## Descargas

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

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

## Novedades

**[2.0.0](../RELEASE-v2.0.0.md)** · Elige OpenCC para archivos y OpenCC Live para subtítulos en directo, dictado y reuniones. Termina la tarea y vuelve al inicio para cambiar.

**[1.3.1](../RELEASE-v1.3.1.md)** · Si Studio está vacío, elige StemDeck · New song en OpenCC y pulsa Send to host. StemDeck guarda y abre una canción nueva con las pistas recibidas.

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

Pulsa el engranaje en la parte superior derecha. En el encabezado verás OpenCC 2.0.0.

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
