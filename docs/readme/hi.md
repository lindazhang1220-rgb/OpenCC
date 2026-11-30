# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · **हिन्दी** · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · [ไทย](th.md) · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**Windows CPU पर स्थानीय वाक् पहचान और सबटाइटल अनुवाद तेज़ करें।**

OpenCC, AutoSubs, Subtitle Edit और Buzz में स्थानीय मॉडल उपलब्ध कराता है। आप अलग GPU के बिना भी Windows PC पर सबटाइटल बना और अनुवाद कर सकते हैं।

OpenCC आपके डिवाइस पर मीडिया का लिप्यंतरण और सबटाइटल का अनुवाद करता है। हर पेज पर 20 सबटाइटल देखें और सीधे किसी टाइमकोड पर जाएँ। किसी भी पेज से चुना हुआ पूरा सबटाइटल ट्रैक भेज या सहेज सकते हैं।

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

पहले होस्ट ऐप उसके प्रकाशक से इंस्टॉल करें। फिर प्लगइन जोड़ने के लिए OpenCC इंस्टॉलर डाउनलोड करें। इंस्टॉलर में केवल OpenCC के घटक हैं।

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · पहले मूल Buzz ऐप इंस्टॉल करें, फिर OpenCC का स्थानीय कनेक्शन सेट करें।

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[रिलीज़ डाउनलोड](https://github.com/lindazhang1220-rgb/OpenCC/releases) · इंस्टॉलर के SHA-256 चेकसम रिलीज़ पेज पर हैं।

## इंस्टॉल और इस्तेमाल

1. होस्ट ऐप्लिकेशन बंद करें, OpenCC इंस्टॉलर खोलें और स्क्रीन पर दिए निर्देशों का पालन करें।
2.
3. प्लगइन हटाने के लिए Windows में OpenCC के रखरखाव विकल्प या macOS में इंस्टॉलर से होस्ट ऐप बहाल करें। सबटाइटल और मॉडल कैश सुरक्षित रहते हैं।

Buzz 1.4.5 में टूलबार से OpenCC खोलें और नतीजे को Buzz की हिस्ट्री में सेव करें। Buzz 1.4.3–1.4.4 स्थानीय कनेक्शन इस्तेमाल करता है। [Buzz](../../integrations/buzz-local/)

## स्क्रीनशॉट

![वाक् पहचान और अनुवाद की सेटिंग](../screenshots/opencc-model-selection.png)

![सबटाइटल का प्रीव्यू](../screenshots/opencc-subtitle-preview.png)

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
