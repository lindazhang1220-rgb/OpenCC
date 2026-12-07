# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · **ไทย** · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC เป็นแอปเดสก์ท็อปสำหรับสร้างคำบรรยายพร้อมรหัสเวลา เปิดได้โดยตรงหรือจากโปรแกรมตัดต่อหรือเครื่องเล่นที่รองรับ เมื่อดาวน์โหลดโมเดลแล้ว แอปจะประมวลผลไฟล์ในเครื่องของคุณ

**รู้จัก OpenCC ใน 59 วินาที**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/th/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/th/macos.html) · [OpenCC 1.2.2 คู่มือผู้ใช้](https://lindazhang1220-rgb.github.io/OpenCC/th/)

## การเร่งความเร็วด้วย CPU บน Windows

เมื่อทดสอบบน Intel Core i7-14700KF เครื่องเดียวกัน ค่า RTF ของการอนุมานแบบเนทีฟลดลง 47.20–70.83% ในการตั้งค่าการรู้จำเสียงพูดที่ปรับแต่งแล้ว 10 แบบเมื่อเทียบกับเอนจินเดิม ส่วนการแปลด้วย CPU มีค่า RTF ลดลง 22.89% สำหรับ HY-MT2 1.8B และ 21.87% สำหรับ Index-Translate 2B

| โมเดล | แบ็กเอนด์ | เอนจินเดิม | RTF เดิม | RTF ของ OpenCC | การปรับปรุง RTF |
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

เมื่อใช้อินพุตเดียวกัน ค่า RTF ที่ต่ำกว่าหมายถึงการอนุมานที่เร็วกว่า เวลาที่ใช้โหลดโมเดลวัดแยกกัน [ผลการทดสอบและวิธีวัดทั้งหมด](../benchmarks.md)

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

## ข่าวสาร

**[1.2.2](../RELEASE-v1.2.2.md)** · **คำบรรยายสองภาษา**. เลือกถอดเสียงและแปล แล้วเลือกคำบรรยายสองภาษาในส่วนเนื้อหาผลลัพธ์ ข้อความต้นฉบับและคำแปลของแต่ละช่วงใช้เวลาเริ่มและสิ้นสุดเดียวกัน เลือกหน้าต่างปลายทางแล้วส่งผลลัพธ์ หรือบันทึกเป็นไฟล์ SRT ใหม่

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="คำบรรยายสองภาษา">

**[1.2.1](../RELEASE-v1.2.1.md)** แยกเสียงจากไฟล์ในเครื่องหรือ URL ที่รองรับเป็นเจ็ดแทร็กด้วย B400, B62 หรือ Ensemble บันทึกแทร็กที่เลือกเป็นไฟล์ WAV หรือส่งไปยัง StemDeck หรือ Audacity [Windows](https://lindazhang1220-rgb.github.io/OpenCC/th/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/th/macos.html#stem-separation)

## ดาวน์โหลด

[OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt)

## การติดตั้ง

เมื่อเปิดตัวติดตั้ง OpenCC ให้เลือกภาษาที่ใช้ติดตั้ง ระบบจะเลือกภาษาของเครื่องไว้ล่วงหน้าหากรองรับ

### Windows x64

เรียกใช้ EXE บน Windows x64 หลังติดตั้งให้เปิด OpenCC จากเมนู Start หรือแอปที่รองรับ

### macOS 26 · Apple Silicon

บน Mac ที่ใช้ชิป Apple และ macOS 26 ให้เปิด DMG arm64 แล้วเปิด OpenCC Setup หลังติดตั้งให้เปิด OpenCC จาก Applications

**Open Anyway**

ลองเปิดแอปก่อน หาก macOS ปิดกั้น ให้ปิดข้อความด้วย Done เปิดเมนู Apple → System Settings → Privacy & Security แล้วเลื่อนไปที่ Security กด Open Anyway ข้าง OpenCC Setup หรือ OpenCC แล้วยืนยัน หากระบบขอรหัสผ่าน ให้ป้อนรหัสผ่านที่ใช้เข้าสู่ระบบ Mac ในหน้าต่างของ macOS แล้วกด OK หากไม่มีปุ่ม ให้ลองเปิดแอปอีกครั้ง

[Apple Support · Safely open apps on your Mac](https://support.apple.com/en-us/102445)

## การสร้างคำบรรยาย

ความแม่นยำและความเร็วให้คะแนนตั้งแต่ 0 ถึง 5 โดยแสดงทศนิยมสองตำแหน่ง

เปิด OpenCC จาก Start, Applications หรือโปรแกรมที่รองรับ เลือกไฟล์ในเครื่องหรือวาง URL ที่รองรับ ตรวจภาษาพูด รุ่นแนะนำ และดาวคุณภาพกับความเร็ว แล้วกด Generate ขณะดาวน์โหลดจะแสดงชื่อทรัพยากร เมื่อพร้อมแล้วไฟล์ในเครื่องประมวลผลแบบออฟไลน์ได้

[fleurs-en-us-sensevoice.wav](../../benchmarks/fixtures/fleurs-en-us-sensevoice.wav) · [FLEURS](../../benchmarks/fixtures/README.md)

## การส่งและบันทึก

เลือก Receiving window เหนือรายการแล้วกด Send to host หากเปิดจากโปรแกรมจะเลือกหน้าต่างต้นทางไว้ หากเปิดโดยตรง ให้เปิดไฟล์เส้นทางเดียวกันในปลายทาง รวมถึงไฟล์ต้นฉบับที่ดาวน์โหลดจาก URL ใช้ Save as a new subtitle file เพื่อบันทึก SRT แยก เมื่อใช้ URL ให้คัดลอกพาธของไฟล์ที่ดาวน์โหลดจากส่วนสื่ออินพุต แล้วเปิดไฟล์นั้นในแอปโฮสต์

![OpenCC · ตัวอย่างข้อความพร้อมเวลา](../screenshots/opencc-1.1.0-result-preview.png)

## ใช้งานในโปรแกรมอื่น

**AutoSubs** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/th/windows.html#autosubs) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/th/macos.html#autosubs)

เปิดสื่อและคลิก OpenCC ด้านบน ส่งไปยังหน้าต่างเดิม บันทึก แล้วเปิดผลอีกครั้งจากประวัติ

**Subtitle Edit** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/th/windows.html#subtitle-edit) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/th/macos.html#subtitle-edit)

เปิดวิดีโอแล้วเลือก OpenCC บนเมนู ส่งกลับเอกสารเดิม ตรวจบรรทัด บันทึกและเปิด SRT อีกครั้ง

**Buzz** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/th/windows.html#buzz) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/th/macos.html#buzz)

คลิก OpenCC บนแถบเครื่องมือ เลือกไฟล์หากจำเป็น ส่งและบันทึกในประวัติ Buzz ดับเบิลคลิกเพื่อเปิด หรือส่งออก SRT

**Aegisub** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/th/windows.html#aegisub) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/th/macos.html#aegisub)

เปิดวิดีโอผ่าน Video → Open Video แล้วใช้เมนู OpenCC ส่งกลับเอกสารปัจจุบัน บันทึกและเปิด ASS อีกครั้ง

**VLC** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/th/windows.html#vlc) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/th/macos.html#vlc)

ใช้เมนู OpenCC ส่งแล้วเล่นช่วงที่มีบทพูด เมื่อเปิดวิดีโออีกครั้งให้โหลด SRT จากเมนูคำบรรยายหากจำเป็น

**PotPlayer** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/th/windows.html#potplayer)

คลิกขวาที่วิดีโอแล้วเลือก Subtitles → Subtitle Searching → Search Subtitles on OpenCC ส่งแล้วตรวจสอบภาพ เปิดวิดีโอใหม่พร้อม SRT ที่บันทึกไว้

**IINA** · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/th/macos.html#iina)

เลือกเมนู OpenCC ส่งแล้วดูคำบรรยายขณะเล่น เปิดวิดีโอเดิมเพื่อกู้แทร็กหรือส่งออก SRT แยก

**[StemDeck](https://github.com/stemdeckapp/stemdeck)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/th/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/th/macos.html#stem-separation)

**[Audacity](https://github.com/audacity/audacity)** · [Windows](https://lindazhang1220-rgb.github.io/OpenCC/th/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/th/macos.html#stem-separation)

## การตั้งค่า OpenCC

เลือกไอคอนเฟืองด้านขวาบน หัวข้อการตั้งค่าจะแสดง OpenCC 1.2.2

- เลือกภาษาของหน้าจอหรือใช้ภาษาของโปรแกรมโฮสต์หรือระบบ รูปลักษณ์จะตามการตั้งค่าระบบ
- เลือกอัตโนมัติ, Hugging Face หรือ ModelScope แต่ละโฟลเดอร์โมเดลจะจำแหล่งดาวน์โหลดของตนเอง โฟลเดอร์ใหม่เริ่มที่อัตโนมัติ
- เลือกโฟลเดอร์โมเดลแล้วเปิด OpenCC ใหม่ ไฟล์เดิมยังอยู่ที่เดิม โฟลเดอร์ว่างอาจต้องดาวน์โหลดโมเดลและเครื่องมือสื่ออีกครั้ง
- เลือกโฟลเดอร์เริ่มต้นเมื่อบันทึกไฟล์คำบรรยายใหม่ การตั้งค่ามีผลทันที และสามารถคืนค่าเริ่มต้นได้

ในหน้าการตั้งค่า คุณสามารถเปลี่ยนหรือเปิดโฟลเดอร์ที่ใช้ดาวน์โหลดไฟล์เสียงและวิดีโอได้โดยตรง

## การแก้ไขปัญหา

หากไม่เห็นหน้าต่าง ให้ตรวจการเชื่อมต่อและเส้นทางไฟล์ หากต้องการส่งไปยัง Buzz ให้เปิดหน้าต่างประวัติของ Buzz หรือส่งออก SRT หรือสร้างผลใหม่สำหรับหน้าต่างอื่น

## โมเดลและประสิทธิภาพ

- **การรู้จำเสียงพูด** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3
- **การแปลคำบรรยาย** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B

Windows x64 รองรับ CPU และ NVIDIA CUDA ส่วน Apple Silicon ใช้ Metal ตารางแสดงตัวเลือกของแต่ละโมเดล เอนจินอนุมานต้นทาง ข้อมูลนำเข้า เวลา และคำสั่งสำหรับทำการทดสอบซ้ำ [โมเดลและผลการวัด](../benchmarks.md)

ระบบอาจดาวน์โหลดค่าน้ำหนักโมเดลเมื่อใช้งานครั้งแรก

| โมเดลและประสิทธิภาพ · 1.0.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

หากต้องการตรวจสอบตัวเลขที่เผยแพร่โดยไม่ต้องดาวน์โหลดโมเดล ให้รันคำสั่งต่อไปนี้จากโฟลเดอร์หลักของโครงการ

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

### BS-RoFormer ที่เราฝึกเองสำหรับแยกเสียงเจ็ดแทร็ก

เราฝึก B400 ให้แยกเสียงร้องหลัก เสียงประสาน กีตาร์ กลอง เบส เปียโน และเครื่องดนตรีอื่นในครั้งเดียว เป็นโมเดลเจ็ดแทร็กที่เล็กและเร็วที่สุดของ OpenCC โดยน้ำหนัก FP32 สำหรับ Windows มีขนาด 206.4 MB ผลทดสอบแยกเสียงได้เร็วกว่าเวลาจริง 5.0 เท่าบน CPU ของ Windows, 7.3 เท่าบน CUDA และ 17.3 เท่าบน Apple M5 Metal [ผลทดสอบการแยกเสียง](../../README.md#in-house-bs-roformer--seven-stem-separation)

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

[BUILD.md](../../BUILD.md) · [SDK](../../engines/)

## ซอร์สโค้ดและสัญญาอนุญาต

ซอร์สโค้ดของ OpenCC ใช้สัญญาอนุญาต Apache-2.0 แอปโฮสต์ ไลบรารีที่ใช้ และน้ำหนักโมเดลมีเงื่อนไขของตนเอง [วิธีคอมไพล์](../../BUILD.md) · [Apache-2.0](../../LICENSE) · [ประกาศของบุคคลที่สาม](../../THIRD_PARTY_NOTICES.md) · [เงื่อนไขของโมเดล](../../MODEL-WEIGHTS.md)
