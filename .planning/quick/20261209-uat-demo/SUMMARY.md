# ผลตรวจคู่มือเดโม

- Worktree `/Volumes/M2_1TB/xdev/xPay`, branch `checkpoint/baseline-gitmodules-ci`, HEAD `50df424f`
- ZIP สร้างจาก `/tmp/xpay-r2-candidate`, branch `r2-usable`, HEAD `758cc0312a79a5b76ff17786666ba3bc20860e7e`
- แตก ZIP ในไดเรกทอรีชั่วคราวโดยไม่มี Git checkout แล้วรัน `go test ./examples/deposit-withdraw-sandbox -count=1 -v` — exit 0, TestDepositWithdrawFlow และ TestConcurrentDeposits ผ่าน
- `go run ./examples/deposit-withdraw-sandbox` เปิดพอร์ต 8060 ได้ การตรวจ HTTP ออกด้วย exit 0 และได้ 200 ทั้ง 4 ขั้น ยอด 0.00 → 100.00 → 100.00 (ยอดเงินไม่เพียงพอ) → 50.00
- ลิงก์นำทางและหัวข้อชุด QA 13 ชุดตรวจด้วย Python ออกด้วย exit 0 ชุด QA เต็มยังไม่ได้รันซ้ำ

## Browser E2E notebook

- Notebook `xpay-deposit-withdraw-e2e.ipynb` อยู่ข้าง ZIP เดโมในโฟลเดอร์ artifact ของแชต
- `JUPYTER_PATH=/tmp/xpay-uat-notebook-env/share/jupyter /tmp/xpay-uat-notebook-env/bin/python /tmp/xpay-run-notebook.py` — exit 0, รัน 6 code cells ผ่าน Chromium ด้วย Playwright ยอด 0.00 → 100.00 → 100.00 (ยอดเงินไม่เพียงพอ) → 50.00, ประวัติ 3 รายการ, ปิดระบบสำเร็จ
- ชุด QA 13 ชุดยังไม่ได้รันซ้ำ
