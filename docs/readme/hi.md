# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · **हिन्दी** · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
फ़ाइलों के लिए OpenCC और लाइव सबटाइटल, बोलकर लिखने या मीटिंग के लिए OpenCC Live चुनें। बदलने के लिए काम पूरा करके होम पर लौटें।

- **[OpenCC · ऑफ़लाइन काम](#opencc-offline)** — फ़ाइल या समर्थित URL से समय सहित सबटाइटल बनाएँ, अनुवाद करें या ऑडियो को सात ट्रैक में बाँटें।
- **[OpenCC Live](#opencc-live)** — ऑडियो और वीडियो · कर्सर पर बोलकर लिखें · मीटिंग का प्रतिलेखन

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/hi/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/hi/macos.html) · [OpenCC 1.3.0 उपयोगकर्ता मार्गदर्शिका](https://lindazhang1220-rgb.github.io/OpenCC/hi/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="OpenCC का परिचय वीडियो देखें" width="480">
</a>

[OpenCC का परिचय वीडियो देखें](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · ऑफ़लाइन काम

फ़ाइल या समर्थित URL से समय सहित सबटाइटल बनाएँ, अनुवाद करें या ऑडियो को सात ट्रैक में बाँटें।


ऑफ़लाइन प्रोसेसिंग की गति रियल टाइम के गुणक में दी गई है। **35.5×** का मतलब एक सेकंड के नेटिव इन्फ़रेंस में 35.5 सेकंड ऑडियो है। Windows पर i7-14700KF और RTX 4090, Mac पर Apple M5 इस्तेमाल हुए।

### वाक् पहचान

| मॉडल | **Windows CPU** | Windows CUDA | Mac Metal |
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

### बोली का सीधा अनुवाद

| मॉडल | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3.0×** | 39.1× | 6.4× |
| Index-Echo S2TT 9B | **0.82×** | 12.6× | 2.0× |

### उपशीर्षक अनुवाद

| मॉडल | **Windows CPU** | Windows CUDA | Mac Metal |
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

### ऑडियो ट्रैक अलग करना

| मॉडल | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7.8×** | 25.1× | 16.0× |
| B62 | **2.4×** | 19.6× | 3.3× |
| BS-Karaoke + BS-SW | **0.92×** | 10.4× | 2.1× |

— का अर्थ है माप प्रकाशित नहीं है। उपशीर्षक अनुवाद में मूल उपशीर्षकों की समयावधि ली गई है।

[इनपुट, मापन विधि और इंजन तुलना](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · लाइव सबटाइटल, बोलकर लिखना और मीटिंग

भाषा और डिवाइस चुनें। सुझाया गया मॉडल बदल सकते हैं। शुरू करने पर ज़रूरी फ़ाइलें डाउनलोड हो जाती हैं। दोनों मोड में डाउनलोड का स्रोत अलग चुन सकते हैं।

- **ऑडियो और वीडियो** — चलाने से पहले या चलाते समय ऐप चुनकर सबटाइटल चालू करें। सिस्टम ऑडियो में दूसरे ऐप और सूचनाओं की आवाज़ भी आती है। सामान्य सेटिंग में रोकने पर ऑडियो या सबटाइटल सेव नहीं होते।
- **कर्सर पर बोलकर लिखें** — माइक्रोफ़ोन और शॉर्टकट सेट करें। कर्सर लिखने की जगह पर रखें और शॉर्टकट दबाकर बोलें। छोड़ने पर अंतिम पाठ एक बार जुड़ता है। टॉगल मोड में रोकने के लिए फिर दबाएँ। Esc से रद्द करें।
- **मीटिंग का प्रतिलेखन** — दोनों पक्षों की आवाज़ के लिए मीटिंग ऐप और माइक्रोफ़ोन चुनें। एक ही स्रोत दो बार न चुनें। सहमति लेकर शुरू करें। रोकने के बाद MP3 और SRT सेव करें। वीडियो के लिए रिकॉर्डिंग पहले चालू करें।

माइक्रोफ़ोन की अनुमति दें। macOS में सिस्टम ऑडियो रिकॉर्ड करने और पाठ डालने के लिए एक्सेसिबिलिटी की अनुमति भी दें।

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/hi/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/hi/macos.html#live) · [डेटा और विधि](../live-performance.md)

### स्क्रीन पर सबटाइटल

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — आखिरी पाँच मिनट में देरी लगातार नहीं बढ़ी।

सामान्य गति पर मिलान वाले वाक्यों के अंत दिखने में देरी (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### पहला पाठ / अंतिम पाठ / गणना गति

इंजन की देरी का माध्यक सेकंड में है। पहला पाठ बोलना शुरू करने से और अंतिम पाठ बोलना समाप्त करने से मापा जाता है। गति ऑडियो अवधि और गणना समय का अनुपात है।

| मॉडल | नमूना | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* कम से कम आधे मिलान वाले खंडों का पाठ बोलना समाप्त होने तक पक्का हो चुका था।

### एक ही मॉडल की तुलना

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | गणना गति | CER |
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

## डाउनलोड

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

## इंस्टॉल करें

OpenCC सेटअप खुलने पर इंस्टॉलर की भाषा चुनें। उपलब्ध होने पर सिस्टम की भाषा पहले से चुनी रहती है।

### Windows x64

Windows x64 पर EXE चलाएँ। इंस्टॉल होने पर Start मेनू या संगत ऐप से OpenCC खोलें।

### macOS 26 · Apple Silicon

Apple चिप और macOS 26 वाले Mac पर arm64 DMG खोलें, फिर OpenCC Setup खोलें। इंस्टॉल होने पर Applications से OpenCC खोलें।

**Open Anyway**

पहले ऐप खोलने की कोशिश करें। macOS रोक दे तो Done से संदेश बंद करें। Apple मेनू → System Settings → Privacy & Security में जाकर Security तक स्क्रॉल करें। OpenCC Setup या OpenCC के पास Open Anyway चुनकर पुष्टि करें। macOS पूछे तो सिस्टम डायलॉग में अपना Mac लॉगिन पासवर्ड डालकर OK दबाएँ। बटन न मिले तो ऐप फिर खोलने की कोशिश करें।

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## उपशीर्षक बनाएँ

सटीकता और गति के अंक 0 से 5 तक होते हैं। अंक दशमलव के बाद दो अंकों में दिखते हैं।

स्थानीय फ़ाइल चुनें या समर्थित URL पेस्ट करें। बोली जाने वाली भाषा, सुझाया मॉडल और गुणवत्ता व गति की रेटिंग देखकर Generate दबाएँ। डाउनलोड का नाम प्रगति में दिखता है। संसाधन मिलने के बाद स्थानीय फ़ाइलें ऑफ़लाइन चलती हैं।

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## भेजें और सहेजें

पूर्वावलोकन सूची के ऊपर Receiving window चुनें और Send to host दबाएँ। होस्ट से खोलने पर वही विंडो पहले से चुनी होती है। अन्यथा लक्ष्य में ठीक उसी पथ की फ़ाइल खोलें, URL से डाउनलोड की गई मूल फ़ाइल सहित। अलग SRT के लिए Save as a new subtitle file चुनें। URL इस्तेमाल करने पर इनपुट मीडिया में दिख रहा डाउनलोड की गई फ़ाइल का पथ कॉपी करें और वही फ़ाइल होस्ट ऐप में खोलें।

![OpenCC · टाइमकोड पूर्वावलोकन](../screenshots/opencc-1.1.0-result-preview.png)

## नया क्या है

**[2.0.0](../RELEASE-v2.0.0.md)** · फ़ाइलों के लिए OpenCC और लाइव सबटाइटल, बोलकर लिखने या मीटिंग के लिए OpenCC Live चुनें। बदलने के लिए काम पूरा करके होम पर लौटें।

**[1.3.1](../RELEASE-v1.3.1.md)** · Studio में कोई गाना खुला न हो, तो OpenCC में StemDeck · New song चुनें और Send to host पर क्लिक करें। StemDeck प्राप्त ट्रैक के साथ नया गाना सहेजकर खोलता है।

**[1.3.0](../RELEASE-v1.3.0.md)** · **बोली का सीधा अनुवाद**

फ़ाइल या समर्थित URL खोलें। लिप्यंतरण और अनुवाद चुनें। स्रोत भाषा चीनी रखें और लिप्यंतरण मॉडल में Index-Echo S2TT 2B या 9B चुनें। लक्ष्य भाषा अंग्रेज़ी, जापानी या स्पेनिश रखें। Echo दोनों काम करता है इसलिए अलग अनुवाद मॉडल का विकल्प छिप जाता है।

द्विभाषी उपशीर्षक चुनकर प्रक्रिया शुरू करें। हर जोड़ी जाँचें और SRT सहेजें या होस्ट ऐप को भेजें। दोनों पंक्तियों का आरंभ और अंत एक ही समय पर होता है।

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/hi/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/hi/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **द्विभाषी उपशीर्षक**. लिप्यंतरण और अनुवाद चुनें, फिर परिणाम में द्विभाषी उपशीर्षक चुनें। हर पंक्ति में मूल पाठ और अनुवाद का समय एक ही होता है। परिणाम चुनी हुई विंडो में भेजें या नई SRT फ़ाइल में सहेजें।

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="द्विभाषी उपशीर्षक">

**[1.2.1](../RELEASE-v1.2.1.md)** B400, B62 या Ensemble से स्थानीय फ़ाइल या समर्थित URL के ऑडियो को सात ट्रैक में बाँटें। चुने हुए ट्रैक WAV में सहेजें या StemDeck या Audacity में भेजें। [Windows](https://lindazhang1220-rgb.github.io/OpenCC/hi/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/hi/macos.html#stem-separation)

## दूसरे ऐप में उपयोग

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/hi/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/hi/macos.html#autosubs)

मीडिया खोलें और ऊपर OpenCC दबाएँ। मूल विंडो में भेजकर सहेजें और इतिहास से दोबारा खोलें।

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/hi/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/hi/macos.html#subtitle-edit)

वीडियो खोलें और शीर्ष मेनू में OpenCC चुनें। मूल दस्तावेज़ में भेजें, पंक्तियाँ जाँचें, SRT सहेजें और फिर खोलें।

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/hi/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/hi/macos.html#buzz)

टूलबार में OpenCC दबाएँ और ज़रूरत पर फ़ाइल चुनें। Buzz के इतिहास में भेजकर सहेजें। नई एंट्री दो बार क्लिक करके खोलें या SRT निर्यात करें।

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/hi/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/hi/macos.html#aegisub)

Video → Open Video से फ़ाइल खोलें और OpenCC मेनू चुनें। वर्तमान दस्तावेज़ में भेजें, ASS सहेजें और फिर खोलें।

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/hi/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/hi/macos.html#vlc)

OpenCC मेनू का उपयोग करें। भेजने के बाद चलाकर उपशीर्षक देखें। फिर से खोलने पर ज़रूरत हो तो उपशीर्षक मेनू से SRT लोड करें।

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/hi/windows.html#potplayer)

वीडियो पर दायाँ क्लिक करें और Subtitles → Subtitle Searching → Search Subtitles on OpenCC चुनें। भेजकर प्लेबैक जाँचें और सहेजी गई SRT के साथ दोबारा खोलें।

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/hi/macos.html#iina)

OpenCC मेनू से खोलें और भेजने के बाद उपशीर्षक देखें। ट्रैक बहाल करने के लिए वही वीडियो फिर खोलें या अलग SRT निर्यात करें।

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/hi/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/hi/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/hi/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/hi/macos.html#stem-separation)

## OpenCC की सेटिंग्स

ऊपर दाईं ओर गियर चुनें। सेटिंग्स के शीर्षक में OpenCC 2.0.0 दिखता है।

- इंटरफ़ेस की भाषा चुनें या होस्ट ऐप या सिस्टम की भाषा अपनाएँ। रंग-रूप सिस्टम के अनुसार रहता है।
- स्वतः, Hugging Face या ModelScope चुनें। हर मॉडल फ़ोल्डर अपना स्रोत याद रखता है। नए फ़ोल्डर में स्वतः लागू होता है।
- मॉडल फ़ोल्डर चुनकर OpenCC दोबारा खोलें। मौजूदा फ़ाइलें पुराने फ़ोल्डर में रहती हैं। खाली फ़ोल्डर में मॉडल और मीडिया टूल फिर से डाउनलोड करने पड़ सकते हैं।
- नए उपशीर्षक की फ़ाइल सहेजने का शुरुआती फ़ोल्डर चुनें। बदलाव तुरंत लागू होता है। डिफ़ॉल्ट फ़ोल्डर बहाल किया जा सकता है।

सेटिंग्स में ऑडियो और वीडियो डाउनलोड का फ़ोल्डर बदल सकते हैं या उसे सीधे खोल सकते हैं।

## समस्या निवारण

विंडो नहीं दिखती तो इंटीग्रेशन और फ़ाइल पथ देखें। Buzz में भेजने के लिए उसकी हिस्ट्री विंडो खोलें। आप SRT निर्यात कर सकते हैं या दूसरे लक्ष्य के लिए नया परिणाम बना सकते हैं।

## मॉडल और प्रदर्शन

- **वाक् पहचान** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **उपशीर्षक अनुवाद** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64 पर CPU और NVIDIA CUDA उपलब्ध हैं। Apple Silicon पर Metal का उपयोग होता है। तालिकाओं में हर मॉडल के उपलब्ध विकल्प, मूल इन्फ़रेंस इंजन, इनपुट, समय और माप दोहराने के कमांड दिए हैं। [मॉडल और बेंचमार्क](../benchmarks.md)

पहली बार इस्तेमाल करने पर मॉडल वेट डाउनलोड हो सकते हैं।

| मॉडल और प्रदर्शन · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[सभी बेंचमार्क और मापने का तरीका](../benchmarks.md)

### सात ट्रैक अलग करने के लिए हमारा प्रशिक्षित BS-RoFormer

हमने B400 को एक बार में मुख्य गायन, सहायक गायन, गिटार, ड्रम, बास, पियानो और अन्य वाद्य अलग करने के लिए प्रशिक्षित किया। पिछले संस्करणों के मापों की दोबारा जाँच Python के बिना नेटिव औज़ारों से की जा रही है। [सेपरेशन बेंचमार्क](../benchmarks.md#stem-separation)

## इंटरफ़ेस बिल्ड करें

संबंधित प्लेटफ़ॉर्म पर OpenCC का इंटरफ़ेस बिल्ड करें। इन्फ़रेंस इंजन कंपाइल की गई SDK लाइब्रेरियों के रूप में मिलता है।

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

## सोर्स कोड और लाइसेंस

OpenCC के अपने सोर्स कोड पर Apache-2.0 लागू है। होस्ट ऐप, निर्भरताओं और मॉडल वेट की अपनी शर्तें हैं। [बिल्ड के निर्देश](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [तृतीय-पक्ष सूचनाएँ](../../THIRD_PARTY_NOTICES.md) · [मॉडल की शर्तें](../../MODEL-WEIGHTS.md)
