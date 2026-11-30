# OpenCC 1.0.0

OpenCC आपके डिवाइस पर मीडिया का लिप्यंतरण और सबटाइटल का अनुवाद करता है। हर पेज पर 20 सबटाइटल देखें और सीधे किसी टाइमकोड पर जाएँ। किसी भी पेज से चुना हुआ पूरा सबटाइटल ट्रैक भेज या सहेज सकते हैं।

[English](../../../RELEASE-v1.0.0.md)

## डाउनलोड

पहले होस्ट ऐप उसके प्रकाशक से इंस्टॉल करें। फिर प्लगइन जोड़ने के लिए OpenCC इंस्टॉलर डाउनलोड करें। इंस्टॉलर में केवल OpenCC के घटक हैं।

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases)

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · पहले मूल Buzz ऐप इंस्टॉल करें, फिर OpenCC का स्थानीय कनेक्शन सेट करें।

Apple Silicon · [macOS 26 · Metal](../../macos-requirements.md)

## इंस्टॉल और इस्तेमाल

1. होस्ट ऐप्लिकेशन बंद करें, OpenCC इंस्टॉलर खोलें और स्क्रीन पर दिए निर्देशों का पालन करें।
2.
3. प्लगइन हटाने के लिए Windows में OpenCC के रखरखाव विकल्प या macOS में इंस्टॉलर से होस्ट ऐप बहाल करें। सबटाइटल और मॉडल कैश सुरक्षित रहते हैं।

## मॉडल और प्रदर्शन

- **वाक् पहचान** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **उपशीर्षक अनुवाद** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 पर CPU और NVIDIA CUDA उपलब्ध हैं। Apple Silicon पर Metal का उपयोग होता है। तालिकाओं में हर मॉडल के उपलब्ध विकल्प, मूल इन्फ़रेंस इंजन, इनपुट, समय और माप दोहराने के कमांड दिए हैं। [मॉडल और बेंचमार्क](../../benchmarks.md)

## सोर्स कोड और लाइसेंस

OpenCC के अपने सोर्स कोड पर Apache-2.0 लागू है। होस्ट ऐप, निर्भरताओं और मॉडल वेट की अपनी शर्तें हैं। [बिल्ड के निर्देश](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [तृतीय-पक्ष सूचनाएँ](../../../THIRD_PARTY_NOTICES.md) · [मॉडल की शर्तें](../../../MODEL-WEIGHTS.md)
