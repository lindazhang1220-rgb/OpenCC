# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · **Español** · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**Reconocimiento de voz y traducción de subtítulos en local, acelerados en la CPU de Windows.**

OpenCC integra modelos locales en AutoSubs, Subtitle Edit y Buzz. Puedes generar y traducir subtítulos en un PC con Windows sin una GPU dedicada.

OpenCC transcribe archivos multimedia y traduce subtítulos en tu dispositivo. Previsualiza 20 subtítulos por página, salta a un código de tiempo y envía o guarda la pista seleccionada completa desde cualquier página.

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

Instala primero la aplicación anfitriona desde su editor. Luego descarga el instalador de OpenCC para añadir el complemento. Solo incluye componentes de OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · Instala primero la aplicación original de Buzz y luego configura la conexión local de OpenCC.

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[Descargas de la versión](https://github.com/lindazhang1220-rgb/OpenCC/releases) · Los SHA-256 de los instaladores figuran en la página de la versión.

## Instalación y uso

1. Cierra la aplicación anfitriona, abre el instalador de OpenCC y sigue las instrucciones.
2. Selecciona el contenido, ejecuta la tarea y revisa el resultado. En Subtitle Edit, envíalo al editor activo, donde puedes deshacer la operación o guardar una copia. En AutoSubs, devuélvelo a la ventana original o al historial.
3. Para quitar el complemento, restaura la aplicación anfitriona mediante el mantenimiento de OpenCC en Windows o su instalador en macOS. Se conservan los subtítulos y la caché de modelos.

En Buzz 1.4.5, abre OpenCC desde la barra de herramientas y guarda el resultado en el historial de Buzz. Buzz 1.4.3–1.4.4 usa una conexión local. [Buzz](../../integrations/buzz-local/)

## Capturas de pantalla

![Ajustes de reconocimiento y traducción](../screenshots/opencc-model-selection.png)

![Vista previa de subtítulos](../screenshots/opencc-subtitle-preview.png)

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
