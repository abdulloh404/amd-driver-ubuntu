# AMD Driver Ubuntu

[English](README.md)

AMD Driver Ubuntu เป็นโครงการออกแบบศูนย์ควบคุม GPU ของ AMD บน Ubuntu โดยทำงานร่วมกับ AMDGPU kernel driver ของระบบ เป้าหมายแรกคือให้ปรับความอิ่มตัวของสีแยกตามจอที่รองรับบน GNOME Wayland

**ต้นแบบระยะที่ 1** เป้าหมายเริ่มต้นคือ Ubuntu 22.04, GNOME Wayland และ Mutter 42.9 โดยใช้แพ็กเกจ Ubuntu รุ่น `42.9-0ubuntu9` เป็นฐานเดียวกับ ScreenVeil

![เส้นทางปรับสีตามแผน จากแอปหรือ CLI ผ่าน Mutter และ DRM/KMS ไปยังจอภาพ](documents/images/display-color-pipeline.th.svg)

## ระยะที่ 1

- ปรับ ดูตัวอย่าง ยืนยัน และรีเซ็ตความอิ่มตัวของสีแยกตามจอที่รองรับ
- ใช้เส้นทาง DRM/KMS atomic ใน native backend ของ Mutter และเมทริกซ์แปลงสี (CTM) ของ CRTC
- รักษาการคาลิเบรตสีและ Night Light ของเดสก์ท็อป หากยืนยันไม่ได้ว่าเส้นทางปรับสีทำงานร่วมกันได้ ให้ปิดการปรับความอิ่มตัวของสีสำหรับการจัดจอนั้น
- แยกแพตช์ปรับสีออกจากแพตช์จับภาพของ ScreenVeil เพื่อให้ประกอบทั้งคู่ในชุดแพ็กเกจ Mutter รุ่นเดียวกันได้

ต้นแบบตรวจจอ AMDGPU ที่ต่ออยู่แบบหนึ่งจอต่อ CRTC โดยคง lookup table ของเดสก์ท็อปไว้ จอที่ใช้ CRTC ร่วมกัน จอแบบ tiled และ CRTC ที่ส่วนอื่นจัดการ CTM อยู่จะแสดงว่าใช้ฟังก์ชันไม่ได้ ช่วง 0–150% เป็นช่วงทดลอง และทุกค่าที่ขอปรับต้องผ่านการตรวจกับ kernel

ผล `modetest` ที่ผู้ใช้ส่งมาพบ `CTM`, `DEGAMMA_LUT` และ `GAMMA_LUT` บน CRTC 4 ตัว การทดสอบ atomic CTM แบบ test-only, การ commit จริง และผลสีที่ปรากฏบนจอยังไม่ได้รับการยืนยัน

## การ build

แอปเดสก์ท็อปและ CLI ใช้ Rust 1.92 ขึ้นไปและ GTK 4.6 บน Ubuntu 22.04 ใช้แพ็กเกจพัฒนา GTK ชื่อ `libgtk-4-dev`

```sh
make build
```

หากต้องการคอมไพล์ส่วน Mutter ในคำสั่งเดียวกัน ให้กำหนด `MUTTER_DSC` เป็นไฟล์ Ubuntu `mutter_42.9-0ubuntu9.dsc` โดยวางไฟล์ซอร์สอีกสองไฟล์ไว้ข้างกันและเตรียม build dependencies ของ Mutter ให้ครบ กำหนด `SCREENVEIL` เป็นตำแหน่ง checkout ของ ScreenVeil เพื่อใช้แพตช์ของ ScreenVeil ก่อน การ build ใช้ไดเรกทอรีใหม่ใต้ `target/` และคงแพ็กเกจที่ติดตั้งในระบบไว้

```sh
make build MUTTER_DSC=/path/to/mutter_42.9-0ubuntu9.dsc SCREENVEIL=/path/to/screen-veil
```

### สร้างแพ็กเกจสำหรับทดสอบ Display P1

สร้างแอป CLI และชุดแพ็กเกจ Mutter ที่ใช้เลขรุ่นตรงกันได้ในคำสั่งเดียว

```sh
make build MUTTER_PACKAGE=1 \
  MUTTER_DSC=/path/to/mutter_42.9-0ubuntu9.dsc \
  SCREENVEIL=/path/to/screen-veil
```

เมื่อ build เสร็จ ระบบจะแจ้งตำแหน่งไฟล์ `.deb` ทั้งสี่ใต้ `target/mutter-packages/` ใช้ `mutter`, `mutter-common`, `libmutter-10-0` และ `gir1.2-mutter-10` จากผล build ชุดเดียวกัน หากต้องการชุดที่มีเฉพาะแพตช์ Display Color ให้เอา `SCREENVEIL` ออกจากคำสั่ง

ก่อนติดตั้งบนเครื่องทดสอบ ให้เก็บแพ็กเกจทั้งสี่ของชุดเดิมที่ใช้งานได้ไว้ในที่ที่เข้าถึงได้จาก text console ติดตั้งแพ็กเกจใหม่ทั้งสี่พร้อมกันผ่าน APT หาก GNOME เริ่มไม่ได้ ให้เข้า text console แล้วคืนแพ็กเกจทั้งชุด [วิธีกู้คืนแพ็กเกจของ ScreenVeil](https://github.com/abdulloh404/screen-veil/blob/2d14f185f8151ad1e936ebf8ec50e5ef0b5f0aca/mutter/README.md#back-up-and-restore-ubuntu-packages)

เมื่อเข้าสู่ Wayland session ที่ใช้ Mutter พร้อมแพตช์ที่รองรับ ให้เรียก `target/debug/amd-driver-desktop` หรือ `target/debug/amd-driverctl list` ส่วน CLI ใช้ `preview MONITOR PERCENT` เพื่อดูตัวอย่างและยืนยันในเทอร์มินัล หรือใช้ `reset MONITOR` เพื่อคืนค่าพื้นฐาน ใช้ ID ของจอจากผล `list` ล่าสุด

บริการเก็บค่าที่ยืนยันแล้วใน `$XDG_CONFIG_HOME/amd-driver-ubuntu/display-color.ini` หากต้องการปิดบริการและการใช้ค่าที่บันทึกไว้อัตโนมัติใน GNOME session ถัดไป ให้สร้างไฟล์ `disable-display-color` ในไดเรกทอรีเดียวกันก่อนเข้าสู่ระบบ ถ้าไม่ได้ตั้ง `XDG_CONFIG_HOME` ให้ใช้ไดเรกทอรีใต้ `~/.config`

## เอกสารออกแบบ

- [แผนระยะที่ 1 หลักฐาน วิธีตรวจสอบ และการย้อนกลับ](documents/phase-1-display-color.th.md)
- [สถาปัตยกรรมศูนย์ควบคุม](documents/architecture.th.md) พร้อมขอบเขตสำหรับโมดูลติดตาม GPU, ปรับแต่ง GPU, ควบคุมพัดลม และโปรไฟล์เกมในอนาคต
