# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · **हिन्दी** · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC समय-कोड वाले सबटाइटल बनाने वाला डेस्कटॉप ऐप है। इसे सीधे या किसी संगत एडिटर या प्लेयर से खोलें। मॉडल डाउनलोड हो जाने पर स्थानीय फ़ाइलें आपके डिवाइस पर प्रोसेस होती हैं।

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

## Windows CPU पर तेज़ इन्फ़रेंस

उसी Intel Core i7-14700KF पर, मूल इंजनों की तुलना में दस अनुकूलित वाक् पहचान कॉन्फ़िगरेशन का नेटिव इन्फ़रेंस RTF 47.20% से 70.83% कम हुआ। CPU अनुवाद का RTF HY-MT2 1.8B के लिए 22.89% और Index-Translate 2B के लिए 21.87% कम हुआ।

| मॉडल | बैकएंड | मूल इंजन | मूल RTF | OpenCC RTF | RTF में सुधार |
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

समान इनपुट पर कम RTF का मतलब तेज़ इन्फ़रेंस है। मॉडल लोड होने का समय अलग से मापा जाता है। [सभी बेंचमार्क और मापने का तरीका](../benchmarks.md)

## डाउनलोड

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## इंस्टॉल करें

### Windows x64

Windows x64 पर EXE चलाएँ। इंस्टॉल होने पर Start मेनू या संगत ऐप से OpenCC खोलें।

### macOS 26 · Apple Silicon

Apple चिप और macOS 26 वाले Mac पर arm64 DMG खोलें, फिर OpenCC Setup खोलें। इंस्टॉल होने पर Applications से OpenCC खोलें।

Setup इंस्टॉल किए गए ऐप पहचानता है। संदेश मिलने पर अपना काम सेव करके संबंधित ऐप बंद करें। बाद में ऐप जोड़ने के लिए Scan for hosts चुनें।

**Open Anyway** · पहले ऐप खोलने की कोशिश करें। macOS रोक दे तो Done से संदेश बंद करें। Apple मेनू → System Settings → Privacy & Security में जाकर Security तक स्क्रॉल करें। OpenCC Setup या OpenCC के पास Open Anyway चुनकर पुष्टि करें। macOS पूछे तो सिस्टम डायलॉग में अपना Mac लॉगिन पासवर्ड डालकर OK दबाएँ। बटन न मिले तो ऐप फिर खोलने की कोशिश करें। [Apple Support](https://support.apple.com/en-us/102445)

## उपशीर्षक बनाएँ

स्थानीय फ़ाइल चुनें या समर्थित URL पेस्ट करें। बोली जाने वाली भाषा, सुझाया मॉडल और गुणवत्ता व गति की रेटिंग देखकर Generate दबाएँ। डाउनलोड का नाम प्रगति में दिखता है। संसाधन मिलने के बाद स्थानीय फ़ाइलें ऑफ़लाइन चलती हैं।

## भेजें और सहेजें

पूर्वावलोकन सूची के ऊपर Receiving window चुनें और Send to host दबाएँ। होस्ट से खोलने पर वही विंडो पहले से चुनी होती है। अन्यथा लक्ष्य में ठीक उसी पथ की फ़ाइल खोलें, URL से डाउनलोड की गई मूल फ़ाइल सहित। अलग SRT के लिए Save as a new subtitle file चुनें। URL इस्तेमाल करने पर इनपुट मीडिया में दिख रहा डाउनलोड की गई फ़ाइल का पथ कॉपी करें और वही फ़ाइल होस्ट ऐप में खोलें।

![OpenCC 1.1.0 · टाइमकोड पूर्वावलोकन](../screenshots/opencc-1.1.0-result-preview.png)

## दूसरे ऐप में उपयोग

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[उपयोगकर्ता मार्गदर्शिका · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## समस्या निवारण

विंडो नहीं दिखती तो इंटीग्रेशन और फ़ाइल पथ देखें। Buzz में भेजने के लिए उसकी हिस्ट्री विंडो खोलें। आप SRT निर्यात कर सकते हैं या दूसरे लक्ष्य के लिए नया परिणाम बना सकते हैं।

## मॉडल और प्रदर्शन

- **वाक् पहचान** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **उपशीर्षक अनुवाद** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 पर CPU और NVIDIA CUDA उपलब्ध हैं। Apple Silicon पर Metal का उपयोग होता है। तालिकाओं में हर मॉडल के उपलब्ध विकल्प, मूल इन्फ़रेंस इंजन, इनपुट, समय और माप दोहराने के कमांड दिए हैं। [मॉडल और बेंचमार्क](../benchmarks.md)

पहली बार इस्तेमाल करने पर मॉडल वेट डाउनलोड हो सकते हैं।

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [हिन्दी](../releases/v1.0.0/hi.md)

## सोर्स कोड और लाइसेंस

OpenCC के अपने सोर्स कोड पर Apache-2.0 लागू है। होस्ट ऐप, निर्भरताओं और मॉडल वेट की अपनी शर्तें हैं। [बिल्ड के निर्देश](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [तृतीय-पक्ष सूचनाएँ](../../THIRD_PARTY_NOTICES.md) · [मॉडल की शर्तें](../../MODEL-WEIGHTS.md)
