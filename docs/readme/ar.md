# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · **العربية** · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC تطبيق مكتبي يحوّل الكلام إلى ترجمة نصية مؤقتة. يمكنك تشغيله مباشرة أو من تطبيق تحرير أو تشغيل متوافق. تُعالج الملفات المحلية على جهازك بعد تنزيل النماذج المطلوبة.

**شاهد مقدمة OpenCC في 59 ثانية**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/ar/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ar/macos.html) · [OpenCC 1.2.2 دليل المستخدم](https://lindazhang1220-rgb.github.io/OpenCC/ar/)

## تسريع الاستدلال على معالج Windows

على معالج Intel Core i7-14700KF نفسه، خفّض OpenCC معامل الزمن الحقيقي (RTF) للاستدلال الأصلي بنسبة 47.20% إلى 70.83% في عشرة إعدادات محسّنة للتعرّف على الكلام مقارنة بمحركاتها الأصلية. وفي الترجمة على المعالج المركزي، انخفض المعامل بنسبة 22.89% مع HY-MT2 1.8B و21.87% مع Index-Translate 2B.

| النموذج | الواجهة الخلفية | المحرك الأصلي | RTF الأصلي | RTF في OpenCC | تحسّن RTF |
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

عند استخدام المدخل نفسه، تعني القيمة الأقل لمعامل RTF استدلالًا أسرع. يُقاس وقت تحميل النموذج بشكل منفصل. [النتائج الكاملة وطريقة القياس](../benchmarks.md)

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

## الجديد

**[1.2.2](../RELEASE-v1.2.2.md)** · **ترجمة نصية ثنائية اللغة**. اختر النسخ مع الترجمة، ثم اختر عرض النص باللغتين في محتوى النتيجة. يظهر النص الأصلي وترجمته في الفترة الزمنية نفسها. أرسل النتيجة إلى النافذة المطلوبة أو احفظ ملف SRT جديدًا.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="ترجمة نصية ثنائية اللغة">

**[1.2.1](../RELEASE-v1.2.1.md)** افصل الصوت من ملف محلي أو رابط مدعوم إلى سبعة مسارات باستخدام B400 أو B62 أو Ensemble. صدّر المسارات المختارة بصيغة WAV أو أرسلها إلى StemDeck أو Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ar/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ar/macos.html#stem-separation)

## التنزيلات

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

## التثبيت

عند فتح مُثبّت OpenCC، اختر لغة التثبيت. تُحدّد لغة النظام تلقائيًا إذا كانت متاحة.

### Windows x64

شغّل ملف EXE على Windows x64. بعد التثبيت افتح OpenCC من قائمة Start أو من التطبيق المتوافق.

### macOS 26 · Apple Silicon

على Mac بشريحة Apple يعمل بنظام macOS 26، افتح ملف arm64 DMG ثم OpenCC Setup. بعد التثبيت افتح OpenCC من Applications.

**Open Anyway**

جرّب فتح التطبيق مرة واحدة، ثم اختر Done إذا منعه macOS. افتح قائمة Apple ← System Settings ← Privacy & Security، وانتقل إلى Security. اضغط Open Anyway بجوار OpenCC Setup أو OpenCC ثم أكّد. إذا طلب النظام المصادقة، أدخل كلمة مرور تسجيل الدخول إلى Mac في نافذة macOS، ثم اضغط OK. إذا اختفى الزر، جرّب فتح التطبيق مرة أخرى.

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## إنشاء الترجمة النصية

تتراوح درجات الدقة والسرعة بين 0 و5. يعرض التطبيق الدرجات بمنزلتين عشريتين.

اختر ملفاً محلياً أو ألصق رابطاً مدعوماً. تحقق من لغة الكلام والنموذج المقترح ونجوم الجودة والسرعة، ثم انقر Generate. تظهر أسماء الموارد الجاري تنزيلها. بعد تجهيز الموارد يمكنك معالجة الملفات المحلية دون اتصال.

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## الإرسال والحفظ

اختر Receiving window أعلى قائمة الترجمة ثم Send to host. تُحدّد نافذة المصدر مسبقاً عند الفتح منها. وإلا افتح في التطبيق المستقبِل الملف نفسه بالمسار نفسه، بما في ذلك ملف الرابط الذي نزّله OpenCC. لحفظ SRT مستقل استخدم Save as a new subtitle file. عند استخدام رابط، انسخ مسار الملف الذي تم تنزيله من قسم الوسائط المدخلة وافتح الملف نفسه في التطبيق المضيف.

![OpenCC · معاينة النص وتوقيتاته](../screenshots/opencc-1.1.0-result-preview.png)

## الاستخدام في تطبيق آخر

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ar/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ar/macos.html#autosubs)

افتح الوسائط واضغط OpenCC في الشريط العلوي. أرسل إلى النافذة الأصلية واحفظ ثم افتح النتيجة من السجل.

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ar/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ar/macos.html#subtitle-edit)

افتح الفيديو واختر أمر OpenCC في القائمة العلوية. أرسل إلى المستند الأصلي، راجع السطور ثم احفظ SRT وافتحه مجدداً.

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ar/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ar/macos.html#buzz)

اضغط OpenCC في شريط الأدوات واختر الملف عند الحاجة. أرسل واحفظ في سجل Buzz ثم انقر على الإدخال مرتين. صدّر SRT عند الحاجة.

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ar/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ar/macos.html#aegisub)

افتح الفيديو عبر Video → Open Video ثم قائمة OpenCC. أرسل إلى المستند الحالي واحفظ ASS وافتحه من جديد.

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ar/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ar/macos.html#vlc)

ابدأ من قائمة OpenCC. شغّل مقطعاً بعد الإرسال لرؤية النص. عند إعادة فتح الفيديو، حمّل SRT المحفوظ من قائمة الترجمة عند الحاجة.

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ar/windows.html#potplayer)

انقر بزر الفأرة الأيمن واختر Subtitles → Subtitle Searching → Search Subtitles on OpenCC. أرسل وتحقق أثناء التشغيل. أعد الفتح مع SRT المحفوظ.

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ar/macos.html#iina)

استخدم قائمة OpenCC وأرسل النتيجة ثم تحقق من النص أثناء التشغيل. أعد فتح الفيديو نفسه لاستعادة المسار أو صدّر SRT مستقلاً.

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ar/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ar/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ar/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ar/macos.html#stem-separation)

## إعدادات OpenCC

اضغط رمز الترس أعلى يمين OpenCC. يعرض عنوان الإعدادات OpenCC 1.2.2.

- اختر لغة الواجهة أو اتبع لغة التطبيق المضيف أو النظام. يتبع المظهر إعداد النظام.
- اختر تلقائي أو Hugging Face أو ModelScope. يحفظ كل مجلد نماذج مصدره، ويبدأ المجلد الجديد على تلقائي.
- اختر مجلد النماذج وأعد فتح OpenCC. تبقى الملفات في مجلدها السابق. قد يتطلب المجلد الفارغ تنزيل النماذج وأدوات الوسائط مجدداً.
- اختر مجلد بدء حفظ الترجمة النصية في ملف جديد. يسري الإعداد فوراً. استخدم الخيار الافتراضي لاستعادة المجلد الافتراضي.

من الإعدادات يمكنك اختيار مجلد تنزيل ملفات الصوت والفيديو أو فتحه مباشرة.

## حل المشكلات

إذا غابت النافذة فتحقق من التكامل والمسار. للإرسال إلى Buzz، افتح نافذة السجل فيه. يمكنك أيضاً تصدير SRT أو إنشاء نتيجة جديدة لنافذة أخرى.

## النماذج والأداء

- **التعرّف على الكلام** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **ترجمة الترجمة النصية** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

يدعم Windows x64 المعالج المركزي وNVIDIA CUDA، ويستخدم Apple Silicon تقنية Metal. تبيّن الجداول أوضاع التشغيل المتاحة لكل نموذج ومحرك الاستدلال الأصلي والمدخلات والأزمنة وأوامر إعادة القياس. [النماذج وقياسات الأداء](../benchmarks.md)

يمكن تنزيل أوزان النموذج عند استخدامه لأول مرة.

| النماذج والأداء · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

للتحقق من الأرقام المنشورة من دون تنزيل النماذج، شغّل الأوامر التالية من جذر المستودع.

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### نموذج BS-RoFormer مدرّب داخليًا لفصل سبعة مسارات

درّبنا B400 لفصل الغناء الرئيسي والغناء المساند والغيتار والطبول والباس والبيانو والآلات الأخرى في مرور واحد. وهو أصغر وأسرع نموذج بسبعة مسارات في OpenCC. حجم أوزان FP32 لنظام Windows هو 206.4 ميغابايت. بلغت سرعة الفصل المقاسة 5.0 أضعاف الزمن الحقيقي على معالج Windows، و7.3 على CUDA، و17.3 على Apple M5 Metal. [قياسات أداء الفصل](../../README.md#in-house-bs-roformer--seven-stem-separation)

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/)

## الشيفرة المصدرية والتراخيص

تخضع شيفرة OpenCC الأصلية لترخيص Apache-2.0. وتحتفظ التطبيقات المضيفة والتبعيات وأوزان النماذج بشروطها الخاصة. [تعليمات البناء](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [إشعارات الجهات الخارجية](../../THIRD_PARTY_NOTICES.md) · [شروط استخدام النماذج](../../MODEL-WEIGHTS.md)
