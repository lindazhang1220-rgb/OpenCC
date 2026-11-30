# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · **Türkçe** · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**Windows CPU’sunda hızlandırılmış yerel konuşma tanıma ve altyazı çevirisi.**

OpenCC, yerel modelleri AutoSubs, Subtitle Edit ve Buzz’a ekler. Ayrı bir GPU’su olmayan bir Windows bilgisayarda altyazı oluşturabilir ve çevirebilirsiniz.

OpenCC, medya dosyalarındaki konuşmayı cihazınızda metne dönüştürür ve altyazıları çevirir. Sayfa başına 20 altyazıyı önizleyebilir ve bir zaman koduna doğrudan gidebilirsiniz. Seçilen altyazı parçasının tamamı herhangi bir sayfadan gönderilebilir veya kaydedilebilir.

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

Önce ana uygulamayı kendi yayıncısından yükleyin. Ardından eklentiyi eklemek için OpenCC yükleyicisini indirin. Yükleyici yalnızca OpenCC bileşenlerini içerir.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · Önce özgün Buzz uygulamasını kurun, ardından yerel OpenCC bağlantısını ayarlayın.

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[Sürüm indirmeleri](https://github.com/lindazhang1220-rgb/OpenCC/releases) · Yükleyicilerin SHA-256 sağlama toplamları sürüm sayfasındadır.

## Kurulum ve kullanım

1. Ana uygulamayı kapatın, OpenCC yükleyicisini açın ve yönergeleri izleyin.
2. Medya dosyasını seçin, işlemi başlatın ve sonucu önizleyin. Subtitle Edit’te sonucu etkin düzenleyiciye gönderip işlemi geri alabilir veya ayrı kaydedebilirsiniz. AutoSubs’ta ilk pencereye ya da transkripsiyon geçmişine dönün.
3. Eklentiyi kaldırmak için Windows’ta OpenCC bakım aracını, macOS’te yükleyiciyi kullanarak ana uygulamayı geri yükleyin. Altyazılar ve model önbelleği korunur.

Buzz 1.4.5’te araç çubuğundan OpenCC’yi açıp sonucu Buzz geçmişine kaydedin. Buzz 1.4.3–1.4.4 yerel bağlantı kullanır. [Buzz](../../integrations/buzz-local/)

## Ekran görüntüleri

![Tanıma ve çeviri ayarları](../screenshots/opencc-model-selection.png)

![Altyazı önizlemesi](../screenshots/opencc-subtitle-preview.png)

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
