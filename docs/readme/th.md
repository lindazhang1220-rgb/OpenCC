# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · **ไทย** · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

<!-- OpenCC:workspaces-v2 -->
เลือก OpenCC สำหรับไฟล์ หรือ OpenCC Live สำหรับคำบรรยายสด การพิมพ์ด้วยเสียง และการประชุม เมื่อต้องการสลับให้จบงานแล้วกลับหน้าหลัก

- **[OpenCC · ประมวลผลออฟไลน์](#opencc-offline)** — สร้างและแปลคำบรรยายพร้อมรหัสเวลาหรือแยกเสียงเป็นเจ็ดแทร็กจากไฟล์และ URL ที่รองรับ
- **[OpenCC Live](#opencc-live)** — เสียงและวิดีโอ · พิมพ์ด้วยเสียงที่เคอร์เซอร์ · ถอดเสียงการประชุม

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/th/windows.html) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/th/macos.html) · [OpenCC 1.3.0 คู่มือผู้ใช้](https://lindazhang1220-rgb.github.io/OpenCC/th/)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="ดูวิดีโอแนะนำ OpenCC" width="480">
</a>

[ดูวิดีโอแนะนำ OpenCC](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · ประมวลผลออฟไลน์

สร้างและแปลคำบรรยายพร้อมรหัสเวลาหรือแยกเสียงเป็นเจ็ดแทร็กจากไฟล์และ URL ที่รองรับ


ความเร็วประมวลผลออฟไลน์เป็นจำนวนเท่าของเวลาจริง **35.5×** หมายถึงอนุมานหนึ่งวินาทีประมวลผลเสียงได้ 35.5 วินาที Windows ใช้ i7-14700KF และ RTX 4090 ส่วน Mac ใช้ Apple M5

### การรู้จำเสียงพูด

| โมเดล | **Windows CPU** | Windows CUDA | Mac Metal |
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

### การแปลเสียงพูดโดยตรง

| โมเดล | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3.0×** | 39.1× | 6.4× |
| Index-Echo S2TT 9B | **0.82×** | 12.6× | 2.0× |

### การแปลคำบรรยาย

| โมเดล | **Windows CPU** | Windows CUDA | Mac Metal |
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

### การแยกแทร็กเสียง

| โมเดล | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7.8×** | 25.1× | 16.0× |
| B62 | **2.4×** | 19.6× | 3.3× |
| BS-Karaoke + BS-SW | **0.92×** | 10.4× | 2.1× |

— คือไม่มีผลวัดที่เผยแพร่ การแปลคำบรรยายอ้างอิงช่วงเวลาของคำบรรยายต้นฉบับ

[อินพุต วิธีวัด และการเปรียบเทียบเอนจิน](../benchmarks.md#offline-throughput)

<a id="opencc-live"></a>

## OpenCC Live · คำบรรยายสด การพิมพ์ด้วยเสียง และการประชุม

เลือกภาษาและอุปกรณ์ เปลี่ยนโมเดลที่แนะนำได้ ระบบจะดาวน์โหลดไฟล์ที่ขาดเมื่อเริ่มงาน ตั้งค่าแหล่งดาวน์โหลดแยกกันในแต่ละโหมด

- **เสียงและวิดีโอ** — เลือกแอปก่อนหรือระหว่างเล่น แล้วเปิดคำบรรยาย เสียงระบบรวมเสียงแอปอื่นและการแจ้งเตือนด้วย ตามค่าเริ่มต้นเมื่อหยุดจะไม่บันทึกเสียงหรือคำบรรยาย
- **พิมพ์ด้วยเสียงที่เคอร์เซอร์** — ตั้งค่าไมโครโฟนและปุ่มลัด วางเคอร์เซอร์ในช่อง กดปุ่มลัดค้างไว้แล้วพูด ปล่อยปุ่มเพื่อแทรกข้อความครั้งเดียว ในโหมดสลับให้กดอีกครั้งเพื่อจบ กด Esc เพื่อยกเลิก
- **ถอดเสียงการประชุม** — เลือกแอปประชุมและไมโครโฟนโดยไม่เลือกเสียงซ้ำ ขออนุญาตก่อนเริ่ม เมื่อหยุดให้บันทึก MP3 และ SRT สำหรับวิดีโอ ให้เปิดการบันทึกก่อนเริ่ม

อนุญาตให้ใช้ไมโครโฟน บน macOS ให้สิทธิ์บันทึกเสียงระบบและการช่วยการเข้าถึงเพื่อแทรกข้อความด้วย

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/th/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/th/macos.html#live) · [ข้อมูลและวิธีวัด](../live-performance.md)

### คำบรรยายบนหน้าจอ

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — ไม่พบความล่าช้าเพิ่มขึ้นอย่างต่อเนื่องในห้านาทีสุดท้าย

เวลาหน่วงของข้อความท้ายประโยคที่จับคู่ได้เมื่อเล่นด้วยความเร็วปกติ (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### ข้อความแรก / ข้อความสุดท้าย / ความเร็วในการคำนวณ

ค่ามัธยฐานของเวลาตอบสนองของเอนจินเป็นวินาที นับจากเริ่มพูดถึงข้อความแรก และจากพูดจบถึงข้อความสุดท้าย ความเร็วคือความยาวเสียงหารด้วยเวลาคำนวณ

| โมเดล | ตัวอย่าง | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* อย่างน้อยครึ่งหนึ่งของช่วงที่จับคู่ได้ยืนยันข้อความแล้วเมื่อพูดจบ

### เปรียบเทียบโมเดลเดียวกัน

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | ความเร็วในการคำนวณ | CER |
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

## ดาวน์โหลด

[OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0)

[Windows x64 · EXE](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) · [macOS arm64 · DMG](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) · [SHA-256](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt)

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

## ข่าวสาร

**[2.0.0](../RELEASE-v2.0.0.md)** · เลือก OpenCC สำหรับไฟล์ หรือ OpenCC Live สำหรับคำบรรยายสด การพิมพ์ด้วยเสียง และการประชุม เมื่อต้องการสลับให้จบงานแล้วกลับหน้าหลัก

**[1.3.1](../RELEASE-v1.3.1.md)** · ถ้า Studio ยังไม่ได้เปิดเพลง ให้เลือก StemDeck · New song ใน OpenCC แล้วคลิก Send to host จากนั้น StemDeck จะบันทึกและเปิดเพลงใหม่พร้อมแทร็กที่ได้รับ หากต้องการเพิ่มแทร็กในเพลงเดิม ให้เลือกเพลงที่เปิดอยู่

**[1.3.0](../RELEASE-v1.3.0.md)** · **แปลเสียงพูดโดยตรง**

เปิดไฟล์หรือ URL ที่รองรับ เลือกถอดเสียงและแปล ตั้งภาษาต้นทางเป็นภาษาจีน แล้วเลือกรุ่นถอดเสียง Index-Echo S2TT 2B หรือ 9B เลือกภาษาอังกฤษ ญี่ปุ่น หรือสเปนเป็นภาษาปลายทาง Echo ทำทั้งสองขั้นตอนจึงซ่อนช่องเลือกรุ่นแปลแยกต่างหาก

เลือกคำบรรยายสองภาษาแล้วเริ่มประมวลผล ตรวจสอบแต่ละคู่ก่อนบันทึกเป็น SRT หรือส่งไปยังแอปปลายทาง ทั้งสองบรรทัดใช้เวลาเริ่มและสิ้นสุดเดียวกัน

- ASR · Rumble-2-Flash 0.5B · Fluid Speech Pro · Hojo ASR v1.5
- MT · Hy-MT3 1.8B / 7B · PLaMo 3 Translate 0.8B / 2B · Index-NativeLong 9B v1.1
- [Windows](https://lindazhang1220-rgb.github.io/OpenCC/th/windows.html#echo) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/th/macos.html#echo) · [Built with PLaMo · CC BY 4.0](../../MODEL-WEIGHTS.md#opencc-130-model-notices)

**[1.2.2](../RELEASE-v1.2.2.md)** · **คำบรรยายสองภาษา**. เลือกถอดเสียงและแปล แล้วเลือกคำบรรยายสองภาษาในส่วนเนื้อหาผลลัพธ์ ข้อความต้นฉบับและคำแปลของแต่ละช่วงใช้เวลาเริ่มและสิ้นสุดเดียวกัน เลือกหน้าต่างปลายทางแล้วส่งผลลัพธ์ หรือบันทึกเป็นไฟล์ SRT ใหม่

<img src="../user-manual/assets/windows-bilingual-122.png" width="620" alt="คำบรรยายสองภาษา">

**[1.2.1](../RELEASE-v1.2.1.md)** แยกเสียงจากไฟล์ในเครื่องหรือ URL ที่รองรับเป็นเจ็ดแทร็กด้วย B400, B62 หรือ Ensemble บันทึกแทร็กที่เลือกเป็นไฟล์ WAV หรือส่งไปยัง StemDeck หรือ Audacity [Windows](https://lindazhang1220-rgb.github.io/OpenCC/th/windows.html#stem-separation) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/th/macos.html#stem-separation)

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

เลือกไอคอนเฟืองด้านขวาบน หัวข้อการตั้งค่าจะแสดง OpenCC 2.0.0

- เลือกภาษาของหน้าจอหรือใช้ภาษาของโปรแกรมโฮสต์หรือระบบ รูปลักษณ์จะตามการตั้งค่าระบบ
- เลือกอัตโนมัติ, Hugging Face หรือ ModelScope แต่ละโฟลเดอร์โมเดลจะจำแหล่งดาวน์โหลดของตนเอง โฟลเดอร์ใหม่เริ่มที่อัตโนมัติ
- เลือกโฟลเดอร์โมเดลแล้วเปิด OpenCC ใหม่ ไฟล์เดิมยังอยู่ที่เดิม โฟลเดอร์ว่างอาจต้องดาวน์โหลดโมเดลและเครื่องมือสื่ออีกครั้ง
- เลือกโฟลเดอร์เริ่มต้นเมื่อบันทึกไฟล์คำบรรยายใหม่ การตั้งค่ามีผลทันที และสามารถคืนค่าเริ่มต้นได้

ในหน้าการตั้งค่า คุณสามารถเปลี่ยนหรือเปิดโฟลเดอร์ที่ใช้ดาวน์โหลดไฟล์เสียงและวิดีโอได้โดยตรง

## การแก้ไขปัญหา

หากไม่เห็นหน้าต่าง ให้ตรวจการเชื่อมต่อและเส้นทางไฟล์ หากต้องการส่งไปยัง Buzz ให้เปิดหน้าต่างประวัติของ Buzz หรือส่งออก SRT หรือสร้างผลใหม่สำหรับหน้าต่างอื่น

## โมเดลและประสิทธิภาพ

- **การรู้จำเสียงพูด** · Qwen3-ASR 0.6B, Qwen3-ASR 1.7B, Orukeet, Whisper large-v3, Whisper large-v3-turbo, Canary 1B v2, Cohere general, Cohere Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3, Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5
- **การแปลคำบรรยาย** · Index-Translate 2B, Index-Translate 9B, HY-MT2 1.8B, HY-MT2 7B, TranslateGemma 4B, TranslateGemma 12B, Hy-MT3 1.8B, Hy-MT3 7B, PLaMo 3 Translate 0.8B, PLaMo 3 Translate 2B, Index-NativeLong 9B v1.1
- **S2TT** · Index-Echo S2TT 2B, Index-Echo S2TT 9B

Windows x64 รองรับ CPU และ NVIDIA CUDA ส่วน Apple Silicon ใช้ Metal ตารางแสดงตัวเลือกของแต่ละโมเดล เอนจินอนุมานต้นทาง ข้อมูลนำเข้า เวลา และคำสั่งสำหรับทำการทดสอบซ้ำ [โมเดลและผลการวัด](../benchmarks.md)

ระบบอาจดาวน์โหลดค่าน้ำหนักโมเดลเมื่อใช้งานครั้งแรก

| โมเดลและประสิทธิภาพ · 1.3.0 | Windows CPU | NVIDIA CUDA | Apple Metal |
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

[ผลการทดสอบและวิธีวัดทั้งหมด](../benchmarks.md)

### BS-RoFormer ที่เราฝึกเองสำหรับแยกเสียงเจ็ดแทร็ก

เราฝึก B400 ให้แยกเสียงร้องหลัก เสียงประสาน กีตาร์ กลอง เบส เปียโน และเครื่องดนตรีอื่นในครั้งเดียว กำลังตรวจสอบผลการวัดของรุ่นก่อนหน้าด้วยเครื่องมือเนทีฟที่ไม่ใช้ Python [ผลทดสอบการแยกเสียง](../benchmarks.md#stem-separation)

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
