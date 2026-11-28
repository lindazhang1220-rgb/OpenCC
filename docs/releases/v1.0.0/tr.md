# OpenCC 1.0.0

OpenCC, medya dosyalarındaki konuşmayı cihazınızda metne dönüştürür ve altyazıları çevirir. Sayfa başına 20 altyazıyı önizleyebilir ve bir zaman koduna doğrudan gidebilirsiniz. Seçilen altyazı parçasının tamamı herhangi bir sayfadan gönderilebilir veya kaydedilebilir.

[English](../../../RELEASE-v1.0.0.md)

## İndirmeler

Önce ana uygulamayı kendi yayıncısından yükleyin. Ardından eklentiyi eklemek için OpenCC yükleyicisini indirin. Yükleyici yalnızca OpenCC bileşenlerini içerir.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- SHA-256 · `SHA256SUMS.txt`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.2–1.4.5 · Önce özgün Buzz uygulamasını kurun, ardından yerel OpenCC bağlantısını ayarlayın.

Apple Silicon yükleyicisi macOS 15 veya üstünü gerektirir. İsteğe bağlı indirilen bazı çıkarım kitaplıkları macOS 26 veya üstünü gerektirir.

## Kurulum ve kullanım

1. Ana uygulamayı kapatın, OpenCC yükleyicisini açın ve yönergeleri izleyin.
2. Medya dosyasını seçin, işlemi başlatın ve sonucu önizleyin. Subtitle Edit’te sonucu etkin düzenleyiciye gönderip işlemi geri alabilir veya ayrı kaydedebilirsiniz. AutoSubs’ta ilk pencereye ya da transkripsiyon geçmişine dönün.
3. Eklentiyi kaldırmak için Windows’ta OpenCC bakım aracını, macOS’te yükleyiciyi kullanarak ana uygulamayı geri yükleyin. Altyazılar ve model önbelleği korunur.

## Modeller ve performans

- **Konuşma tanıma** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **Altyazı çevirisi** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64, CPU ve NVIDIA CUDA’yı destekler. Apple Silicon, Metal kullanır. Tablolar model seçeneklerini, özgün çıkarım motorlarını, girdileri, süreleri ve yeniden üretim komutlarını gösterir. [Modeller ve ölçümler](../../benchmarks.md)

## Kaynak kodu ve lisanslar

OpenCC’nin kendi kodu Apache-2.0 lisanslıdır. Ana uygulamalar, bağımlılıklar ve model ağırlıkları kendi koşullarını korur. [Derleme yönergeleri](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [Üçüncü taraf bildirimleri](../../../THIRD_PARTY_NOTICES.md) · [Model koşulları](../../../MODEL-WEIGHTS.md)

