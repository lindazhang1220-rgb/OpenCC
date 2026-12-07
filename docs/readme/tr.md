# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · **Türkçe** · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC zaman kodlu altyazılar oluşturan bir masaüstü uygulamasıdır. Doğrudan veya uyumlu bir düzenleyici ya da oynatıcıdan açabilirsiniz. Modeller indirildikten sonra yerel dosyalar cihazınızda işlenir.

**OpenCC’yi 59 saniyede tanıyın**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/tr/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/tr/macos.html) · [OpenCC 1.2.2 Kullanım kılavuzu](https://lindazhang1220-rgb.github.io/OpenCC/tr/)

## Windows’ta CPU hızlandırması

Aynı Intel Core i7-14700KF üzerinde OpenCC, on optimize edilmiş konuşma tanıma yapılandırmasında yerel çıkarım RTF’sini özgün motorlara göre %47,20–70,83 düşürdü. CPU ile çeviride RTF, HY-MT2 1.8B için %22,89, Index-Translate 2B için %21,87 düştü.

| Model | Arka uç | Özgün motor | Özgün RTF | OpenCC RTF | RTF iyileşmesi |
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

Aynı girdi için düşük RTF, çıkarımın daha hızlı olduğunu gösterir. Model yükleme süresi ayrı ölçülür. [Tüm performans sonuçları ve ölçüm yöntemi](../benchmarks.md)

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

## Yenilikler

**[1.2.2](../RELEASE-v1.2.2.md)** · **İki dilli altyazılar**. Yazıya dökme ve çeviri seçeneğini, ardından sonuç içeriğinde iki dilli altyazıları seçin. Her altyazıda özgün metin ve çeviri aynı zaman aralığını kullanır. Sonucu seçtiğiniz pencereye gönderin veya yeni bir SRT dosyasına kaydedin.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="İki dilli altyazılar">

**[1.2.1](../RELEASE-v1.2.1.md)** B400, B62 veya Ensemble ile yerel dosyalardaki ya da desteklenen bağlantılardaki sesi yedi kanala ayırın. Seçtiğiniz kanalları WAV olarak kaydedin veya StemDeck ya da Audacity’ye gönderin. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/tr/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/tr/macos.html#stem-separation)

## İndirmeler

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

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

Sağ üstteki dişli simgesini seçin. Ayarlar başlığında OpenCC 1.2.2 görünür.

- Arayüz dilini seçin veya ana uygulamanın ya da sistemin dilini kullanın. Görünüm sistemi izler.
- Otomatik, Hugging Face veya ModelScope’u seçin. Her model klasörü kendi kaynağını hatırlar. Yeni klasörler Otomatik ile başlar.
- Model klasörünü seçip OpenCC’yi yeniden açın. Mevcut dosyalar yerinde kalır. Boş bir klasör, modellerin ve medya araçlarının yeniden indirilmesini gerektirebilir.
- Yeni altyazı dosyası kaydederken açılacak klasörü seçin. Değişiklik hemen uygulanır. Varsayılan klasöre dönebilirsiniz.

Ayarlardan ses ve video indirme klasörünü değiştirebilir veya doğrudan açabilirsiniz.

## Sorun giderme

Hedef yoksa bağlantıyı ve dosya yolunu kontrol edin. Buzz’a göndermek için Buzz geçmişi penceresini açın. Ayrı SRT kullanabilir ya da yeni hedef için yeniden oluşturabilirsiniz.

## Modeller ve performans

- **Konuşma tanıma** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Altyazı çevirisi** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64, CPU ve NVIDIA CUDA’yı destekler. Apple Silicon, Metal kullanır. Tablolar model seçeneklerini, özgün çıkarım motorlarını, girdileri, süreleri ve yeniden üretim komutlarını gösterir. [Modeller ve ölçümler](../benchmarks.md)

Model ağırlıkları ilk kullanımda indirilebilir.

| Modeller ve performans · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

Modelleri indirmeden yayımlanan ölçümleri doğrulamak için depo kökünde şu komutları çalıştırın.

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### Yedi kanalı ayırmak için kendi eğittiğimiz BS-RoFormer

B400’ü ana vokal, geri vokal, gitar, davul, bas, piyano ve diğer enstrümanları tek geçişte ayırması için eğittik. OpenCC’nin en küçük ve en hızlı yedi kanallı modelidir. Windows için FP32 ağırlıkları 206,4 MB boyutundadır. Ölçülen hız Windows CPU’da gerçek zamanın 5,0 katı, CUDA’da 7,3 katı, Apple M5 Metal’de 17,3 katıdır. [Ayırma performansı ölçümleri](../../README.md#in-house-bs-roformer--seven-stem-separation)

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
