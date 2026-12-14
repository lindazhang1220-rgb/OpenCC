# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · **Bahasa Indonesia** · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
Pilih OpenCC untuk berkas atau OpenCC Live untuk takarir langsung, dikte, dan rapat. Selesaikan tugas dan kembali ke beranda untuk beralih.

- **[OpenCC · Pemrosesan luring](#opencc-offline)** — Buat dan terjemahkan takarir berkode waktu atau pisahkan tujuh trek dari berkas dan URL yang didukung.
- **[OpenCC Live](#opencc-live)** — Audio dan video · Dikte di posisi kursor · Transkripsi rapat

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/id/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/id/macos.html) · [OpenCC 1.3.0 Panduan pengguna](https://lindazhang1220-rgb.github.io/OpenCC/id/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="Tonton video pengenalan OpenCC" width="480">
</a>

[Tonton video pengenalan OpenCC](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · Pemrosesan luring

Buat dan terjemahkan takarir berkode waktu atau pisahkan tujuh trek dari berkas dan URL yang didukung.


Kecepatan pemrosesan offline dalam kelipatan waktu nyata. **35,5×** berarti 35,5 detik audio per detik inferensi native. Windows menggunakan i7-14700KF dan RTX 4090. Mac menggunakan Apple M5.

### Pengenalan ucapan

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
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

### Terjemahan ucapan langsung

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3,0×** | 39,1× | 6,4× |
| Index-Echo S2TT 9B | **0,82×** | 12,6× | 2,0× |

### Terjemahan takarir

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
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

### Pemisahan trek audio

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7,8×** | 25,1× | 16,0× |
| B62 | **2,4×** | 19,6× | 3,3× |
| BS-Karaoke + BS-SW | **0,92×** | 10,4× | 2,1× |

— berarti hasil pengukuran belum dipublikasikan. Terjemahan takarir menggunakan rentang waktu takarir sumber.

[Masukan, metode pengukuran, dan perbandingan mesin](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · Takarir langsung, dikte, dan rapat

Pilih bahasa dan perangkat. Model yang disarankan bisa diganti. Berkas yang belum ada diunduh saat mulai. Sumber unduhan diatur terpisah di setiap ruang kerja.

- **Audio dan video** — Pilih aplikasi sebelum atau saat memutar media lalu aktifkan takarir. Audio sistem juga mencakup aplikasi lain dan notifikasi. Secara default, audio dan takarir tidak disimpan saat berhenti.
- **Dikte di posisi kursor** — Atur mikrofon dan pintasan. Letakkan kursor di kolom, tahan pintasan dan bicara. Lepaskan untuk menyisipkan teks sekali. Dalam mode alih, tekan lagi untuk selesai. Esc membatalkan.
- **Transkripsi rapat** — Pilih aplikasi rapat dan mikrofon Anda tanpa menggandakan sumber. Minta izin lalu mulai. Hentikan dan simpan MP3 serta SRT. Untuk video, aktifkan perekaman sebelum mulai.

Izinkan mikrofon. Di macOS, izinkan juga perekaman audio sistem dan Aksesibilitas untuk menyisipkan teks.

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/id/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/id/macos.html#live) · [Data dan metode](../live-performance.md)

### Takarir di layar

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — Jeda tidak terus meningkat dalam lima menit terakhir.

Jeda tampilan akhir kalimat yang cocok pada kecepatan normal (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### Teks pertama / Teks akhir / Kecepatan komputasi

Median jeda mesin dalam detik sejak awal ucapan untuk teks pertama dan sejak akhir ucapan untuk teks akhir. Kecepatan adalah durasi audio dibagi waktu komputasi.

| Model | Sampel | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* Setidaknya separuh segmen yang cocok sudah final saat ucapan berakhir.

### Perbandingan model yang sama

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | Kecepatan komputasi | CER |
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

## Unduhan

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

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

## Berita

**[2.0.0](../RELEASE-v2.0.0.md)** · Pilih OpenCC untuk berkas atau OpenCC Live untuk takarir langsung, dikte, dan rapat. Selesaikan tugas dan kembali ke beranda untuk beralih.

**[1.3.1](../RELEASE-v1.3.1.md)** · Jika Studio kosong, pilih StemDeck · New song di OpenCC dan klik Send to host. StemDeck menyimpan dan membuka lagu baru berisi trek yang diterima.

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

Pilih ikon roda gigi di kanan atas. Bagian atas pengaturan menampilkan OpenCC 2.0.0.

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
