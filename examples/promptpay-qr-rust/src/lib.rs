//! PromptPay (AnyID) EMVCo QR generation for Thailand.
//!
//! Builds merchant-presented PromptPay QR payloads for two recipient types:
//!
//! * Thai national ID / citizen ID — 13 digits, Merchant Account Information
//!   sub-tag `02` (promptpay-rs classifies any 13-digit target as `TaxId`,
//!   which is the BOT "National ID / Tax ID" proxy type).
//! * Thai mobile number — 10-digit local form, sub-tag `01`, normalised to
//!   `0066XXXXXXXXX` (13 digits) as required by the Bank of Thailand
//!   Thai QR Payment Standard.
//!
//! Generation uses the [`promptpay_rs`] crate; [`promptparse`] is used by the
//! test suite as an independent parser/generator (cross-crate parity), and
//! [`qrcode`] renders the payload into a scannable PNG.
//!
//! `promptpay-rs` emits the top-level EMVCo tags in the order it was written
//! (`00,01,29,58,53,54`), while the Bank of Thailand canonical sample (and the
//! Go reference in `paymux-thai/connectors/promptpay/qr.go`) uses ascending tag
//! order `00,01,29,53,54,58`. [`canonicalize`] re-sorts the top-level TLVs into
//! ascending order and recomputes the tag `63` CRC — no field values change.

use promptpay_rs::PromptPayQR;
use qrcode::QrCode;

/// PromptPay application ID (EMVCo AID for the Thai QR / PromptPay scheme).
pub const PROMPTPAY_AID: &str = "A000000677010111";

/// Bank of Thailand canonical sample for phone `0812345678` at THB 123.45 —
/// byte-identical to `want` in `paymux-thai/connectors/promptpay/qr_test.go`
/// (`TestThaiQRKnownPayload`), which follows the BOT Thai QR Payment Standard.
pub const BOT_SAMPLE_PHONE_DYNAMIC: &str =
    "00020101021229370016A0000006770101110113006681234567853037645406123.455802TH6304B5E2";

/// CRC-16/CCITT-FALSE (poly `0x1021`, init `0xFFFF`, no reflection, no xorout)
/// — the checksum EMVCo mandates for tag `63`.
pub fn crc16_ccitt_false(data: &str) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for byte in data.bytes() {
        crc ^= u16::from(byte) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
    crc
}

/// Normalise any accepted Thai mobile input to the 10-digit local form
/// `0XXXXXXXXX`.
///
/// Accepts the same three shapes as the Go reference implementation
/// (`paymux-thai/connectors/promptpay/qr.go`): `0XXXXXXXXX` (10 digits),
/// `66XXXXXXXXX` / `+66XXXXXXXXX` (11 digits) and `0066XXXXXXXXX` (13 digits).
/// The national significant number must not start with `0`.
pub fn normalize_phone(raw: &str) -> Result<String, String> {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    let local = match digits.len() {
        10 if digits.starts_with('0') => digits,
        11 if digits.starts_with("66") => format!("0{}", &digits[2..]),
        13 if digits.starts_with("0066") => format!("0{}", &digits[4..]),
        _ => return Err(format!("{raw:?} is not a Thai mobile number")),
    };
    // Mirror the Go guard: "0066012345678" (national number starting with 0)
    // must be rejected.
    if local.as_bytes()[1] == b'0' {
        return Err(format!("{raw:?} is not a Thai mobile number"));
    }
    Ok(local)
}

/// Validate a THB amount the way the Go connector does: positive, at most
/// 999999999999 satang, and exactly representable in satang (2 decimals).
fn validate_amount(amount: f64) -> Result<u64, String> {
    if !amount.is_finite() || amount <= 0.0 {
        return Err(format!(
            "amount {amount} must be a positive finite THB value"
        ));
    }
    let satang = amount * 100.0;
    if (satang - satang.round()).abs() > 1e-6 {
        return Err(format!("amount {amount} has sub-satang precision"));
    }
    let satang = satang.round() as u64;
    if satang == 0 || satang > 999_999_999_999 {
        return Err(format!("amount {amount} is outside the QR format's range"));
    }
    Ok(satang)
}

/// Build a PromptPay payload for a Thai mobile number (sub-tag `01`).
///
/// `amount` is in THB; `None` produces a static QR (point-of-initiation `11`),
/// `Some` a dynamic QR (`12`).
pub fn phone_payload(raw: &str, amount: Option<f64>) -> Result<String, String> {
    let local = normalize_phone(raw)?;
    build(&local, amount)
}

