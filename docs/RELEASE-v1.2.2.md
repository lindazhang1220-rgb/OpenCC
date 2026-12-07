# OpenCC 1.2.2

Transcribe a recording, translate it and display both languages together. The original and the translation share a start and end time for each subtitle. Save a bilingual SRT, send it to a subtitle editor or play it over the video.

## What's changed

- Choose **Transcribe and translate**, then **Bilingual subtitles** under **Result content**. In Subtitle Edit, send a two-line track directly, or save the two languages separately and open the original alongside the translation for side-by-side editing.
- Subtitle timing now accounts for quiet intervals at speech boundaries. This release includes timing corrections for Orukeet.
- Process the same source again, switch to a different file or paste a new URL in the same window.
- OpenCC selects a compatible GPU by default when available and falls back to CPU on supported configurations.
- Setup identifies running applications that need to close before integration, including StemDeck and Audacity. Windows setup also updates the Buzz receiver for the current user.

## Installation and guides

Download the Windows x64 installer or the macOS 26 Apple Silicon disk image from the assets below. Verify the download against **SHA256SUMS.txt**. Models and optional runtimes download on first use.

Follow the illustrated [Windows guide](https://lindazhang1220-rgb.github.io/OpenCC/windows.html#bilingual) or [macOS guide](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#bilingual). The [manual homepage](https://lindazhang1220-rgb.github.io/OpenCC/) includes all 21 languages.

A supported video URL can occasionally fail on the first download attempt. Retry in the same window, or open a local copy of the media. Local transcription works offline after its required resources have been cached.
