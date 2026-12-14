# PromptPay QR in Rust (EMVCo · Bank of Thailand)

Generates merchant-presented **PromptPay** QR codes for the two standard
recipient types, using the [`promptpay-rs`](https://crates.io/crates/promptpay-rs)
crate together with [`qrcode`](https://crates.io/crates/qrcode) for rendering,
and cross-checks every payload with the independent
[`promptparse`](https://crates.io/crates/promptparse) crate:

| Recipient | Input | EMVCo tag 29 sub-tag | Normalised target |
| --- | --- | --- | --- |
| Thai national ID (13 digits) | `1234567890123` | `02` (National ID / Tax ID) | as-is, 13 digits |
| Thai mobile number | `0812345678`, `+66812345678`, `0066812345678` | `01` (MSISDN) | `0066812345678` |

Both static (no amount, point-of-initiation `11`) and dynamic (with THB
amount, `12`) payloads are supported.

## Run

```bash
cargo test          # 10 EMVCo/BOT conformance tests
cargo run           # writes out/*.png and verifies each QR decodes back
cargo clippy --all-targets
cargo fmt --check
```

`cargo run` prints each payload, saves a PNG, decodes it with `quircs`, and
asserts the decoded string equals the payload it was rendered from.

## What the tests prove

* `phone_dynamic_matches_bot_canonical_sample` — the phone payload for
  `0812345678` @ THB 123.45 is **byte-identical** to the Bank of Thailand
  canonical sample used by the Go reference test
  `paymux-thai/connectors/promptpay/qr_test.go` (`TestThaiQRKnownPayload`),
  for all three accepted phone input shapes.
* `national_id_dynamic_payload_structure` / `national_id_static_payload_structure`
  — 13-digit ID lands in sub-tag `02`, AID `A000000677010111` inside tag `29`,
  currency `764`, country `TH`, ascending top-level tag order, valid tag `63`
  CRC.
* `raw_promptpay_rs_crc_is_ccitt_false` + `crc16_known_vectors` — tag `63`
  checksum is CRC-16/CCITT-FALSE (check value `123456789 → 0x29B1`),
  verified with an independent implementation.
* `promptparse_validates_promptpay_rs_payloads` /
  `promptparse_generator_parity` — the separate `promptparse` crate parses our
  payloads (`ProxyType::Msisdn` / `ProxyType::NatId`, target, amount) and its
  generator produces identical payloads after canonical TLV ordering.
* `qr_png_round_trip_for_both_recipient_types` — `qrcode` renders each payload
  to a grayscale PNG and `quircs` decodes it back to the exact payload string.
* `rejects_invalid_inputs` — malformed phones, wrong-length national IDs, and
  zero/negative/sub-satang amounts are rejected.

## Note on tag ordering

`promptpay-rs` emits top-level tags as `00,01,29,58,53,54`; the BOT canonical
layout (and the Go reference) is ascending `00,01,29,53,54,58`. The builder
re-sorts the top-level TLVs and recomputes the tag `63` CRC via
`canonicalize()` — no field values are changed, and the result byte-matches the
BOT sample.

## References

* Bank of Thailand — Thai QR Payment Standard (EMVCo Merchant Presented Mode)
* `paymux-thai/connectors/promptpay/qr.go` and `qr_test.go` (repo Go reference)
* `docs.rs/promptpay-rs`, `docs.rs/promptparse`, `docs.rs/qrcode`