/// Build a PromptPay payload for a 13-digit Thai national ID (sub-tag `02`).
pub fn national_id_payload(raw: &str, amount: Option<f64>) -> Result<String, String> {
    let id: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if id.len() != 13 {
        return Err(format!("national ID must be 13 digits, got {raw:?}"));
    }
    build(&id, amount)
}

fn build(target: &str, amount: Option<f64>) -> Result<String, String> {
    let mut qr = PromptPayQR::new(target);
    if let Some(amount) = amount {
        let satang = validate_amount(amount)?;
        // Round-trip through a 2-decimal string so promptpay-rs's `{:.2}`
        // formatting always matches the validated satang value exactly.
        let exact: f64 = format!("{}.{:02}", satang / 100, satang % 100)
            .parse::<f64>()
            .map_err(|e| e.to_string())?;
        qr.set_amount(exact);
    }
    let raw = qr.create().map_err(|e| e.to_string())?;
    canonicalize(&raw)
}

/// Re-sort the top-level EMVCo TLVs into ascending tag order and recompute the
/// tag `63` CRC-16/CCITT-FALSE. Field values (including the nested tag `29`
/// merchant account template) are untouched.
pub fn canonicalize(payload: &str) -> Result<String, String> {
    let mut tags = parse_tlvs(payload)?;
    if tags.len() < 2 {
        return Err("payload has too few TLV fields".into());
    }
    tags.retain(|(tag, _)| tag != "63");
    tags.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = String::new();
    for (tag, value) in &tags {
        if value.len() > 99 {
            return Err(format!("tag {tag} value exceeds the 2-digit TLV length"));
        }
        out.push_str(tag);
        out.push_str(&format!("{:02}", value.len()));
        out.push_str(value);
    }
    out.push_str("6304");
    out.push_str(&format!("{:04X}", crc16_ccitt_false(&out)));
    Ok(out)
}

/// Parse a flat EMVCo TLV payload into `(tag, value)` pairs.
pub fn parse_tlvs(payload: &str) -> Result<Vec<(String, String)>, String> {
    let bytes = payload.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if i + 4 > bytes.len() {
            return Err(format!("truncated TLV header at offset {i}"));
        }
        let tag = std::str::from_utf8(&bytes[i..i + 2])
            .map_err(|_| format!("invalid tag at offset {i}"))?
            .to_string();
        let len: usize = std::str::from_utf8(&bytes[i + 2..i + 4])
            .map_err(|_| format!("invalid length at offset {i}"))?
            .parse()
            .map_err(|_| format!("invalid length at offset {i}"))?;
        if i + 4 + len > bytes.len() {
            return Err(format!("truncated TLV value for tag {tag}"));
        }
        let value = payload[i + 4..i + 4 + len].to_string();
        out.push((tag, value));
        i += 4 + len;
    }
    if out.is_empty() {
        return Err("payload contains no TLV fields".into());
    }
    Ok(out)
}

/// Render a payload to PNG bytes with the `qrcode` crate (256 px minimum,
/// quiet zone included).
pub fn render_png(payload: &str) -> Result<Vec<u8>, String> {
    let img = render_luma(payload)?;
    let mut buf = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(buf)
}

/// Render a payload to an in-memory grayscale image with the `qrcode` crate.
pub fn render_luma(payload: &str) -> Result<image::ImageBuffer<image::Luma<u8>, Vec<u8>>, String> {
    let code = QrCode::new(payload.as_bytes()).map_err(|e| e.to_string())?;
    Ok(code
        .render::<image::Luma<u8>>()
        .min_dimensions(256, 256)
        .build())
}

/// Decode a grayscale QR image back to its payload with `quircs`.
pub fn decode_luma(img: &image::ImageBuffer<image::Luma<u8>, Vec<u8>>) -> Result<String, String> {
    let mut decoder = quircs::Quirc::default();
    let mut codes = decoder.identify(img.width() as usize, img.height() as usize, img.as_raw());
    match codes.next() {
        None => Err("no QR code found in image".into()),
        Some(code) => {
            let code = code.map_err(|e| format!("quircs identify failed: {e}"))?;
            let decoded = code
                .decode()
                .map_err(|e| format!("quircs decode failed: {e}"))?;
            String::from_utf8(decoded.payload).map_err(|e| e.to_string())
        }
    }
}
