# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · **Türkçe** · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC zaman kodlu altyazılar oluşturan bir masaüstü uygulamasıdır. Doğrudan veya uyumlu bir düzenleyici ya da oynatıcıdan açabilirsiniz. Modeller indirildikten sonra yerel dosyalar cihazınızda işlenir.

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

## Windows’ta CPU hızlandırması

Aynı Intel Core i7-14700KF üzerinde OpenCC, on optimize edilmiş konuşma tanıma yapılandırmasında yerel çıkarım RTF’sini özgün motorlara göre %47,20–70,83 düşürdü. CPU ile çeviride RTF, HY-MT2 1.8B için %22,89, Index-Translate 2B için %21,87 düştü.

| Model | Arka uç | Özgün motor | Özgün RTF | OpenCC RTF | RTF iyileşmesi |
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

Aynı girdi için düşük RTF, çıkarımın daha hızlı olduğunu gösterir. Model yükleme süresi ayrı ölçülür. [Tüm performans sonuçları ve ölçüm yöntemi](../benchmarks.md)

## İndirmeler

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## Kurulum

### Windows x64

Windows x64’te EXE’yi çalıştırın. Kurulumdan sonra OpenCC’yi Başlat menüsünden veya uyumlu bir uygulamadan açın.

### macOS 26 · Apple Silicon

Apple çipli ve macOS 26 kullanan Mac’te arm64 DMG’yi, ardından OpenCC Setup’ı açın. Kurulumdan sonra OpenCC’yi Uygulamalar’dan açın.

Kurulum yüklü uygulamaları bulur. İstendiğinde çalışmanızı kaydedip uygulamaları kapatın. Daha sonra uygulama eklemek için Scan for hosts kullanın.

**Open Anyway** · Önce uygulamayı açmayı deneyin. macOS engellerse uyarıyı Bitti ile kapatın. Apple menüsü → Sistem Ayarları → Gizlilik ve Güvenlik yolunu açıp Güvenlik’e inin. OpenCC Setup veya OpenCC yanındaki Yine de Aç’a tıklayıp onaylayın. İstenirse macOS penceresine Mac oturum açma parolanızı yazıp Tamam’a tıklayın. Düğme görünmezse uygulamayı yeniden açmayı deneyin. [Apple Support](https://support.apple.com/en-us/102445)

## Altyazı oluşturma

Yerel dosya seçin ya da desteklenen bağlantıyı yapıştırın. Konuşma dilini, önerilen modeli ve kalite ile hız yıldızlarını kontrol edip Generate’e tıklayın. İndirilen kaynak ekranda görünür. Kaynaklar hazırsa yerel dosyalar çevrimdışı işlenir.

## Gönderme ve kaydetme

Listenin üstündeki Receiving window ile hedefi seçip Send to host’a tıklayın. Uygulamadan başlatınca kaynak pencere seçilir. Aksi durumda alıcı, bağlantıdan indirilen dosya dahil olmak üzere birebir aynı dosya yolunu açmalıdır. Ayrı bir SRT için Save as a new subtitle file kullanın. URL kullandığınızda girdi medyası bölümündeki indirilmiş dosya yolunu kopyalayın ve aynı dosyayı alıcı uygulamada açın.

![OpenCC 1.1.0 · Metin ve zaman kodu önizlemesi](../screenshots/opencc-1.1.0-result-preview.png)

## Başka uygulamalarda kullanım

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[Kullanım kılavuzu · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## Sorun giderme

Hedef yoksa bağlantıyı ve dosya yolunu kontrol edin. Buzz’a göndermek için Buzz geçmişi penceresini açın. Ayrı SRT kullanabilir ya da yeni hedef için yeniden oluşturabilirsiniz.

## Modeller ve performans

- **Konuşma tanıma** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Altyazı çevirisi** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64, CPU ve NVIDIA CUDA’yı destekler. Apple Silicon, Metal kullanır. Tablolar model seçeneklerini, özgün çıkarım motorlarını, girdileri, süreleri ve yeniden üretim komutlarını gösterir. [Modeller ve ölçümler](../benchmarks.md)

Model ağırlıkları ilk kullanımda indirilebilir.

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [Türkçe](../releases/v1.0.0/tr.md)

## Kaynak kodu ve lisanslar

OpenCC’nin kendi kodu Apache-2.0 lisanslıdır. Ana uygulamalar, bağımlılıklar ve model ağırlıkları kendi koşullarını korur. [Derleme yönergeleri](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [Üçüncü taraf bildirimleri](../../THIRD_PARTY_NOTICES.md) · [Model koşulları](../../MODEL-WEIGHTS.md)
