# StemDeck stem receiver

The receiver targets the [official GitHub desktop release of StemDeck 0.21.0](https://github.com/stemdeckapp/stemdeck/releases/tag/v0.21.0) and its matching upstream source.

The adapter adds separate named audio tracks to the song open in Studio. If multiple Studio windows are active, OpenCC offers their songs as separate destinations. The adapter uses the host's audio-lane storage and sends a receipt after the lanes are added. The normal Studio reload path displays the tracks, and the library restores them on restart. Each lane retains the exact OpenCC WAV, including 48 kHz output when selected. StemDeck renders its 44.1 kHz playback copy at the source timestamp with the same duration as the song.

An empty Studio is listed as **StemDeck · New song**. Sending to it creates and opens a library song with the delivered stems already loaded. StemDeck keeps the supplied WAVs when a playback copy requires resampling or timeline padding.

Apply python integrations/stemdeck/prepare-source.py /path/to/stemdeck-source to the host source used by its desktop build, including the app and static folders. The adapter registers only when the desktop backend is running. The Studio heartbeat and refresh request stay on the same loopback server. The OpenCC host selector uses [the local delivery protocol](../stem-separation/delivery.md).

Open the official desktop app once to finish setting up its runtime, then close it before connecting the receiver. Compatibility and round-trip results are recorded separately for the official Windows and Apple Silicon downloads.
