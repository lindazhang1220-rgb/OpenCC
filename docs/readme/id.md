# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · **Bahasa Indonesia** · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC adalah aplikasi desktop untuk membuat subtitel berkode waktu. Buka langsung atau dari editor maupun pemutar yang kompatibel. Setelah model diunduh, file lokal diproses di perangkat Anda.

**Kenali OpenCC dalam 59 detik**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/id/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/id/macos.html) · [OpenCC 1.2.2 Panduan pengguna](https://lindazhang1220-rgb.github.io/OpenCC/id/)

## Akselerasi CPU di Windows

Pada Intel Core i7-14700KF yang sama, OpenCC menurunkan RTF inferensi native sebesar 47,20–70,83% pada sepuluh konfigurasi pengenalan ucapan yang dioptimalkan dibandingkan dengan mesin asalnya. Pada penerjemahan dengan CPU, RTF turun 22,89% untuk HY-MT2 1.8B dan 21,87% untuk Index-Translate 2B.

| Model | Backend | Mesin asli | RTF asli | RTF OpenCC | Peningkatan RTF |
| --- | --- | --- | ---: | ---: | ---: |
| Qwen3-ASR 1.7B | CPU | audio.cpp | 0.373154 | 0.108864 | 70.83% · 3.43× |
| GigaAM v3 | CPU | transcribe.cpp | 0.035065 | 0.011162 | 68.17% · 3.14× |
| Orukeet | CPU | NeMo-Speech.cpp | 0.044012 | 0.015038 | 65.83% · 2.93× |
| Qwen3-ASR 0.6B | CPU | audio.cpp | 0.232670 | 0.080140 | 65.56% · 2.90× |
| Whisper large-v3-turbo | CPU | whisper.cpp | 0.329879 | 0.118263 | 64.15% · 2.79× |
| Fun-ASR-Nano | CPU | audio.cpp | 0.244341 | 0.089762 | 63.26% · 2.72× |
| Parakeet TDT 0.6B v3 | CPU | audio.cpp | 0.047193 | 0.017946 | 61.97% · 2.63× |
| Cohere general | CPU | transcribe.cpp | 0.119428 | 0.049544 | 58.52% · 2.41× |
| Canary 1B v2 | CPU | transcribe.cpp | 0.071845 | 0.036601 | 49.06% · 1.96× |
| SenseVoice-Small | CPU | audio.cpp | 0.020381 | 0.010436 | 48.80% · 1.95× |
| Cohere Arabic | CPU | transcribe.cpp | 0.130701 | 0.069014 | 47.20% · 1.89× |
| Whisper large-v3 | CPU | whisper.cpp | 0.490913 | 0.433908 | 11.61% · 1.13× |
| Index-Translate 9B | CPU | llama.cpp | 0.928841 | 0.519266 | 44.10% · 1.79× |
| HY-MT2 7B | CPU | llama.cpp | 1.223741 | 0.833086 | 31.92% · 1.47× |
| HY-MT2 1.8B | CPU | llama.cpp | 0.201076 | 0.155043 | 22.89% · 1.30× |
| Index-Translate 2B | CPU | llama.cpp | 0.224440 | 0.175348 | 21.87% · 1.28× |

Untuk masukan yang sama, RTF yang lebih rendah berarti inferensi lebih cepat. Waktu pemuatan model diukur secara terpisah. [Tolok ukur lengkap dan metode pengukuran](../benchmarks.md)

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

## Berita

**[1.2.2](../RELEASE-v1.2.2.md)** · **Subtitel dwibahasa**. Pilih transkripsi dan terjemahan, lalu pilih subtitel dwibahasa pada isi hasil. Teks asli dan terjemahan setiap segmen memakai waktu yang sama. Kirim ke jendela tujuan atau simpan sebagai berkas SRT baru.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="Subtitel dwibahasa">

**[1.2.1](../RELEASE-v1.2.1.md)** Pisahkan audio dari berkas lokal atau URL yang didukung menjadi tujuh trek dengan B400, B62, atau Ensemble. Ekspor trek pilihan sebagai WAV atau kirim ke StemDeck atau Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/id/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/id/macos.html#stem-separation)

## Unduhan

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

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

Pilih ikon roda gigi di kanan atas. Bagian atas pengaturan menampilkan OpenCC 1.2.2.

- Pilih bahasa antarmuka atau ikuti aplikasi induk atau sistem. Tampilan mengikuti sistem.
- Pilih Otomatis, Hugging Face, atau ModelScope. Setiap folder model menyimpan sumbernya sendiri. Folder baru memakai Otomatis.
- Pilih folder model, lalu buka kembali OpenCC. Berkas lama tetap di tempatnya. Folder kosong mungkin perlu mengunduh kembali model dan alat media.
- Pilih folder awal saat menyimpan berkas subtitel baru. Perubahan langsung berlaku. Folder bawaan bisa dipulihkan.

Di Pengaturan, Anda dapat mengganti folder unduhan audio dan video atau langsung membukanya.

## Pemecahan masalah

Jika jendela hilang, periksa integrasi dan jalur berkas. Untuk mengirim ke Buzz, buka jendela riwayatnya. Ekspor SRT atau buat hasil baru untuk jendela lain.

## Model dan performa

- **Pengenalan ucapan** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Penerjemahan takarir** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 mendukung CPU dan NVIDIA CUDA, sedangkan Apple Silicon menggunakan Metal. Tabel mencatat opsi untuk setiap model, mesin inferensi asal, masukan, waktu, dan perintah pengulangan pengujian. [Model dan tolok ukur](../benchmarks.md)

Bobot model dapat diunduh saat pertama kali digunakan.

| Model dan performa · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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
| Index-Translate 2B | ✓ | ✓ | ✓ |
| Index-Translate 9B | ✓ | ✓ | ✓ |
| HY-MT2 1.8B | ✓ | ✓ | ✓ |
| HY-MT2 7B | ✓ | ✓ | ✓ |
| TranslateGemma 4B | — | ✓ | ✓ |
| TranslateGemma 12B | — | ✓ | ✓ |

| Windows | macOS |
| --- | --- |
| ![Windows](../screenshots/opencc-1.1.0-model-scores-windows.png) | ![macOS](../screenshots/opencc-1.1.0-model-scores-macos.png) |

Jalankan perintah berikut dari direktori utama repositori untuk memeriksa angka yang dipublikasikan tanpa mengunduh model.

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### BS-RoFormer yang kami latih untuk memisahkan tujuh trek

Kami melatih B400 untuk memisahkan vokal utama, vokal latar, gitar, drum, bas, piano, dan instrumen lain dalam satu kali proses. Ini model tujuh trek terkecil dan tercepat di OpenCC. Bobot FP32 untuk Windows berukuran 206,4 MB. Kecepatan terukur mencapai 5,0× waktu nyata pada CPU Windows, 7,3× pada CUDA, dan 17,3× pada Apple M5 Metal. [Tolok ukur pemisahan](../../README.md#in-house-bs-roformer--seven-stem-separation)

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
