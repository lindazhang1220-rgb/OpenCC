# OpenCC 1.0.0

OpenCC menyalin ucapan dari media dan menerjemahkan subtitel di perangkat Anda. Pratinjau menampilkan 20 subtitel per halaman dan dapat langsung menuju kode waktu tertentu. Seluruh trek terpilih dapat dikirim atau disimpan dari halaman mana pun.

[English](../../../RELEASE-v1.0.0.md)

## Unduhan

Instal aplikasi host dari penerbitnya terlebih dahulu. Kemudian unduh penginstal OpenCC untuk menambahkan pengaya. Penginstal hanya berisi komponen OpenCC.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- SHA-256 · `SHA256SUMS.txt`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.2–1.4.5 · Instal aplikasi Buzz asli terlebih dahulu, lalu atur koneksi lokal OpenCC.

Penginstal Apple Silicon memerlukan macOS 15 atau lebih baru. Beberapa pustaka inferensi yang diunduh sesuai kebutuhan memerlukan macOS 26 atau lebih baru.

## Pemasangan dan penggunaan

1. Tutup aplikasi induk, buka penginstal OpenCC, lalu ikuti petunjuknya.
2. Pilih media, jalankan pemrosesan, lalu periksa pratinjau. Di Subtitle Edit, kirim hasil ke editor aktif untuk membatalkan perubahan atau menyimpannya sebagai berkas lain. Di AutoSubs, kirim ke jendela awal atau riwayat transkripsi.
3. Untuk melepas pengaya, pulihkan aplikasi induk lewat fitur pemeliharaan OpenCC di Windows atau penginstal di macOS. Subtitel dan cache model tetap tersimpan.

## Model dan performa

- **Pengenalan ucapan** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Penerjemahan takarir** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 mendukung CPU dan NVIDIA CUDA, sedangkan Apple Silicon menggunakan Metal. Tabel mencatat opsi untuk setiap model, mesin inferensi asal, masukan, waktu, dan perintah pengulangan pengujian. [Model dan tolok ukur](../../benchmarks.md)

## Kode sumber dan lisensi

Kode sumber milik OpenCC menggunakan Apache-2.0. Aplikasi induk, dependensi, dan bobot model mengikuti ketentuannya masing-masing. [Petunjuk build](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [Pemberitahuan pihak ketiga](../../../THIRD_PARTY_NOTICES.md) · [Ketentuan model](../../../MODEL-WEIGHTS.md)

