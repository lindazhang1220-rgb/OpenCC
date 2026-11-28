# OpenCC 1.0.0

OpenCC transcribe archivos multimedia y traduce subtítulos en tu dispositivo. Previsualiza 20 subtítulos por página, salta a un código de tiempo y envía o guarda la pista seleccionada completa desde cualquier página.

[English](../../../RELEASE-v1.0.0.md)

## Descargas

Instala primero la aplicación anfitriona desde su editor. Luego descarga el instalador de OpenCC para añadir el complemento. Solo incluye componentes de OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- SHA-256 · `SHA256SUMS.txt`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.2–1.4.5 · Instala primero la aplicación original de Buzz y luego configura la conexión local de OpenCC.

El instalador de Apple Silicon requiere macOS 15 o posterior. Algunas bibliotecas de inferencia que se descargan bajo demanda requieren macOS 26 o posterior.

## Instalación y uso

1. Cierra la aplicación anfitriona, abre el instalador de OpenCC y sigue las instrucciones.
2. Selecciona el contenido, ejecuta la tarea y revisa el resultado. En Subtitle Edit, envíalo al editor activo, donde puedes deshacer la operación o guardar una copia. En AutoSubs, devuélvelo a la ventana original o al historial.
3. Para quitar el complemento, restaura la aplicación anfitriona mediante el mantenimiento de OpenCC en Windows o su instalador en macOS. Se conservan los subtítulos y la caché de modelos.

## Modelos y rendimiento

- **Reconocimiento de voz** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Traducción de subtítulos** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 admite CPU y NVIDIA CUDA. Apple Silicon utiliza Metal. Las tablas indican la ruta por modelo, el motor de inferencia original, las entradas, los tiempos y los comandos de reproducción. [Modelos y mediciones](../../benchmarks.md)

## Código y licencias

El código propio de OpenCC usa Apache-2.0. Las aplicaciones anfitrionas, las dependencias y los pesos de los modelos conservan sus condiciones respectivas. [Instrucciones de compilación](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [Avisos de terceros](../../../THIRD_PARTY_NOTICES.md) · [Condiciones de los modelos](../../../MODEL-WEIGHTS.md)

