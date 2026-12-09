# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · **Bahasa Indonesia** · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC adalah aplikasi desktop untuk membuat subtitel berkode waktu. Buka langsung atau dari editor maupun pemutar yang kompatibel. Setelah model diunduh, file lokal diproses di perangkat Anda.

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/id/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/id/macos.html) · [OpenCC 1.3.0 Panduan pengguna](https://lindazhang1220-rgb.github.io/OpenCC/id/)

## Akselerasi CPU di Windows

Kecepatan pemrosesan offline dalam kelipatan waktu nyata. **35,5×** berarti 35,5 detik audio per detik inferensi native. Windows menggunakan i7-14700KF dan RTX 4090. Mac menggunakan Apple M5.

### Pengenalan ucapan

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

### Terjemahan ucapan langsung

| | Index-Echo S2TT 2B | Index-Echo S2TT 9B |
| --- | ---: | ---: |
| **Windows CPU** | **3,0×** | **0,82×** |
| Windows CUDA | 39,1× | 12,6× |
| Mac Metal | 6,4× | 2,0× |

### Terjemahan takarir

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

### Pemisahan trek audio

| | B400 | B62 | BS-Karaoke + BS-SW |
| --- | ---: | ---: | ---: |
| **Windows CPU** | **7,9×** | **2,5×** | **0,94×** |
| Windows CUDA | — | — | — |
| Mac Metal | 8,4× | — | — |

† menandai panggilan native OpenCC 1.0.0 yang diarsipkan. — berarti hasil pengukuran belum dipublikasikan. Terjemahan takarir menggunakan rentang waktu takarir sumber.

[Masukan, metode pengukuran, dan perbandingan mesin](../benchmarks.md#offline-throughput)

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

## Unduhan

[OpenCC 1.3.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.3.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/OpenCC-1.3.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.3.0/SHA256SUMS.txt)

## Pemasangan

Saat penginstal OpenCC terbuka, pilih bahasa instalasi. Bahasa sistem dipilih secara otomatis jika tersedia.

### Windows x64

Jalankan EXE di Windows x64. Setelah terpasang, buka OpenCC melalui menu Start atau aplikasi yang kompatibel.

### macOS 26 · Apple Silicon

Di Mac dengan chip Apple dan macOS 26, buka DMG arm64 lalu OpenCC Setup. Setelah pemasangan, buka OpenCC dari Applications.

**Open Anyway**

Coba buka aplikasi terlebih dahulu. Jika macOS memblokirnya, tutup pesan dengan Done. Buka menu Apple → System Settings → Privacy & Security lalu gulir ke Security. Klik Open Anyway di samping OpenCC Setup atau OpenCC dan konfirmasi. Jika diminta, masukkan kata sandi masuk Mac Anda di dialog sistem dan klik OK. Jika tombol belum muncul, coba buka aplikasinya lagi.

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## Membuat takarir

Akurasi dan kecepatan diberi nilai 0 hingga 5. Nilai ditampilkan dengan dua angka desimal.

Pilih berkas lokal atau tempel URL yang didukung. Periksa bahasa ucapan, model rekomendasi serta bintang kualitas dan kecepatan. Klik Generate. Nama sumber daya terlihat saat diunduh. Berkas lokal dapat diproses luring setelah sumber daya tersedia.

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## Mengirim dan menyimpan

Pilih Receiving window di atas daftar, lalu Send to host. Jendela asal dipilih jika OpenCC dibuka dari aplikasi. Jika tidak, buka berkas dengan jalur yang sama di penerima, termasuk berkas unduhan dari URL. Save as a new subtitle file menyimpan SRT terpisah. Saat memakai URL, salin jalur berkas unduhan yang ditampilkan di bagian media masukan dan buka berkas tersebut di aplikasi penerima.

![OpenCC · Pratinjau teks dan waktu](../screenshots/opencc-1.1.0-result-preview.png)

**Kenali OpenCC 1.3.0 dalam 61 detik**

https://github.com/user-attachments/assets/9e05c113-d90b-4668-90d2-cf48c628979f

## Berita

**[1.3.0](../RELEASE-v1.3.0.md)** · **Terjemahan ucapan langsung**

Buka berkas atau URL yang didukung. Pilih Transkripsi dan terjemahkan, atur bahasa sumber ke Mandarin dan pilih Index-Echo S2TT 2B atau 9B sebagai model transkripsi. Pilih bahasa Inggris, Jepang, atau Spanyol. Echo mengerjakan kedua tugas sehingga pilihan model terjemahan terpisah disembunyikan.

Pilih takarir dwibahasa dan mulai proses. Periksa setiap pasangan lalu simpan SRT atau kirim ke aplikasi tujuan. Kedua baris memiliki waktu mulai dan akhir yang sama.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/id/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/id/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **Subtitel dwibahasa**. Pilih transkripsi dan terjemahan, lalu pilih subtitel dwibahasa pada isi hasil. Teks asli dan terjemahan setiap segmen memakai waktu yang sama. Kirim ke jendela tujuan atau simpan sebagai berkas SRT baru.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Subtitel dwibahasa">

**[1.2.1](../RELEASE-v1.2.1.md)** Pisahkan audio dari berkas lokal atau URL yang didukung menjadi tujuh trek dengan B400, B62, atau Ensemble. Ekspor trek pilihan sebagai WAV atau kirim ke StemDeck atau Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/id/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/id/macos.html#stem-separation)

## Memakai OpenCC di aplikasi lain

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/id/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/id/macos.html#autosubs)

Buka media dan klik OpenCC di bilah atas. Kirim ke jendela asal, simpan, lalu buka lagi dari riwayat.

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/id/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/id/macos.html#subtitle-edit)

Buka video dan pilih OpenCC di menu atas. Kirim ke dokumen asal, periksa barisnya, simpan dan buka kembali SRT.

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/id/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/id/macos.html#buzz)

Klik OpenCC di bilah alat dan pilih berkas bila perlu. Kirim dan simpan ke riwayat Buzz. Klik dua kali hasilnya atau ekspor SRT.

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/id/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/id/macos.html#aegisub)

Buka video melalui Video → Open Video dan gunakan menu OpenCC. Kirim ke dokumen, simpan dan buka lagi berkas ASS.

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/id/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/id/macos.html#vlc)

Gunakan menu OpenCC. Setelah mengirim, putar bagian yang berisi dialog. Saat dibuka kembali, muat SRT dari menu takarir jika perlu.

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/id/windows.html#potplayer)

Klik kanan video dan pilih Subtitles → Subtitle Searching → Search Subtitles on OpenCC. Kirim, periksa tampilan, lalu buka kembali dengan SRT tersimpan.

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/id/macos.html#iina)

Gunakan menu OpenCC dan periksa teks saat diputar. Buka video yang sama untuk memulihkan trek atau ekspor SRT terpisah.

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/id/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/id/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/id/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/id/macos.html#stem-separation)

## Pengaturan OpenCC

Pilih ikon roda gigi di kanan atas. Bagian atas pengaturan menampilkan OpenCC 1.3.0.

- Pilih bahasa antarmuka atau ikuti aplikasi induk atau sistem. Tampilan mengikuti sistem.
- Pilih Otomatis, Hugging Face, atau ModelScope. Setiap folder model menyimpan sumbernya sendiri. Folder baru memakai Otomatis.
- Pilih folder model, lalu buka kembali OpenCC. Berkas lama tetap di tempatnya. Folder kosong mungkin perlu mengunduh kembali model dan alat media.
- Pilih folder awal saat menyimpan berkas subtitel baru. Perubahan langsung berlaku. Folder bawaan bisa dipulihkan.

Di Pengaturan, Anda dapat mengganti folder unduhan audio dan video atau langsung membukanya.

## Pemecahan masalah

Jika jendela hilang, periksa integrasi dan jalur berkas. Untuk mengirim ke Buzz, buka jendela riwayatnya. Ekspor SRT atau buat hasil baru untuk jendela lain.

## Model dan performa

- **Pengenalan ucapan** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **Penerjemahan takarir** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64 mendukung CPU dan NVIDIA CUDA, sedangkan Apple Silicon menggunakan Metal. Tabel mencatat opsi untuk setiap model, mesin inferensi asal, masukan, waktu, dan perintah pengulangan pengujian. [Model dan tolok ukur](../benchmarks.md)

Bobot model dapat diunduh saat pertama kali digunakan.

| Model dan performa · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[Tolok ukur lengkap dan metode pengukuran](../benchmarks.md)

### BS-RoFormer yang kami latih untuk memisahkan tujuh trek

Kami melatih B400 untuk memisahkan vokal utama, vokal latar, gitar, drum, bas, piano, dan instrumen lain dalam satu kali proses. Pengukuran versi sebelumnya sedang diverifikasi ulang dengan alat native tanpa Python. [Tolok ukur pemisahan](../benchmarks.md#stem-separation)

## Membangun antarmuka

Bangun antarmuka OpenCC pada platform yang sesuai. Mesin inferensi disediakan sebagai pustaka SDK yang sudah dikompilasi.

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

## Kode sumber dan lisensi

Kode sumber milik OpenCC menggunakan Apache-2.0. Aplikasi induk, dependensi, dan bobot model mengikuti ketentuannya masing-masing. [Petunjuk build](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Pemberitahuan pihak ketiga](../../THIRD_PARTY_NOTICES.md) · [Ketentuan model](../../MODEL-WEIGHTS.md)
