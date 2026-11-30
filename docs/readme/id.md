# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · **Bahasa Indonesia** · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**Pengenalan ucapan dan penerjemahan takarir secara lokal, dipercepat dengan CPU Windows.**

OpenCC mengintegrasikan model lokal ke AutoSubs, Subtitle Edit, dan Buzz. Anda dapat membuat dan menerjemahkan takarir di PC Windows tanpa GPU khusus.

OpenCC menyalin ucapan dari media dan menerjemahkan subtitel di perangkat Anda. Pratinjau menampilkan 20 subtitel per halaman dan dapat langsung menuju kode waktu tertentu. Seluruh trek terpilih dapat dikirim atau disimpan dari halaman mana pun.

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

Instal aplikasi host dari penerbitnya terlebih dahulu. Kemudian unduh penginstal OpenCC untuk menambahkan pengaya. Penginstal hanya berisi komponen OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · Instal aplikasi Buzz asli terlebih dahulu, lalu atur koneksi lokal OpenCC.

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[Unduhan rilis](https://github.com/lindazhang1220-rgb/OpenCC/releases) · Checksum SHA-256 penginstal tersedia di halaman rilis.

## Pemasangan dan penggunaan

1. Tutup aplikasi induk, buka penginstal OpenCC, lalu ikuti petunjuknya.
2. Pilih media, jalankan pemrosesan, lalu periksa pratinjau. Di Subtitle Edit, kirim hasil ke editor aktif untuk membatalkan perubahan atau menyimpannya sebagai berkas lain. Di AutoSubs, kirim ke jendela awal atau riwayat transkripsi.
3. Untuk melepas pengaya, pulihkan aplikasi induk lewat fitur pemeliharaan OpenCC di Windows atau penginstal di macOS. Subtitel dan cache model tetap tersimpan.

Di Buzz 1.4.5, buka OpenCC dari bilah alat dan simpan hasilnya ke riwayat Buzz. Buzz 1.4.3–1.4.4 menggunakan koneksi lokal. [Buzz](../../integrations/buzz-local/)

## Tangkapan layar

![Pengaturan pengenalan dan penerjemahan](../screenshots/opencc-model-selection.png)

![Pratinjau takarir](../screenshots/opencc-subtitle-preview.png)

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
