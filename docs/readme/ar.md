# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · **العربية** · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**تعرّف محلي على الكلام وترجمة محلية للترجمة النصية بتسريع على المعالج المركزي في Windows.**

يضيف OpenCC نماذج محلية إلى AutoSubs وSubtitle Edit وBuzz. يمكنك إنشاء الترجمات النصية وترجمتها على حاسوب Windows من دون بطاقة رسومات منفصلة.

ينسخ OpenCC الكلام من ملفات الوسائط ويترجم الترجمة النصية على جهازك. تعرض المعاينة 20 عنصرًا في كل صفحة ويمكن الانتقال مباشرة إلى رمز زمني. يمكنك إرسال مسار الترجمة المحدد كاملًا أو حفظه من أي صفحة.

## تسريع الاستدلال على معالج Windows

على معالج Intel Core i7-14700KF نفسه، خفّض OpenCC معامل الزمن الحقيقي (RTF) للاستدلال الأصلي بنسبة 47.20% إلى 70.83% في عشرة إعدادات محسّنة للتعرّف على الكلام مقارنة بمحركاتها الأصلية. وفي الترجمة على المعالج المركزي، انخفض المعامل بنسبة 22.89% مع HY-MT2 1.8B و21.87% مع Index-Translate 2B.

| النموذج | الواجهة الخلفية | المحرك الأصلي | RTF الأصلي | RTF في OpenCC | تحسّن RTF |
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

عند استخدام المدخل نفسه، تعني القيمة الأقل لمعامل RTF استدلالًا أسرع. يُقاس وقت تحميل النموذج بشكل منفصل. [النتائج الكاملة وطريقة القياس](../benchmarks.md)

## التنزيلات

ثبّت التطبيق المضيف من ناشره أولًا، ثم نزّل مثبّت OpenCC لإضافة المكوّن الإضافي. يحتوي المثبّت على مكوّنات OpenCC فقط.

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · ثبّت تطبيق Buzz الأصلي أولًا، ثم استخدم اتصال OpenCC المحلي.

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[تنزيلات الإصدار](https://github.com/lindazhang1220-rgb/OpenCC/releases) · تجد قيم التحقق SHA-256 للمثبّتات في صفحة الإصدار.

## التثبيت والاستخدام

1. أغلق التطبيق المضيف، ثم افتح مُثبّت OpenCC واتبع خطوات الإعداد.
2. اختر ملف الوسائط وابدأ المعالجة وراجع المعاينة. في Subtitle Edit، أرسل النتيجة إلى المحرر الحالي، ويمكنك التراجع أو حفظ نسخة. في AutoSubs، أعد النتيجة إلى النافذة الأصلية أو السجل.
3. لإزالة الإضافة، أعد التطبيق المضيف إلى حالته السابقة باستخدام أداة صيانة OpenCC على Windows أو برنامج التثبيت على macOS. تُحفظ الترجمات النصية والنماذج المخزنة مؤقتًا.

في Buzz 1.4.5، افتح OpenCC من شريط الأدوات واحفظ النتيجة في سجل Buzz. يستخدم Buzz 1.4.3–1.4.4 اتصالًا محليًا. [Buzz](../../integrations/buzz-local/)

## لقطات الشاشة

![إعدادات التعرّف والترجمة](../screenshots/opencc-model-selection.png)

![معاينة الترجمة النصية](../screenshots/opencc-subtitle-preview.png)

## النماذج والأداء

- **التعرّف على الكلام** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **ترجمة الترجمة النصية** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

يدعم Windows x64 المعالج المركزي وNVIDIA CUDA، ويستخدم Apple Silicon تقنية Metal. تبيّن الجداول أوضاع التشغيل المتاحة لكل نموذج ومحرك الاستدلال الأصلي والمدخلات والأزمنة وأوامر إعادة القياس. [النماذج وقياسات الأداء](../benchmarks.md)

يمكن تنزيل أوزان النموذج عند استخدامه لأول مرة.

## بناء الواجهة

ابنِ واجهة OpenCC على النظام المستهدف. يُوزَّع محرك الاستدلال في مكتبات SDK مُصرَّفة مسبقًا.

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [العربية](../releases/v1.0.0/ar.md)

## الشيفرة المصدرية والتراخيص

تخضع شيفرة OpenCC الأصلية لترخيص Apache-2.0. وتحتفظ التطبيقات المضيفة والتبعيات وأوزان النماذج بشروطها الخاصة. [تعليمات البناء](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [إشعارات الجهات الخارجية](../../THIRD_PARTY_NOTICES.md) · [شروط استخدام النماذج](../../MODEL-WEIGHTS.md)
