# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · **العربية** · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC تطبيق مكتبي يحوّل الكلام إلى ترجمة نصية مؤقتة. يمكنك تشغيله مباشرة أو من تطبيق تحرير أو تشغيل متوافق. تُعالج الملفات المحلية على جهازك بعد تنزيل النماذج المطلوبة.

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

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## التثبيت

### Windows x64

شغّل ملف EXE على Windows x64. بعد التثبيت افتح OpenCC من قائمة Start أو من التطبيق المتوافق.

### macOS 26 · Apple Silicon

على Mac بشريحة Apple يعمل بنظام macOS 26، افتح ملف arm64 DMG ثم OpenCC Setup. بعد التثبيت افتح OpenCC من Applications.

يكتشف Setup التطبيقات المثبّتة. احفظ عملك وأغلق التطبيقات عندما يُطلب منك ذلك. إذا أضفت تطبيقًا لاحقًا، استخدم Scan for hosts.‏

**Open Anyway** · جرّب فتح التطبيق مرة واحدة، ثم اختر Done إذا منعه macOS. افتح قائمة Apple ← System Settings ← Privacy & Security، وانتقل إلى Security. اضغط Open Anyway بجوار OpenCC Setup أو OpenCC ثم أكّد. إذا طلب النظام المصادقة، أدخل كلمة مرور تسجيل الدخول إلى Mac في نافذة macOS، ثم اضغط OK. إذا اختفى الزر، جرّب فتح التطبيق مرة أخرى. [Apple Support](https://support.apple.com/en-us/102445)

## إنشاء الترجمة النصية

اختر ملفاً محلياً أو ألصق رابطاً مدعوماً. تحقق من لغة الكلام والنموذج المقترح ونجوم الجودة والسرعة، ثم انقر Generate. تظهر أسماء الموارد الجاري تنزيلها. بعد تجهيز الموارد يمكنك معالجة الملفات المحلية دون اتصال.

## الإرسال والحفظ

اختر Receiving window أعلى قائمة الترجمة ثم Send to host. تُحدّد نافذة المصدر مسبقاً عند الفتح منها. وإلا افتح في التطبيق المستقبِل الملف نفسه بالمسار نفسه، بما في ذلك ملف الرابط الذي نزّله OpenCC. لحفظ SRT مستقل استخدم Save as a new subtitle file. عند استخدام رابط، انسخ مسار الملف الذي تم تنزيله من قسم الوسائط المدخلة وافتح الملف نفسه في التطبيق المضيف.

![OpenCC 1.1.0 · معاينة النص وتوقيتاته](../screenshots/opencc-1.1.0-result-preview.png)

## الاستخدام في تطبيق آخر

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[دليل المستخدم · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## حل المشكلات

إذا غابت النافذة فتحقق من التكامل والمسار. للإرسال إلى Buzz، افتح نافذة السجل فيه. يمكنك أيضاً تصدير SRT أو إنشاء نتيجة جديدة لنافذة أخرى.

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
