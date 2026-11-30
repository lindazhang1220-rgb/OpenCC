# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · **ไทย** · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

**รู้จำเสียงพูดและแปลคำบรรยายในเครื่องได้เร็วขึ้นด้วย CPU บน Windows**

OpenCC นำโมเดลที่ทำงานในเครื่องมาใช้กับ AutoSubs, Subtitle Edit และ Buzz คุณสามารถสร้างและแปลคำบรรยายบนพีซี Windows ที่ไม่มี GPU แยกได้

OpenCC ถอดเสียงจากสื่อและแปลคำบรรยายบนอุปกรณ์ของคุณ แสดงตัวอย่างคำบรรยาย 20 รายการต่อหน้าและข้ามไปยังรหัสเวลาได้โดยตรง คุณสามารถส่งกลับหรือบันทึกแทร็กคำบรรยายที่เลือกทั้งหมดได้จากทุกหน้า

## การเร่งความเร็วด้วย CPU บน Windows

เมื่อทดสอบบน Intel Core i7-14700KF เครื่องเดียวกัน ค่า RTF ของการอนุมานแบบเนทีฟลดลง 47.20–70.83% ในการตั้งค่าการรู้จำเสียงพูดที่ปรับแต่งแล้ว 10 แบบเมื่อเทียบกับเอนจินเดิม ส่วนการแปลด้วย CPU มีค่า RTF ลดลง 22.89% สำหรับ HY-MT2 1.8B และ 21.87% สำหรับ Index-Translate 2B

| โมเดล | แบ็กเอนด์ | เอนจินเดิม | RTF เดิม | RTF ของ OpenCC | การปรับปรุง RTF |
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

เมื่อใช้อินพุตเดียวกัน ค่า RTF ที่ต่ำกว่าหมายถึงการอนุมานที่เร็วกว่า เวลาที่ใช้โหลดโมเดลวัดแยกกัน [ผลการทดสอบและวิธีวัดทั้งหมด](../benchmarks.md)

## ดาวน์โหลด

ติดตั้งแอปโฮสต์จากผู้เผยแพร่ก่อน จากนั้นดาวน์โหลดตัวติดตั้ง OpenCC เพื่อเพิ่มปลั๊กอิน ตัวติดตั้งมีเฉพาะส่วนประกอบของ OpenCC

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · ติดตั้งแอป Buzz ต้นฉบับก่อน แล้วตั้งค่าการเชื่อมต่อ OpenCC ในเครื่อง

Apple Silicon · [macOS 26 · Metal](../macos-requirements.md)

[ดาวน์โหลดรุ่นเผยแพร่](https://github.com/lindazhang1220-rgb/OpenCC/releases) · ค่า SHA-256 ของตัวติดตั้งอยู่ในหน้ารุ่นเผยแพร่

## การติดตั้งและใช้งาน

1. ปิดแอปโฮสต์ เปิดตัวติดตั้ง OpenCC แล้วทำตามคำแนะนำบนหน้าจอ
2.
3. เมื่อต้องการถอนปลั๊กอิน ให้คืนค่าแอปโฮสต์ผ่านเครื่องมือดูแล OpenCC บน Windows หรือตัวติดตั้งบน macOS คำบรรยายและแคชโมเดลจะถูกเก็บไว้

ใน Buzz 1.4.5 ให้เปิด OpenCC จากแถบเครื่องมือและบันทึกผลในประวัติ Buzz ส่วน Buzz 1.4.3–1.4.4 ใช้การเชื่อมต่อภายในเครื่อง [Buzz](../../integrations/buzz-local/)

## ภาพหน้าจอ

![การตั้งค่ารู้จำเสียงและการแปล](../screenshots/opencc-model-selection.png)

![ตัวอย่างคำบรรยาย](../screenshots/opencc-subtitle-preview.png)

## โมเดลและประสิทธิภาพ

- **การรู้จำเสียงพูด** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **การแปลคำบรรยาย** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 รองรับ CPU และ NVIDIA CUDA ส่วน Apple Silicon ใช้ Metal ตารางแสดงตัวเลือกของแต่ละโมเดล เอนจินอนุมานต้นทาง ข้อมูลนำเข้า เวลา และคำสั่งสำหรับทำการทดสอบซ้ำ [โมเดลและผลการวัด](../benchmarks.md)

ระบบอาจดาวน์โหลดค่าน้ำหนักโมเดลเมื่อใช้งานครั้งแรก

## คอมไพล์ส่วนติดต่อผู้ใช้

คอมไพล์ส่วนติดต่อผู้ใช้ของ OpenCC บนแพลตฟอร์มเป้าหมาย เอนจินอนุมานมาในรูปแบบไลบรารี SDK ที่คอมไพล์แล้ว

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/) · [ไทย](../releases/v1.0.0/th.md)

## ซอร์สโค้ดและสัญญาอนุญาต

ซอร์สโค้ดของ OpenCC ใช้สัญญาอนุญาต Apache-2.0 แอปโฮสต์ ไลบรารีที่ใช้ และน้ำหนักโมเดลมีเงื่อนไขของตนเอง [วิธีคอมไพล์](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [ประกาศของบุคคลที่สาม](../../THIRD_PARTY_NOTICES.md) · [เงื่อนไขของโมเดล](../../MODEL-WEIGHTS.md)
