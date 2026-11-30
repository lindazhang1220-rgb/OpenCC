# OpenCC 1.0.0

OpenCC ถอดเสียงจากสื่อและแปลคำบรรยายบนอุปกรณ์ของคุณ แสดงตัวอย่างคำบรรยาย 20 รายการต่อหน้าและข้ามไปยังรหัสเวลาได้โดยตรง คุณสามารถส่งกลับหรือบันทึกแทร็กคำบรรยายที่เลือกทั้งหมดได้จากทุกหน้า

[English](../../../RELEASE-v1.0.0.md)

## ดาวน์โหลด

ติดตั้งแอปโฮสต์จากผู้เผยแพร่ก่อน จากนั้นดาวน์โหลดตัวติดตั้ง OpenCC เพื่อเพิ่มปลั๊กอิน ตัวติดตั้งมีเฉพาะส่วนประกอบของ OpenCC

- Windows x64 · `OpenCC-1.0.0-Windows-x64.exe`
- macOS arm64 · `OpenCC-1.0.0-macOS-arm64.dmg`
- [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases)

- AutoSubs 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0
- Subtitle Edit 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14
- Buzz 1.4.3–1.4.5 · ติดตั้งแอป Buzz ต้นฉบับก่อน แล้วตั้งค่าการเชื่อมต่อ OpenCC ในเครื่อง

Apple Silicon · [macOS 26 · Metal](../../macos-requirements.md)

## การติดตั้งและใช้งาน

1. ปิดแอปโฮสต์ เปิดตัวติดตั้ง OpenCC แล้วทำตามคำแนะนำบนหน้าจอ
2.
3. เมื่อต้องการถอนปลั๊กอิน ให้คืนค่าแอปโฮสต์ผ่านเครื่องมือดูแล OpenCC บน Windows หรือตัวติดตั้งบน macOS คำบรรยายและแคชโมเดลจะถูกเก็บไว้

## โมเดลและประสิทธิภาพ

- **การรู้จำเสียงพูด** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **การแปลคำบรรยาย** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 รองรับ CPU และ NVIDIA CUDA ส่วน Apple Silicon ใช้ Metal ตารางแสดงตัวเลือกของแต่ละโมเดล เอนจินอนุมานต้นทาง ข้อมูลนำเข้า เวลา และคำสั่งสำหรับทำการทดสอบซ้ำ [โมเดลและผลการวัด](../../benchmarks.md)

## ซอร์สโค้ดและสัญญาอนุญาต

ซอร์สโค้ดของ OpenCC ใช้สัญญาอนุญาต Apache-2.0 แอปโฮสต์ ไลบรารีที่ใช้ และน้ำหนักโมเดลมีเงื่อนไขของตนเอง [วิธีคอมไพล์](../../../BUILD.md) · [Apache-2.0](../../../LICENSE) · [ประกาศของบุคคลที่สาม](../../../THIRD_PARTY_NOTICES.md) · [เงื่อนไขของโมเดล](../../../MODEL-WEIGHTS.md)
