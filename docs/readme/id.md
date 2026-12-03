# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · **Bahasa Indonesia** · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC adalah aplikasi desktop untuk membuat subtitel berkode waktu. Buka langsung atau dari editor maupun pemutar yang kompatibel. Setelah model diunduh, file lokal diproses di perangkat Anda.

<table>
  <tbody>
    <tr>
      <td align="center" width="116"><a href="https://github.com/tmoroney/auto-subs"><img src="../host-icons/autosubs.png" width="44" height="44" alt=""><br>AutoSubs</a></td>
      <td align="center" width="116"><a href="https://github.com/SubtitleEdit/subtitleedit"><img src="../host-icons/subtitle-edit.png" width="44" height="44" alt=""><br>Subtitle&nbsp;Edit</a></td>
      <td align="center" width="116"><a href="https://github.com/chidiwilliams/buzz"><img src="../host-icons/buzz.png" width="44" height="44" alt=""><br>Buzz</a></td>
      <td align="center" width="116"><a href="https://github.com/TypesettingTools/Aegisub"><img src="../host-icons/aegisub.png" width="44" height="44" alt=""><br>Aegisub</a></td>
    </tr>
    <tr>
      <td align="center" width="116"><a href="https://www.videolan.org/vlc/"><img src="../host-icons/vlc.png" width="44" height="44" alt=""><br>VLC</a></td>
      <td align="center" width="116"><a href="https://potplayer.tv/"><img src="../host-icons/potplayer.png" width="44" height="44" alt=""><br>PotPlayer</a></td>
      <td align="center" width="116"><a href="https://github.com/iina/iina"><img src="../host-icons/iina.png" width="44" height="44" alt=""><br>IINA</a></td>
      <td></td>
    </tr>
  </tbody>
</table>

## Akselerasi CPU di Windows

Pada Intel Core i7-14700KF yang sama, OpenCC menurunkan RTF inferensi native sebesar 47,20–70,83% pada sepuluh konfigurasi pengenalan ucapan yang dioptimalkan dibandingkan dengan mesin asalnya. Pada penerjemahan dengan CPU, RTF turun 22,89% untuk HY-MT2 1.8B dan 21,87% untuk Index-Translate 2B.

| Model | Backend | Mesin asli | RTF asli | RTF OpenCC | Peningkatan RTF |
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

Untuk masukan yang sama, RTF yang lebih rendah berarti inferensi lebih cepat. Waktu pemuatan model diukur secara terpisah. [Tolok ukur lengkap dan metode pengukuran](../benchmarks.md)

## Unduhan

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## Pemasangan

### Windows x64

Jalankan EXE di Windows x64. Setelah terpasang, buka OpenCC melalui menu Start atau aplikasi yang kompatibel.

### macOS 26 · Apple Silicon

Di Mac dengan chip Apple dan macOS 26, buka DMG arm64 lalu OpenCC Setup. Setelah pemasangan, buka OpenCC dari Applications.

Setup mendeteksi aplikasi yang terpasang. Simpan pekerjaan dan tutup aplikasi sesuai petunjuk. Jika menambahkan aplikasi kemudian, gunakan Scan for hosts.

**Open Anyway** · Coba buka aplikasi terlebih dahulu. Jika macOS memblokirnya, tutup pesan dengan Done. Buka menu Apple → System Settings → Privacy & Security lalu gulir ke Security. Klik Open Anyway di samping OpenCC Setup atau OpenCC dan konfirmasi. Jika diminta, masukkan kata sandi masuk Mac Anda di dialog sistem dan klik OK. Jika tombol belum muncul, coba buka aplikasinya lagi. [Apple Support](https://support.apple.com/en-us/102445)

## Membuat takarir

Pilih berkas lokal atau tempel URL yang didukung. Periksa bahasa ucapan, model rekomendasi serta bintang kualitas dan kecepatan. Klik Generate. Nama sumber daya terlihat saat diunduh. Berkas lokal dapat diproses luring setelah sumber daya tersedia.

## Mengirim dan menyimpan

Pilih Receiving window di atas daftar, lalu Send to host. Jendela asal dipilih jika OpenCC dibuka dari aplikasi. Jika tidak, buka berkas dengan jalur yang sama di penerima, termasuk berkas unduhan dari URL. Save as a new subtitle file menyimpan SRT terpisah. Saat memakai URL, salin jalur berkas unduhan yang ditampilkan di bagian media masukan dan buka berkas tersebut di aplikasi penerima.

![OpenCC 1.1.0 · Pratinjau teks dan waktu](../screenshots/opencc-1.1.0-result-preview.png)

## Memakai OpenCC di aplikasi lain

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[Panduan pengguna · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## Pemecahan masalah

Jika jendela hilang, periksa integrasi dan jalur berkas. Untuk mengirim ke Buzz, buka jendela riwayatnya. Ekspor SRT atau buat hasil baru untuk jendela lain.

## Model dan performa

- **Pengenalan ucapan** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Penerjemahan takarir** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 mendukung CPU dan NVIDIA CUDA, sedangkan Apple Silicon menggunakan Metal. Tabel mencatat opsi untuk setiap model, mesin inferensi asal, masukan, waktu, dan perintah pengulangan pengujian. [Model dan tolok ukur](../benchmarks.md)

Bobot model dapat diunduh saat pertama kali digunakan.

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [Bahasa Indonesia](../releases/v1.0.0/id.md)

## Kode sumber dan lisensi

Kode sumber milik OpenCC menggunakan Apache-2.0. Aplikasi induk, dependensi, dan bobot model mengikuti ketentuannya masing-masing. [Petunjuk build](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Pemberitahuan pihak ketiga](../../THIRD_PARTY_NOTICES.md) · [Ketentuan model](../../MODEL-WEIGHTS.md)
