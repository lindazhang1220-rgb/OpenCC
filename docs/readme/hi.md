# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · **हिन्दी** · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC समय-कोड वाले सबटाइटल बनाने वाला डेस्कटॉप ऐप है। इसे सीधे या किसी संगत एडिटर या प्लेयर से खोलें। मॉडल डाउनलोड हो जाने पर स्थानीय फ़ाइलें आपके डिवाइस पर प्रोसेस होती हैं।

**59 सेकंड में OpenCC का परिचय देखें**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/hi/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/hi/macos.html) · [OpenCC 1.2.2 उपयोगकर्ता मार्गदर्शिका](https://lindazhang1220-rgb.github.io/OpenCC/hi/)

## Windows CPU पर तेज़ इन्फ़रेंस

उसी Intel Core i7-14700KF पर, मूल इंजनों की तुलना में दस अनुकूलित वाक् पहचान कॉन्फ़िगरेशन का नेटिव इन्फ़रेंस RTF 47.20% से 70.83% कम हुआ। CPU अनुवाद का RTF HY-MT2 1.8B के लिए 22.89% और Index-Translate 2B के लिए 21.87% कम हुआ।

| मॉडल | बैकएंड | मूल इंजन | मूल RTF | OpenCC RTF | RTF में सुधार |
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

समान इनपुट पर कम RTF का मतलब तेज़ इन्फ़रेंस है। मॉडल लोड होने का समय अलग से मापा जाता है। [सभी बेंचमार्क और मापने का तरीका](../benchmarks.md)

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

## नया क्या है

**[1.2.2](../RELEASE-v1.2.2.md)** · **द्विभाषी उपशीर्षक**. लिप्यंतरण और अनुवाद चुनें, फिर परिणाम में द्विभाषी उपशीर्षक चुनें। हर पंक्ति में मूल पाठ और अनुवाद का समय एक ही होता है। परिणाम चुनी हुई विंडो में भेजें या नई SRT फ़ाइल में सहेजें।

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="द्विभाषी उपशीर्षक">

**[1.2.1](../RELEASE-v1.2.1.md)** B400, B62 या Ensemble से स्थानीय फ़ाइल या समर्थित URL के ऑडियो को सात ट्रैक में बाँटें। चुने हुए ट्रैक WAV में सहेजें या StemDeck या Audacity में भेजें। [Windows](https://lindazhang1220-rgb.github.io/OpenCC/hi/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/hi/macos.html#stem-separation)

## डाउनलोड

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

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

ऊपर दाईं ओर गियर चुनें। सेटिंग्स के शीर्षक में OpenCC 1.2.2 दिखता है।

- इंटरफ़ेस की भाषा चुनें या होस्ट ऐप या सिस्टम की भाषा अपनाएँ। रंग-रूप सिस्टम के अनुसार रहता है।
- स्वतः, Hugging Face या ModelScope चुनें। हर मॉडल फ़ोल्डर अपना स्रोत याद रखता है। नए फ़ोल्डर में स्वतः लागू होता है।
- मॉडल फ़ोल्डर चुनकर OpenCC दोबारा खोलें। मौजूदा फ़ाइलें पुराने फ़ोल्डर में रहती हैं। खाली फ़ोल्डर में मॉडल और मीडिया टूल फिर से डाउनलोड करने पड़ सकते हैं।
- नए उपशीर्षक की फ़ाइल सहेजने का शुरुआती फ़ोल्डर चुनें। बदलाव तुरंत लागू होता है। डिफ़ॉल्ट फ़ोल्डर बहाल किया जा सकता है।

सेटिंग्स में ऑडियो और वीडियो डाउनलोड का फ़ोल्डर बदल सकते हैं या उसे सीधे खोल सकते हैं।

## समस्या निवारण

विंडो नहीं दिखती तो इंटीग्रेशन और फ़ाइल पथ देखें। Buzz में भेजने के लिए उसकी हिस्ट्री विंडो खोलें। आप SRT निर्यात कर सकते हैं या दूसरे लक्ष्य के लिए नया परिणाम बना सकते हैं।

## मॉडल और प्रदर्शन

- **वाक् पहचान** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **उपशीर्षक अनुवाद** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 पर CPU और NVIDIA CUDA उपलब्ध हैं। Apple Silicon पर Metal का उपयोग होता है। तालिकाओं में हर मॉडल के उपलब्ध विकल्प, मूल इन्फ़रेंस इंजन, इनपुट, समय और माप दोहराने के कमांड दिए हैं। [मॉडल और बेंचमार्क](../benchmarks.md)

पहली बार इस्तेमाल करने पर मॉडल वेट डाउनलोड हो सकते हैं।

| मॉडल और प्रदर्शन · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

मॉडल डाउनलोड किए बिना प्रकाशित आँकड़ों की जाँच के लिए रिपॉज़िटरी की मूल डायरेक्टरी से ये कमांड चलाएँ।

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### सात ट्रैक अलग करने के लिए हमारा प्रशिक्षित BS-RoFormer

हमने B400 को एक बार में मुख्य गायन, सहायक गायन, गिटार, ड्रम, बास, पियानो और अन्य वाद्य अलग करने के लिए प्रशिक्षित किया। यह OpenCC का सबसे छोटा और तेज़ सात-ट्रैक मॉडल है। Windows के लिए FP32 वेट 206.4 MB के हैं। मापी गई गति रियल टाइम से Windows CPU पर 5.0×, CUDA पर 7.3× और Apple M5 Metal पर 17.3× है। [सेपरेशन बेंचमार्क](../../README.md#in-house-bs-roformer--seven-stem-separation)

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
