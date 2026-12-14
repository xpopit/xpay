# PromptPay ผ่านหน้าจอ Chromium

- Worktree เอกสาร `/Volumes/M2_1TB/xdev/xPay`, branch `checkpoint/baseline-gitmodules-ci`, HEAD `50df424fabf45f91d0372a155c72761a6ca4eab3`; candidate `758cc031`, Thai pin `4d1843e`
- `JUPYTER_PATH=/tmp/xpay-uat-notebook-env/share/jupyter /tmp/xpay-uat-notebook-env/bin/python /tmp/xpay-run-pp-ui-notebook.py` — exit 0, รัน 6 เซลล์ Chromium จริงจาก kernel ใหม่
- หน้าร้าน HTTP 200, สร้างรายการ 12.34 บาท HTTP 201 และเห็น QR, Dashboard Test คลิก Simulate verification HTTP 200, หน้าร้านอ่านกลับ HTTP 200 status=succeeded ด้วย payment ID เดิม
- รอบแรก Dashboard อยู่ Live ตามค่าเริ่มต้นจึงได้ 404 เพิ่มขั้นตอนสลับ Test ผ่าน UI แล้วทดสอบจนผ่าน
- หลักฐาน `qa-runs/pp-ui-0bl5nmqd` และโน้ตบุ๊ก `xpay-pp-checkout-ui.ipynb` ชี้จากคู่มือและรายงาน ชุด QA อื่นไม่ถูกรันซ้ำ
