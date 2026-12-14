# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · **Türkçe** · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
Dosyalar için OpenCC’yi, canlı altyazı, dikte ve toplantılar için OpenCC Live’ı seçin. Geçiş için görevi bitirip ana ekrana dönün.

- **[OpenCC · Çevrimdışı](#opencc-offline)** — Dosyalardan ve desteklenen bağlantılardan zaman kodlu altyazı oluşturun, çevirin veya sesi yedi kanala ayırın.
- **[OpenCC Live](#opencc-live)** — Ses ve video · İmleçte dikte · Toplantı dökümü

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/tr/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/tr/macos.html) · [OpenCC 1.3.0 Kullanım kılavuzu](https://lindazhang1220-rgb.github.io/OpenCC/tr/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="OpenCC tanıtım videosunu izleyin" width="480">
</a>

[OpenCC tanıtım videosunu izleyin](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · Çevrimdışı

Dosyalardan ve desteklenen bağlantılardan zaman kodlu altyazı oluşturun, çevirin veya sesi yedi kanala ayırın.


Çevrimdışı işleme hızı gerçek zamanın katı olarak gösterilir. **35,5×**, her yerel çıkarım saniyesinde 35,5 saniyelik sesin işlendiği anlamına gelir. Windows’ta i7-14700KF ve RTX 4090, Mac’te Apple M5 kullanıldı.

### Konuşma tanıma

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

### Doğrudan konuşma çevirisi

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3,0×** | 39,1× | 6,4× |
| Index-Echo S2TT 9B | **0,82×** | 12,6× | 2,0× |

### Altyazı çevirisi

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

### Ses kanallarını ayırma

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7,8×** | 25,1× | 16,0× |
| B62 | **2,4×** | 19,6× | 3,3× |
| BS-Karaoke + BS-SW | **0,92×** | 10,4× | 2,1× |

— yayımlanmış ölçüm olmadığını belirtir. Altyazı çevirisinde kaynak altyazıların zaman aralığı kullanılır.

[Girdiler, ölçüm yöntemi ve motor karşılaştırmaları](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · Canlı altyazı, dikte ve toplantılar

Dili ve aygıtı seçin. Önerilen modeli değiştirebilirsiniz. Eksik dosyalar başlatınca indirilir. Her bölümde indirme kaynağını ayrı seçebilirsiniz.

- **Ses ve video** — Oynatmadan önce veya oynatma sırasında uygulamayı seçip altyazıları açın. Sistem sesine diğer uygulamalar ve bildirimler de dahildir. Varsayılan olarak durdurduğunuzda ses ve altyazılar kaydedilmez.
- **İmleçte dikte** — Mikrofonu ve kısayolu ayarlayın. İmleci alana yerleştirin, kısayolu basılı tutup konuşun. Bıraktığınızda metin bir kez eklenir. Geçiş modunda bitirmek için yeniden basın. Esc iptal eder.
- **Toplantı dökümü** — Toplantı uygulamasını ve mikrofonunuzu seçin. Aynı sesi iki kez seçmeyin. İzin alıp başlatın. Durdurduktan sonra MP3 ve SRT dosyalarını kaydedin. Video için kaydı önceden açın.

Mikrofon izni verin. macOS’te sistem sesini kaydetmeye ve metin eklemek için Erişilebilirlik erişimine de izin verin.

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/tr/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/tr/macos.html#live) · [Veri ve yöntem](../live-performance.md)

### Ekrandaki altyazılar

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — Son beş dakikada sürekli gecikme artışı görülmedi.

Normal hızda eşleşen cümle sonlarının görünme gecikmesi (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### İlk metin / Kesin metin / Hesaplama hızı

Motorun saniye cinsinden ortanca gecikmesi, ilk metin için konuşmanın başından, kesin metin için sonundan ölçülür. Hız, ses süresinin hesaplama süresine oranıdır.

| Model | Örnek | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* Eşleşen bölümlerin en az yarısı konuşma bittiğinde kesinleşmişti.

### Aynı modelle karşılaştırma

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | Hesaplama hızı | CER |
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

## İndirmeler

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

## Kurulum

OpenCC kurulumunu açtığınızda kurulum dilini seçin. Destekleniyorsa sistem dili önceden seçilir.

### Windows x64

Windows x64’te EXE’yi çalıştırın. Kurulumdan sonra OpenCC’yi Başlat menüsünden veya uyumlu bir uygulamadan açın.

### macOS 26 · Apple Silicon

Apple çipli ve macOS 26 kullanan Mac’te arm64 DMG’yi, ardından OpenCC Setup’ı açın. Kurulumdan sonra OpenCC’yi Uygulamalar’dan açın.

**Open Anyway**

Önce uygulamayı açmayı deneyin. macOS engellerse uyarıyı Bitti ile kapatın. Apple menüsü → Sistem Ayarları → Gizlilik ve Güvenlik yolunu açıp Güvenlik’e inin. OpenCC Setup veya OpenCC yanındaki Yine de Aç’a tıklayıp onaylayın. İstenirse macOS penceresine Mac oturum açma parolanızı yazıp Tamam’a tıklayın. Düğme görünmezse uygulamayı yeniden açmayı deneyin.

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## Altyazı oluşturma

Doğruluk ve hız 0 ile 5 arasında puanlanır. Puanlar iki ondalık basamakla gösterilir.

Yerel dosya seçin ya da desteklenen bağlantıyı yapıştırın. Konuşma dilini, önerilen modeli ve kalite ile hız yıldızlarını kontrol edip Generate’e tıklayın. İndirilen kaynak ekranda görünür. Kaynaklar hazırsa yerel dosyalar çevrimdışı işlenir.

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## Gönderme ve kaydetme

Listenin üstündeki Receiving window ile hedefi seçip Send to host’a tıklayın. Uygulamadan başlatınca kaynak pencere seçilir. Aksi durumda alıcı, bağlantıdan indirilen dosya dahil olmak üzere birebir aynı dosya yolunu açmalıdır. Ayrı bir SRT için Save as a new subtitle file kullanın. URL kullandığınızda girdi medyası bölümündeki indirilmiş dosya yolunu kopyalayın ve aynı dosyayı alıcı uygulamada açın.

![OpenCC · Metin ve zaman kodu önizlemesi](../screenshots/opencc-1.1.0-result-preview.png)

## Yenilikler

**[2.0.0](../RELEASE-v2.0.0.md)** · Dosyalar için OpenCC’yi, canlı altyazı, dikte ve toplantılar için OpenCC Live’ı seçin. Geçiş için görevi bitirip ana ekrana dönün.

**[1.3.1](../RELEASE-v1.3.1.md)** · Studio'da açık parça yoksa OpenCC’de StemDeck · New song seçeneğini seçip Send to host düğmesine tıklayın. StemDeck gelen kanalları yeni bir parçaya kaydedip Studio’da açar.

**[1.3.0](../RELEASE-v1.3.0.md)** · **Doğrudan konuşma çevirisi**

Bir dosya veya desteklenen URL açın. Yazıya dök ve çevir seçeneğini, kaynak dil olarak Çinceyi ve yazıya dökme modeli olarak Index-Echo S2TT 2B veya 9B’yi seçin. Hedef dili İngilizce, Japonca veya İspanyolca olarak ayarlayın. Echo iki işi de yaptığı için ayrı çeviri modeli alanı gizlenir.

İki dilli altyazıları seçip işlemi başlatın. Çiftleri kontrol edin ve SRT olarak kaydedin veya uygulamaya gönderin. İki satırın başlangıç ve bitiş zamanları aynıdır.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/tr/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/tr/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **İki dilli altyazılar**. Yazıya dökme ve çeviri seçeneğini, ardından sonuç içeriğinde iki dilli altyazıları seçin. Her altyazıda özgün metin ve çeviri aynı zaman aralığını kullanır. Sonucu seçtiğiniz pencereye gönderin veya yeni bir SRT dosyasına kaydedin.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="İki dilli altyazılar">

**[1.2.1](../RELEASE-v1.2.1.md)** B400, B62 veya Ensemble ile yerel dosyalardaki ya da desteklenen bağlantılardaki sesi yedi kanala ayırın. Seçtiğiniz kanalları WAV olarak kaydedin veya StemDeck ya da Audacity’ye gönderin. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/tr/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/tr/macos.html#stem-separation)

## Başka uygulamalarda kullanım

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/tr/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/tr/macos.html#autosubs)

Medyayı açıp üstteki OpenCC düğmesine tıklayın. İlk pencereye gönderip kaydedin ve kaydı geçmişten yeniden açın.

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/tr/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/tr/macos.html#subtitle-edit)

Videoyu açıp üst menüden OpenCC’yi seçin. İlk belgeye gönderin, satırları kontrol edin ve SRT’yi kaydedip tekrar açın.

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/tr/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/tr/macos.html#buzz)

Araç çubuğundan OpenCC’yi açıp gerekirse dosyayı seçin. Sonucu Buzz geçmişine kaydedin, çift tıklayarak açın veya SRT dışa aktarın.

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/tr/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/tr/macos.html#aegisub)

Video → Open Video ile videoyu açın ve OpenCC menüsünü kullanın. Geçerli belgeye gönderip ASS’yi kaydedin ve tekrar açın.

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/tr/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/tr/macos.html#vlc)

OpenCC menüsünü kullanın. Gönderdikten sonra videoyu oynatıp altyazıyı kontrol edin. Yeniden açınca gerekirse kayıtlı SRT’yi altyazı menüsünden yükleyin.

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/tr/windows.html#potplayer)

Videoya sağ tıklayıp Subtitles → Subtitle Searching → Search Subtitles on OpenCC’yi seçin. Gönderip görüntüyü kontrol edin ve kayıtlı SRT ile tekrar açın.

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/tr/macos.html#iina)

OpenCC menüsünü kullanın ve gönderildikten sonra altyazıyı oynatırken kontrol edin. Aynı videoyu yeniden açarak izi yükleyin veya ayrı bir SRT dışa aktarın.

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/tr/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/tr/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/tr/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/tr/macos.html#stem-separation)

## OpenCC ayarları

Sağ üstteki dişli simgesini seçin. Ayarlar başlığında OpenCC 2.0.0 görünür.

- Arayüz dilini seçin veya ana uygulamanın ya da sistemin dilini kullanın. Görünüm sistemi izler.
- Otomatik, Hugging Face veya ModelScope’u seçin. Her model klasörü kendi kaynağını hatırlar. Yeni klasörler Otomatik ile başlar.
- Model klasörünü seçip OpenCC’yi yeniden açın. Mevcut dosyalar yerinde kalır. Boş bir klasör, modellerin ve medya araçlarının yeniden indirilmesini gerektirebilir.
- Yeni altyazı dosyası kaydederken açılacak klasörü seçin. Değişiklik hemen uygulanır. Varsayılan klasöre dönebilirsiniz.

Ayarlardan ses ve video indirme klasörünü değiştirebilir veya doğrudan açabilirsiniz.

## Sorun giderme

Hedef yoksa bağlantıyı ve dosya yolunu kontrol edin. Buzz’a göndermek için Buzz geçmişi penceresini açın. Ayrı SRT kullanabilir ya da yeni hedef için yeniden oluşturabilirsiniz.

## Modeller ve performans

- **Konuşma tanıma** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **Altyazı çevirisi** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64, CPU ve NVIDIA CUDA’yı destekler. Apple Silicon, Metal kullanır. Tablolar model seçeneklerini, özgün çıkarım motorlarını, girdileri, süreleri ve yeniden üretim komutlarını gösterir. [Modeller ve ölçümler](../benchmarks.md)

Model ağırlıkları ilk kullanımda indirilebilir.

| Modeller ve performans · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[Tüm performans sonuçları ve ölçüm yöntemi](../benchmarks.md)

### Yedi kanalı ayırmak için kendi eğittiğimiz BS-RoFormer

B400’ü ana vokal, geri vokal, gitar, davul, bas, piyano ve diğer enstrümanları tek geçişte ayırması için eğittik. Önceki sürümlerin ölçümleri Python kullanılmadan yerel araçlarla yeniden doğrulanıyor. [Ayırma performansı ölçümleri](../benchmarks.md#stem-separation)

## Arayüzü derleme

OpenCC arayüzünü ilgili platformda derleyin. Çıkarım motoru, derlenmiş SDK kitaplıkları olarak sunulur.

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

## Kaynak kodu ve lisanslar

OpenCC’nin kendi kodu Apache-2.0 lisanslıdır. Ana uygulamalar, bağımlılıklar ve model ağırlıkları kendi koşullarını korur. [Derleme yönergeleri](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Üçüncü taraf bildirimleri](../../THIRD_PARTY_NOTICES.md) · [Model koşulları](../../MODEL-WEIGHTS.md)
