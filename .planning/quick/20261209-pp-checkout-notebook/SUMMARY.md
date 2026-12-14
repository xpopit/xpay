# PromptPay ชุด 13 · ขั้นตอนปลด blocker

- Worktree เอกสาร `/Volumes/M2_1TB/xdev/xPay`, branch `checkpoint/baseline-gitmodules-ci`, HEAD `50df424fabf45f91d0372a155c72761a6ca4eab3`
- Candidate `/private/tmp/xpay-r2-candidate`, branch `r2-usable`, HEAD `758cc0312a79a5b76ff17786666ba3bc20860e7e`, Thai pin `4d1843e2543356f2419fcb71065a3a1865f00701`
- เพิ่มเซลล์ 13A–13C สำหรับ approved Test Hub, origin, key file, preflight, checkout, QR, status และ replay เพิ่มคู่มือเตรียม Hub local และเก็บหลักฐานรอบเดิมแยกจากรอบเสริม
- รัน `go build -o <temp>/thai ./cmd/xpay` ใน xPay Thai ได้ exit 0 เปิด Hub SQLite ชั่วคราวบน loopback และตั้ง app Test กับ recipient fixture
- รันเซลล์ชุด 13 ผ่าน NotebookClient: exit codes 0, 0; API list 200, create 201, checkout 303, PromptPay QR 200, readback 200, replay ได้ payment ID เดิม Dashboard simulation 200 และ Test API อ่าน status=succeeded, livemode=false
- หลักฐานรอบเสริมอยู่ใน `qa-runs/20261209T063414Z-o1b0aiuj/` และลิงก์อยู่ใน `xpay-qa-results.md` ไม่ได้รันชุด 01–12 ซ้ำ
