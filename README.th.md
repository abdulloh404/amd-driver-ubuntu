# AMD Driver Ubuntu

[English](README.md)

AMD Driver Ubuntu เป็นโครงการออกแบบศูนย์ควบคุม GPU ของ AMD บน Ubuntu โดยทำงานร่วมกับ AMDGPU kernel driver ของระบบ เป้าหมายแรกคือให้ปรับความอิ่มตัวของสีแยกตามจอที่รองรับบน GNOME Wayland

**ต้นแบบระยะที่ 1** เป้าหมายเริ่มต้นคือ Ubuntu 22.04, GNOME Wayland และ Mutter 42.9 ซอร์ส C สำหรับปรับสีจอและส่วนจับภาพของ ScreenVeil อยู่ใน branch `ubuntu/42.9-0ubuntu9-base` ของ Mutter fork เดียวกัน [Mutter fork](https://github.com/abdulloh404/mutter/tree/ubuntu/42.9-0ubuntu9-base)

![เส้นทางปรับสีตามแผน จากแอปหรือ CLI ผ่าน Mutter และ DRM/KMS ไปยังจอภาพ](documents/images/display-color-pipeline.th.svg)

## ระยะที่ 1

- ปรับ ดูตัวอย่าง ยืนยัน และรีเซ็ตความอิ่มตัวของสีแยกตามจอที่รองรับ
- ใช้เส้นทาง DRM/KMS atomic ใน native backend ของ Mutter และเมทริกซ์แปลงสี (CTM) ของ CRTC
- รักษาการคาลิเบรตสีและ Night Light ของเดสก์ท็อป หากยืนยันไม่ได้ว่าเส้นทางปรับสีทำงานร่วมกันได้ ให้ปิดการปรับความอิ่มตัวของสีสำหรับการจัดจอนั้น
- สร้างส่วนปรับสีจอและส่วนจับภาพของ ScreenVeil จากซอร์สรุ่นเดียวกันเป็นชุดแพ็กเกจ Mutter ชุดเดียว

ต้นแบบตรวจจอ AMDGPU ที่ต่ออยู่แบบหนึ่งจอต่อ CRTC โดยคง lookup table ของเดสก์ท็อปไว้ จอที่ใช้ CRTC ร่วมกัน จอแบบ tiled และ CRTC ที่ส่วนอื่นจัดการ CTM อยู่จะแสดงว่าใช้ฟังก์ชันไม่ได้ ช่วง 0–150% เป็นช่วงทดลอง และทุกค่าที่ขอปรับต้องผ่านการตรวจกับ kernel

ผล `modetest` ที่ผู้ใช้ส่งมาพบ `CTM`, `DEGAMMA_LUT` และ `GAMMA_LUT` บน CRTC 4 ตัว ยังต้องตรวจผล test-only, การ commit จริง, สีที่จอ, การย้อนค่า และการทำงานร่วมกับการจับภาพของ ScreenVeil ใน Wayland session

## การ build

แอปเดสก์ท็อปและ CLI ใช้ Rust 1.92 ขึ้นไปและ GTK 4.6 บน Ubuntu 22.04 ใช้แพ็กเกจพัฒนา GTK ชื่อ `libgtk-4-dev`

```sh
make build
```

เตรียม build dependencies ของ Mutter สำหรับ Ubuntu แล้วใช้ `make mutter-build` เพื่อคอมไพล์ส่วน Mutter โดย Meson จะดึง commit ที่ตรึงไว้จาก `abdulloh404/mutter` ขั้นตอน build จะส่งออกซอร์สไปยังไดเรกทอรีใหม่ใต้ `target/` แล้วลงชุดแพตช์ Ubuntu ตาม quilt series [Commit ที่ตรึงไว้ใน mutter.wrap](mutter/subprojects/mutter.wrap)

```sh
make mutter-build
```

### สร้างแพ็กเกจสำหรับทดสอบ Display P1

สร้างแอป CLI และชุดแพ็กเกจ Mutter ที่ใช้เลขรุ่นตรงกันได้ในคำสั่งเดียว

```sh
make build MUTTER_PACKAGE=1
```

เมื่อ build เสร็จ ระบบจะแจ้งตำแหน่งไฟล์ `.deb` ทั้งสี่ใต้ `target/mutter-packages/` ใช้ `mutter`, `mutter-common`, `libmutter-10-0` และ `gir1.2-mutter-10` จากผล build ชุดเดียวกัน ถ้าต้องการ build เฉพาะแพ็กเกจ Mutter ทั้งสี่ ใช้ `make mutter-package`

ใช้ `make mutter-install` เพื่อ build และติดตั้งแพ็กเกจ Mutter ทั้งสี่พร้อมกันผ่าน APT จากนั้นออกจากระบบแล้วเข้าใหม่เพื่อให้ Wayland session โหลด Mutter รุ่นใหม่ ก่อนติดตั้งให้เก็บแพ็กเกจทั้งสี่ของชุดเดิมที่ใช้งานได้ไว้ในที่ที่เข้าถึงได้จาก text console เพื่อให้คืนแพ็กเกจเดิมได้หาก GNOME เริ่มไม่ได้ [วิธีกู้คืนแพ็กเกจของ ScreenVeil](https://github.com/abdulloh404/screen-veil/blob/2d14f185f8151ad1e936ebf8ec50e5ef0b5f0aca/mutter/README.md#back-up-and-restore-ubuntu-packages)

ใช้ `make install` เพื่อ build และติดตั้งแอปเดสก์ท็อปกับ CLI สำหรับผู้ใช้ปัจจุบัน ไบนารีจะอยู่ที่ `~/.local/bin` และตัวเปิด **AMD Driver Ubuntu** จะอยู่ที่ `$XDG_DATA_HOME/applications` (ค่าเริ่มต้น `~/.local/share/applications`)

เมื่อเข้าสู่ Wayland session ที่ใช้ Mutter รุ่นที่รองรับการปรับสีจอ ใช้ `make run` เพื่อเปิดแอปเดสก์ท็อป หรือเรียก `target/debug/amd-driverctl list` ส่วน CLI ใช้ `preview MONITOR PERCENT` เพื่อดูตัวอย่างและยืนยันในเทอร์มินัล หรือใช้ `reset MONITOR` เพื่อคืนค่าพื้นฐาน ใช้ ID ของจอจากผล `list` ล่าสุด

บริการเก็บค่าที่ยืนยันแล้วใน `$XDG_CONFIG_HOME/amd-driver-ubuntu/display-color.ini` หากต้องการปิดบริการและการใช้ค่าที่บันทึกไว้อัตโนมัติใน GNOME session ถัดไป ให้สร้างไฟล์ `disable-display-color` ในไดเรกทอรีเดียวกันก่อนเข้าสู่ระบบ ถ้าไม่ได้ตั้ง `XDG_CONFIG_HOME` ให้ใช้ไดเรกทอรีใต้ `~/.config`

## เอกสารออกแบบ

- [แผนระยะที่ 1 หลักฐาน วิธีตรวจสอบ และการย้อนกลับ](documents/phase-1-display-color.th.md)
- [สถาปัตยกรรมศูนย์ควบคุม](documents/architecture.th.md) พร้อมขอบเขตสำหรับโมดูลติดตาม GPU, ปรับแต่ง GPU, ควบคุมพัดลม และโปรไฟล์เกมในอนาคต
