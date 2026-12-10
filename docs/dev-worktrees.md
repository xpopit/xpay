# Dev worktrees (SSH-friendly)

แยก checkout ตามสายงาน เพื่อเปิดหลาย Cursor / SSH session พร้อมกัน โดยไม่ชน branch

## โครงบน disk

อยู่ข้าง ๆ checkout หลัก (`xPay`):

| slot | path | branch | โฟกัส |
|------|------|--------|--------|
| main | `…/xPay` | `main` | รวม / merge |
| frontend | `…/xPay-frontend` | `wt/frontend` | `frontend/` |
| backend | `…/xPay-backend` | `wt/backend` | `cmd/`, `internal/`, `pkg/` |
| connectors | `…/xPay-connectors` | `wt/connectors` | `connectors/` |
| modules | `…/xPay-modules` | `wt/modules` | `internal/` + `sdk/` |
| payment-tester | `…/xPay-payment-tester` | `feat/payment-test-app` | `examples/payment-tester/` |

## คำสั่ง

```bash
./scripts/worktrees.sh setup      # สร้างทั้งหมด (ซ้ำได้)
./scripts/worktrees.sh list
./scripts/worktrees.sh paths
./scripts/worktrees.sh ssh-hint
./scripts/worktrees.sh remove frontend
```

หรือ `make worktrees` / `make worktrees-paths`

## SSH / Cursor

1. Remote-SSH เข้าเครื่อง แล้วเปิด `xpay.dev.code-workspace` (multi-root)<br>
   หรือเปิดทีละโฟลเดอร์ `xPay-frontend`, `xPay-backend`, …
2. แต่ละ slot มี branch ของตัวเอง — commit บน branch นั้น แล้ว PR/merge เข้า `main`
3. รัน hub จาก backend worktree; ชี้ `.env` / `data/` ของเครื่องเดียวกันตามที่ใช้อยู่
4. เครื่องใหม่: `git clone … xPay && cd xPay && ./scripts/worktrees.sh setup`

## กฎสั้น ๆ

- อย่าแก้ `main` ยาว ๆ ใน worktree ลูก — ใช้ branch ของ slot
- อย่า `git worktree remove` แล้วลบ branch ทิ้งถ้ายังต้องการงานค้าง
- `node_modules` / `bin/` แยกตาม worktree (ไม่แชร์) — รัน `bun install` / `make build` ใน slot ที่ใช้
