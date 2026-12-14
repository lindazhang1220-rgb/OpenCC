# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · **العربية** · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
اختر OpenCC للملفات أو OpenCC Live للترجمة النصية المباشرة والإملاء والاجتماعات. أنهِ المهمة وارجع إلى الصفحة الرئيسية للتبديل.

- **[OpenCC · معالجة الملفات محليًا](#opencc-offline)** — أنشئ ترجمات نصية موقّتة وترجمها أو افصل الصوت إلى سبعة مسارات من الملفات والروابط المدعومة.
- **[OpenCC Live](#opencc-live)** — الصوت والفيديو · الإملاء عند المؤشر · تفريغ الاجتماعات

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/ar/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ar/macos.html) · [OpenCC 1.3.0 دليل المستخدم](https://lindazhang1220-rgb.github.io/OpenCC/ar/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="شاهد الفيديو التعريفي بـ OpenCC" width="480">
</a>

[شاهد الفيديو التعريفي بـ OpenCC](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · معالجة الملفات محليًا

أنشئ ترجمات نصية موقّتة وترجمها أو افصل الصوت إلى سبعة مسارات من الملفات والروابط المدعومة.


سرعة المعالجة المحلية نسبة إلى الزمن الحقيقي. **35.5×** تعني معالجة 35.5 ثانية من الصوت خلال ثانية واحدة من الاستدلال الأصلي. تستخدم اختبارات Windows معالج i7-14700KF وبطاقة RTX 4090، ويستخدم Mac شريحة Apple M5.

### التعرّف على الكلام

| النموذج | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Qwen3-ASR 0.6B | **12.6×** | 47.8× | 23.2× |
| Qwen3-ASR 1.7B | **9.2×** | 34.9× | 11.8× |
| Orukeet | **67.2×** | 77.7× | 78.9× |
| Whisper large-v3 | **2.3×** | 21.3× | 8.1× |
| Whisper large-v3-turbo | **8.6×** | 39.4× | 23.3× |
| Canary 1B v2 | **27.4×** | 27.8× | 36.8× |
| Cohere general | **20.2×** | 23.1× | 46.6× |
| Cohere Arabic | **14.7×** | 33.1× | 41.9× |
| SenseVoice-Small | **99.2×** | — | — |
| GigaAM v3 | **90.0×** | 82.5× | 207.4× |
| Fun-ASR-Nano | **11.4×** | — | — |
| Parakeet TDT 0.6B v3 | **56.9×** | 82.4× | 65.8× |
| Rumble-2-Flash 0.5B | **35.5×** | 139.2× | 64.7× |
| Fluid Speech Pro | **28.4×** | 322.0× | 220.5× |
| Hojo ASR v1.5 | **2.4×** | 42.6× | 6.1× |

### الترجمة المباشرة للكلام

| النموذج | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3.0×** | 39.1× | 6.4× |
| Index-Echo S2TT 9B | **0.82×** | 12.6× | 2.0× |

### ترجمة النصوص الموقّتة

| النموذج | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Translate 2B | **6.0×** | 45.6× | 18.7× |
| Index-Translate 9B | **1.9×** | 30.6× | 7.3× |
| Hy-MT2 1.8B | **6.6×** | 46.9× | 19.7× |
| Hy-MT2 7B | **1.2×** | 22.9× | 5.3× |
| TranslateGemma 4B | — | 33.0× | 9.2× |
| TranslateGemma 12B | — | 21.4× | 4.3× |
| Hy-MT3 1.8B | **7.0×** | 65.4× | 15.1× |
| Hy-MT3 7B | **1.9×** | 29.5× | 4.2× |
| PLaMo 3 Translate 0.8B | **17.7×** | 145.7× | 35.1× |
| PLaMo 3 Translate 2B | **5.7×** | 74.8× | 12.7× |
| Index-NativeLong 9B v1.1 | **1.2×** | 24.9× | 3.2× |

### فصل المسارات

| النموذج | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7.8×** | 25.1× | 16.0× |
| B62 | **2.4×** | 19.6× | 3.3× |
| BS-Karaoke + BS-SW | **0.92×** | 10.4× | 2.1× |

تشير — إلى عدم نشر قياس. تعتمد ترجمة النصوص الموقّتة على مدتها الزمنية الأصلية.

[المدخلات وطريقة القياس ومقارنة المحركات](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · النص المباشر والإملاء والاجتماعات

اختر اللغة والجهاز. يمكنك تغيير النموذج المقترح. يُنزّل التطبيق الملفات الناقصة عند البدء. لكل مساحة عمل إعدادات مستقلة لمصدر التنزيل.

- **الصوت والفيديو** — اختر التطبيق قبل التشغيل أو أثناءه وفعّل النص المباشر. يشمل صوت النظام التطبيقات الأخرى والتنبيهات أيضًا. افتراضيًا لا يُحفظ الصوت أو النص عند الإيقاف.
- **الإملاء عند المؤشر** — حدّد الميكروفون والاختصار. ضع المؤشر في حقل الكتابة واضغط باستمرار أثناء الكلام. ارفع يدك لإدراج النص النهائي مرة واحدة. في وضع التبديل اضغط مجددًا للإنهاء. يلغي Esc الإدخال.
- **تفريغ الاجتماعات** — اختر تطبيق الاجتماع والميكروفون لتسجيل الطرفين دون تكرار المصدر. ابدأ بعد موافقة المشاركين. أوقف التسجيل ثم احفظ ملفي MP3 وSRT. للفيديو فعّل التسجيل قبل البدء.

اسمح باستخدام الميكروفون. في macOS اسمح أيضًا بتسجيل صوت النظام وامنح إذن تسهيلات الاستخدام لإدراج النص.

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/ar/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ar/macos.html#live) · [البيانات وطريقة القياس](../live-performance.md)

### النص على الشاشة

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — لم يتزايد التأخر باستمرار في الدقائق الخمس الأخيرة.

تأخر ظهور نهايات الجمل المتطابقة عند التشغيل بالسرعة العادية (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### أول نص / النص النهائي / سرعة المعالجة

وسيط تأخر المحرك بالثواني من بدء الكلام إلى أول نص ومن نهاية الكلام إلى النص النهائي. السرعة هي مدة الصوت مقسومة على زمن المعالجة.

| النموذج | العينة | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* اكتمل نصف المقاطع المتطابقة على الأقل عند نهاية الكلام.

### مقارنة بالنموذج نفسه

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | سرعة المعالجة | CER |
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

## التنزيلات

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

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

## الجديد

**[2.0.0](../RELEASE-v2.0.0.md)** · اختر OpenCC للملفات أو OpenCC Live للترجمة النصية المباشرة والإملاء والاجتماعات. أنهِ المهمة وارجع إلى الصفحة الرئيسية للتبديل.

**[1.3.1](../RELEASE-v1.3.1.md)** · إذا لم تكن هناك أغنية مفتوحة في Studio، فاختر StemDeck · New song في OpenCC وانقر على Send to host. يحفظ StemDeck أغنية جديدة بالمسارات المستلمة ويفتحها.

**[1.3.0](../RELEASE-v1.3.0.md)** · **الترجمة المباشرة للكلام**

افتح ملفًا أو رابطًا مدعومًا واختر النسخ والترجمة. حدّد الصينية لغةً للمصدر واختر Index-Echo S2TT 2B أو 9B نموذجًا للنسخ، ثم حدّد الإنجليزية أو اليابانية أو الإسبانية للترجمة. يتولى Echo المهمتين فيختفي خيار نموذج الترجمة المنفصل.

اختر الترجمة الثنائية اللغة وابدأ المعالجة. راجع كل زوج ثم احفظ ملف SRT أو أرسل النتيجة إلى التطبيق المضيف. يتطابق وقت البداية والنهاية في السطرين.

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ar/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ar/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **ترجمة نصية ثنائية اللغة**. اختر النسخ مع الترجمة، ثم اختر عرض النص باللغتين في محتوى النتيجة. يظهر النص الأصلي وترجمته في الفترة الزمنية نفسها. أرسل النتيجة إلى النافذة المطلوبة أو احفظ ملف SRT جديدًا.

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="ترجمة نصية ثنائية اللغة">

**[1.2.1](../RELEASE-v1.2.1.md)** افصل الصوت من ملف محلي أو رابط مدعوم إلى سبعة مسارات باستخدام B400 أو B62 أو Ensemble. صدّر المسارات المختارة بصيغة WAV أو أرسلها إلى StemDeck أو Audacity. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/ar/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/ar/macos.html#stem-separation)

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

اضغط رمز الترس أعلى يمين OpenCC. يعرض عنوان الإعدادات OpenCC 2.0.0.

- اختر لغة الواجهة أو اتبع لغة التطبيق المضيف أو النظام. يتبع المظهر إعداد النظام.
- اختر تلقائي أو Hugging Face أو ModelScope. يحفظ كل مجلد نماذج مصدره، ويبدأ المجلد الجديد على تلقائي.
- اختر مجلد النماذج وأعد فتح OpenCC. تبقى الملفات في مجلدها السابق. قد يتطلب المجلد الفارغ تنزيل النماذج وأدوات الوسائط مجدداً.
- اختر مجلد بدء حفظ الترجمة النصية في ملف جديد. يسري الإعداد فوراً. استخدم الخيار الافتراضي لاستعادة المجلد الافتراضي.

من الإعدادات يمكنك اختيار مجلد تنزيل ملفات الصوت والفيديو أو فتحه مباشرة.

## حل المشكلات

إذا غابت النافذة فتحقق من التكامل والمسار. للإرسال إلى Buzz، افتح نافذة السجل فيه. يمكنك أيضاً تصدير SRT أو إنشاء نتيجة جديدة لنافذة أخرى.

## النماذج والأداء

- **التعرّف على الكلام** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **ترجمة الترجمة النصية** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

يدعم Windows x64 المعالج المركزي وNVIDIA CUDA، ويستخدم Apple Silicon تقنية Metal. تبيّن الجداول أوضاع التشغيل المتاحة لكل نموذج ومحرك الاستدلال الأصلي والمدخلات والأزمنة وأوامر إعادة القياس. [النماذج وقياسات الأداء](../benchmarks.md)

يمكن تنزيل أوزان النموذج عند استخدامه لأول مرة.

| النماذج والأداء · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[النتائج الكاملة وطريقة القياس](../benchmarks.md)

### نموذج BS-RoFormer مدرّب داخليًا لفصل سبعة مسارات

درّبنا B400 لفصل الغناء الرئيسي والغناء المساند والغيتار والطبول والباس والبيانو والآلات الأخرى في مرور واحد. تُراجع قياسات الإصدارات السابقة باستخدام أدوات قياس أصلية من دون Python. [قياسات أداء الفصل](../benchmarks.md#stem-separation)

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
