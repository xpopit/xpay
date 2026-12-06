# xPay Notification Forwarder

APK แยกสำหรับ Android 8 ขึ้นไป ใช้ Notification Listener ของระบบและไม่มี launcher หรือหน้าจอแอป เซิร์ฟเวอร์กำหนดรายชื่อ package ต่อเครื่องและรับ log ผ่าน HTTPS

## ตั้งเซิร์ฟเวอร์

1. คัดลอก `devices.example.json` เป็นไฟล์ config นอก repo ใช้ token สุ่ม 32 ไบต์ต่อเครื่อง (`openssl rand -hex 32`) เก็บเฉพาะ SHA-256 ของ token ใน `token_sha256` และใส่ package ที่ต้องการรับแจ้งเตือน ตั้ง `include_content` เป็น `true` เฉพาะเมื่อเครื่องนั้นต้องส่งชื่อเรื่องและข้อความ ค่าเริ่มต้นส่ง package และเวลาแจ้งเตือน
2. รัน `python3 server.py --config /path/to/devices.json --database /path/to/logs.sqlite` แล้วตั้ง HTTPS reverse proxy ไปที่ `127.0.0.1:8787` ด้วย certificate ที่ Android เชื่อถือ ให้สิทธิ์อ่านไฟล์ config และฐานข้อมูลเฉพาะบัญชีที่ดูแล service
3. เปลี่ยน config ด้วยการสลับไฟล์แบบ atomic เซิร์ฟเวอร์อ่าน config ใหม่ทุก request ลบเครื่องออกจากไฟล์เพื่อเพิกถอน token ดูข้อมูลจาก SQLite ด้วย `SELECT device, received_at, payload FROM logs ORDER BY received_at DESC LIMIT 50;`

`GET /v1/config` คืน policy ของเครื่อง ส่วน `POST /v1/logs` รับ event ที่มี UUID ทั้งสอง endpoint ใช้ Bearer token ประจำเครื่อง เซิร์ฟเวอร์บันทึก UUID เดิมของเครื่องเดิมครั้งเดียว

event ประเภท notification มี field `package`, `posted_at_ms`, `label` เสมอ (`label` สูงสุด 255 อักขระ) ส่วน `title`, `text`, `bigtext`, `subtext`, `infotext` ส่งเมื่อ `include_content` เป็น true (ทุก field ตัดที่ 2048 อักขระ) `key` ที่เครื่องส่งมาใช้สำหรับ dedup ฝั่งเครื่องเท่านั้น เซิร์ฟเวอร์ไม่บันทึก

ผู้ดูแลอ่านประวัติผ่าน `GET /v1/logs?limit=50&package=com.example.app` (limit 1–500, `package` ไม่บังคับ) ด้วย token ของเครื่องนั้น — คืนเฉพาะ event ของเครื่องตัวเอง เรียงใหม่สุดก่อนพร้อม `received_at` หรืออ่าน SQLตรง ๆ ด้วย `SELECT device, received_at, payload FROM logs ORDER BY received_at DESC LIMIT 50;` เครื่องที่ online จะมี `last_seen` ในตาราง `device_state` อัปเดตทุกครั้งที่ผ่าน authentication (`SELECT device, last_seen FROM device_state;`)

## ติดตั้ง APK

ใช้ JDK 21, Android SDK Platform 35, Build Tools 35.0.0 และ Android NDK (ให้ `build.sh` เลือกจาก `$ANDROID_HOME/ndk` ล่าสุดหรือตั้ง `ANDROID_NDK_HOME` เอง) ติดตั้ง Rust ผ่าน rustup แล้ว `cargo install cargo-ndk` และ `rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android` ตั้ง `JAVA_HOME` และ `ANDROID_HOME` แล้วรัน `./build.sh` — สคริปต์ build ไลบรารี native (`native/` ด้วย `cargo ndk` 3 ABI) ห่อเป็น `libxpay_forwarder_core.so` ใน APK และคุม logic dedup ของคิว (เทสต์ด้วย `cargo test` ใน `native/`) ตั้ง `FORWARDER_KEYSTORE` เป็นพาธ absolute ของ keystore สำหรับ build ที่จะนำไปใช้งานจริง ไฟล์อยู่ที่ `build/xpay-notification-forwarder.apk`

- **เครื่องที่จัดการด้วย MDM** ตั้ง managed configuration ของ `io.xpay.forwarder` โดยใส่ `server_url` เป็น HTTPS origin และ `device_token` เป็น token ของเครื่อง
- **เครื่องทดสอบผ่าน ADB** build แบบ debug โดยไม่ตั้ง `FORWARDER_KEYSTORE` ติดตั้ง APK แล้วใช้ไฟล์ local `enrollment.json` ที่มี key สองตัวเดียวกับ MDM ส่งผ่าน stdin หลังตั้งค่าให้ลบไฟล์ที่มี token ออกจากเครื่องที่ใช้ทดสอบ

```sh
adb install -r build/xpay-notification-forwarder.apk
adb shell 'run-as io.xpay.forwarder mkdir -p files'
adb shell 'run-as io.xpay.forwarder sh -c "cat > files/enrollment.tmp && mv files/enrollment.tmp files/enrollment.json"' < enrollment.json
adb shell am start -a android.settings.ACTION_NOTIFICATION_LISTENER_SETTINGS
```

เปิด **Notification access** ให้ xPay Notification Forwarder ใน Android Settings ครั้งแรก ชื่อเมนูอาจต่างกันตามรุ่น หลังเปิดสิทธิ์ service จะเริ่มดึง config และ Android จะจัดรอบซิงก์ประมาณทุก 15 นาที เวลาอาจเลื่อนตาม Doze หรือนโยบายเครื่อง แจ้งเตือนใหม่ที่ตรง policy จะขอรอบส่งเพิ่ม แจ้งเตือนที่มี key และเนื้อหาซ้ำกับรายการที่ยังรอในคิวจะถูกข้ามไม่ให้ทับรายการอื่น คิวเก็บสูงสุด 100 รายการและส่งจำนวนรายการที่ตกหล่นเมื่อเชื่อมต่อได้อีกครั้ง (รวมจำนวนที่ถูกทิ้งเพราะ config lease หมดอายุ) เครื่องจะหยุดรับ event ใหม่เมื่อ config ที่ยืนยันล่าสุดเกินหนึ่งชั่วโมง การส่งคิวต้องดึง config ปัจจุบันสำเร็จก่อน
