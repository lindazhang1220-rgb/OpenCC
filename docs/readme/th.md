# OpenCC

[English](../../README.md) · [简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [日本語](ja.md) · [한국어](ko.md) · [Español](es.md) · [Français](fr.md) · [Deutsch](de.md) · [Italiano](it.md) · [Português do Brasil](pt-BR.md) · [Русский](ru.md) · [Українська](uk.md) · [العربية](ar.md) · [हिन्दी](hi.md) · [Bahasa Indonesia](id.md) · [Türkçe](tr.md) · [Tiếng Việt](vi.md) · **ไทย** · [Nederlands](nl.md) · [Polski](pl.md) · [Svenska](sv.md)

OpenCC เป็นแอปเดสก์ท็อปสำหรับสร้างคำบรรยายพร้อมรหัสเวลา เปิดได้โดยตรงหรือจากโปรแกรมตัดต่อหรือเครื่องเล่นที่รองรับ เมื่อดาวน์โหลดโมเดลแล้ว แอปจะประมวลผลไฟล์ในเครื่องของคุณ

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

[GitHub Releases](https://github.com/lindazhang1220-rgb/OpenCC/releases) · [OpenCC 1.0.0](../../RELEASE-v1.0.0.md)

- Windows x64 · CPU / NVIDIA CUDA · `OpenCC-1.1.0-Windows-x64.exe`
- macOS 26 · Apple Silicon / Metal · `OpenCC-1.1.0-macOS-arm64.dmg`

## การติดตั้ง

### Windows x64

เรียกใช้ EXE บน Windows x64 หลังติดตั้งให้เปิด OpenCC จากเมนู Start หรือแอปที่รองรับ

### macOS 26 · Apple Silicon

บน Mac ที่ใช้ชิป Apple และ macOS 26 ให้เปิด DMG arm64 แล้วเปิด OpenCC Setup หลังติดตั้งให้เปิด OpenCC จาก Applications

ตัวติดตั้งตรวจพบแอปที่ติดตั้งแล้ว บันทึกงานและปิดแอปเมื่อระบบแจ้ง หากติดตั้งแอปเพิ่มภายหลัง ให้ใช้ Scan for hosts

**Open Anyway** · ลองเปิดแอปก่อน หาก macOS ปิดกั้น ให้ปิดข้อความด้วย Done เปิดเมนู Apple → System Settings → Privacy & Security แล้วเลื่อนไปที่ Security กด Open Anyway ข้าง OpenCC Setup หรือ OpenCC แล้วยืนยัน หากระบบขอรหัสผ่าน ให้ป้อนรหัสผ่านที่ใช้เข้าสู่ระบบ Mac ในหน้าต่างของ macOS แล้วกด OK หากไม่มีปุ่ม ให้ลองเปิดแอปอีกครั้ง [Apple Support](https://support.apple.com/en-us/102445)

## การสร้างคำบรรยาย

เปิด OpenCC จาก Start, Applications หรือโปรแกรมที่รองรับ เลือกไฟล์ในเครื่องหรือวาง URL ที่รองรับ ตรวจภาษาพูด รุ่นแนะนำ และดาวคุณภาพกับความเร็ว แล้วกด Generate ขณะดาวน์โหลดจะแสดงชื่อทรัพยากร เมื่อพร้อมแล้วไฟล์ในเครื่องประมวลผลแบบออฟไลน์ได้

## การส่งและบันทึก

เลือก Receiving window เหนือรายการแล้วกด Send to host หากเปิดจากโปรแกรมจะเลือกหน้าต่างต้นทางไว้ หากเปิดโดยตรง ให้เปิดไฟล์เส้นทางเดียวกันในปลายทาง รวมถึงไฟล์ต้นฉบับที่ดาวน์โหลดจาก URL ใช้ Save as a new subtitle file เพื่อบันทึก SRT แยก เมื่อใช้ URL ให้คัดลอกพาธของไฟล์ที่ดาวน์โหลดจากส่วนสื่ออินพุต แล้วเปิดไฟล์นั้นในแอปโฮสต์

![OpenCC 1.1.0 · ตัวอย่างข้อความพร้อมเวลา](../screenshots/opencc-1.1.0-result-preview.png)

## ใช้งานในโปรแกรมอื่น

- **Windows x64** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, PotPlayer
- **macOS 26** · AutoSubs, Subtitle Edit, Buzz, Aegisub, VLC, IINA

[คู่มือผู้ใช้ · HTML · 21](../OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1)

## การแก้ไขปัญหา

หากไม่เห็นหน้าต่าง ให้ตรวจการเชื่อมต่อและเส้นทางไฟล์ หากต้องการส่งไปยัง Buzz ให้เปิดหน้าต่างประวัติของ Buzz หรือส่งออก SRT หรือสร้างผลใหม่สำหรับหน้าต่างอื่น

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
