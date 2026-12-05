# StemDeck Ultra stem receiver

The adapter adds separate named audio tracks to the song open in Studio. If multiple Studio windows are active, OpenCC offers their songs as separate destinations. The adapter uses the host's audio-lane storage and sends a receipt after the lanes are added. The normal Studio reload path displays the tracks, and the library restores them on restart. Each group includes the exact WAV output from OpenCC, and the playable audio is placed at the source timestamp.

Apply python integrations/stemdeck/prepare-source.py /path/to/stemdeck-source to the host source used by its desktop build, including the app and static folders. The adapter registers only when the desktop backend is running. The Studio heartbeat and refresh request stay on the same loopback server. The OpenCC host selector uses [the local delivery protocol](../stem-separation/delivery.md).

Compatibility must be confirmed against each supported desktop build and distribution path. Backend delivery has been exercised with the Windows and macOS runtime sources. The formal install and Studio round trip require their own acceptance evidence.
