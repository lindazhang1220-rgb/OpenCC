# OpenCC 1.0.0

ينسخ OpenCC الكلام من ملفات الوسائط ويترجم الترجمة النصية على جهازك. تعرض المعاينة 20 عنصرًا في كل صفحة ويمكن الانتقال مباشرة إلى رمز زمني. يمكنك إرسال مسار الترجمة المحدد كاملًا أو حفظه من أي صفحة.

[English](../../../RELEASE-v1.0.0.md)

## التنزيلات

ثبّت التطبيق المضيف من ناشره أولًا، ثم نزّل مثبّت OpenCC لإضافة المكوّن الإضافي. يحتوي المثبّت على مكوّنات OpenCC فقط.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases)

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · ثبّت تطبيق Buzz الأصلي أولًا، ثم استخدم اتصال OpenCC المحلي.

Apple Silicon · [macOS 26 · Metal](../../macos-requirements.md)

## التثبيت والاستخدام

1. أغلق التطبيق المضيف، ثم افتح مُثبّت OpenCC واتبع خطوات الإعداد.
2. اختر ملف الوسائط وابدأ المعالجة وراجع المعاينة. في Subtitle Edit، أرسل النتيجة إلى المحرر الحالي، ويمكنك التراجع أو حفظ نسخة. في AutoSubs، أعد النتيجة إلى النافذة الأصلية أو السجل.
3. لإزالة الإضافة، أعد التطبيق المضيف إلى حالته السابقة باستخدام أداة صيانة OpenCC على Windows أو برنامج التثبيت على macOS. تُحفظ الترجمات النصية والنماذج المخزنة مؤقتًا.

## النماذج والأداء

- **التعرّف على الكلام** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **ترجمة الترجمة النصية** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

يدعم Windows x64 المعالج المركزي وNVIDIA CUDA، ويستخدم Apple Silicon تقنية Metal. تبيّن الجداول أوضاع التشغيل المتاحة لكل نموذج ومحرك الاستدلال الأصلي والمدخلات والأزمنة وأوامر إعادة القياس. [النماذج وقياسات الأداء](../../benchmarks.md)

## الشيفرة المصدرية والتراخيص

تخضع شيفرة OpenCC الأصلية لترخيص Apache-2.0. وتحتفظ التطبيقات المضيفة والتبعيات وأوزان النماذج بشروطها الخاصة. [تعليمات البناء](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [إشعارات الجهات الخارجية](../../../THIRD_PARTY_NOTICES.md) · [شروط استخدام النماذج](../../../MODEL-WEIGHTS.md)
