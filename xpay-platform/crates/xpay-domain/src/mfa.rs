//! MFA primitives (Phase 03 slice 2): RFC 4648 base32, RFC 4226 HOTP and
//! RFC 6238 TOTP (SHA-1, 6 digits, 30-second step) — the authenticator-app
//! standard. Pure functions: time is injected, so the RFC test vectors
//! pin the implementation.

use hmac::{Hmac, Mac};
use sha1::Sha1;

/// Digits in a verification code (RFC 6238 default).
pub const DIGITS: u32 = 6;
/// Step size in seconds (RFC 6238 default).
pub const PERIOD: u64 = 30;
/// Verification window in steps on each side of now (clock drift).
pub const WINDOW: i64 = 1;

/// RFC 4648 base32 (A–Z2–7), no padding — the encoding authenticator
/// apps expect for `otpauth://` secrets.
pub fn base32_encode(data: &[u8]) -> String {
    const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut out = String::with_capacity((data.len() * 8).div_ceil(5));
    let mut bits: u32 = 0;
    let mut acc: u32 = 0;
    for &byte in data {
        acc = (acc << 8) | u32::from(byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[((acc >> bits) & 0x1f) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(ALPHABET[((acc << (5 - bits)) & 0x1f) as usize] as char);
    }
    out
}

/// Decode RFC 4648 base32 (case-insensitive, padding tolerated).
pub fn base32_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 5 / 8);
    let mut acc: u32 = 0;
    let mut bits: u32 = 0;
    for c in s.chars() {
        if c == '=' {
            continue;
        }
        let v = match c {
            'A'..='Z' => c as u8 - b'A',
            'a'..='z' => c as u8 - b'a',
            '2'..='7' => c as u8 - b'2' + 26,
            _ => return None,
        };
        acc = (acc << 5) | u32::from(v);
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((acc >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}

/// Generate a fresh 160-bit TOTP secret (RFC 4226 recommended length),
/// base32-encoded for storage/URI use.
pub fn generate_secret() -> String {
    let bytes: [u8; 20] = rand::random();
    base32_encode(&bytes)
}

/// HOTP core (RFC 4226 §5.3): HMAC-SHA1 → dynamic truncation → 6 digits.
fn hotp(secret: &[u8], counter: u64) -> String {
    let mut mac = Hmac::<Sha1>::new_from_slice(secret).expect("HMAC accepts any key length");
    mac.update(&counter.to_be_bytes());
    let digest = mac.finalize().into_bytes();
    let offset = (digest[digest.len() - 1] & 0x0f) as usize;
    let bin = ((u32::from(digest[offset]) & 0x7f) << 24)
        | (u32::from(digest[offset + 1]) << 16)
        | (u32::from(digest[offset + 2]) << 8)
        | u32::from(digest[offset + 3]);
    format!("{:0width$}", bin % 1_000_000, width = DIGITS as usize)
}

/// The TOTP code for a base32 secret at `unix_time` seconds.
pub fn totp_at(secret_b32: &str, unix_time: i64) -> Option<String> {
    let secret = base32_decode(secret_b32)?;
    let counter = unix_time.max(0) as u64 / PERIOD;
    Some(hotp(&secret, counter))
}

/// Verify a code at `unix_time`, accepting the previous/next step for
/// clock drift (±1 window).
pub fn verify_totp(secret_b32: &str, code: &str, unix_time: i64) -> bool {
    let code = code.trim();
    if code.len() != DIGITS as usize || !code.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    (-WINDOW..=WINDOW).any(|delta| {
        totp_at(secret_b32, unix_time + delta * PERIOD as i64)
            .is_some_and(|expected| expected == code)
    })
}

/// `otpauth://` URI for QR provisioning (issuer `xPay`).
pub fn otpauth_uri(email: &str, secret_b32: &str) -> String {
    format!(
        "otpauth://totp/xPay:{email}?secret={secret_b32}&issuer=xPay&digits={DIGITS}&period={PERIOD}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The RFC 6238 SHA-1 test secret: ASCII "12345678901234567890".
    const RFC_SECRET: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";

    #[test]
    fn base32_roundtrip_and_rfc_vector() {
        assert_eq!(base32_encode(b"12345678901234567890"), RFC_SECRET);
        assert_eq!(
            base32_decode(RFC_SECRET).as_deref(),
            Some(b"12345678901234567890".as_ref())
        );
        assert_eq!(base32_encode(b"f"), "MY");
        assert_eq!(base32_decode("my").as_deref(), Some(b"f".as_ref()));
        assert!(base32_decode("1nvalid!").is_none());
    }

    #[test]
    fn rfc6238_sha1_vectors() {
        // RFC 6238 Appendix B (SHA-1), T = unix seconds. The RFC publishes
        // 8-digit codes; this implementation is the RFC-default 6-digit
        // mode, so each expectation is the RFC value truncated to its last
        // 6 digits (equivalently RFC 4226 HOTP at counter = T/30 — e.g.
        // T=59 → 287082 = HOTP counter 1, which also pins the HOTP core).
        for (time, expected) in [
            (59_i64, "287082"),         // RFC: 94287082
            (1_111_111_109, "081804"),  // RFC: 07081804
            (1_111_111_111, "050471"),  // RFC: 14050471
            (1_234_567_890, "005924"),  // RFC: 89005924
            (2_000_000_000, "279037"),  // RFC: 69279037
            (20_000_000_000, "353130"), // RFC: 65353130
        ] {
            assert_eq!(
                totp_at(RFC_SECRET, time).as_deref(),
                Some(expected),
                "T={time}"
            );
        }
    }

    #[test]
    fn verify_accepts_window_and_rejects_bad_codes() {
        let t = 1_234_567_890_i64;
        let code = totp_at(RFC_SECRET, t).expect("code");
        assert!(verify_totp(RFC_SECRET, &code, t));
        // ±1 step of drift still verifies.
        assert!(verify_totp(RFC_SECRET, &code, t + PERIOD as i64));
        assert!(verify_totp(RFC_SECRET, &code, t - PERIOD as i64));
        // ±2 steps is outside the window.
        assert!(!verify_totp(RFC_SECRET, &code, t + 2 * PERIOD as i64));
        // Wrong / malformed codes never verify.
        assert!(!verify_totp(RFC_SECRET, "000000", t));
        assert!(!verify_totp(RFC_SECRET, "abc", t));
        assert!(!verify_totp(RFC_SECRET, "", t));
        assert!(!verify_totp("!!!", &code, t));
    }

    #[test]
    fn generated_secret_verifies_through_the_full_loop() {
        let secret = generate_secret();
        assert_eq!(secret.len(), 32, "160 bits → 32 base32 chars");
        let now = 1_700_000_000_i64;
        let code = totp_at(&secret, now).expect("code");
        assert!(verify_totp(&secret, &code, now));
        assert!(!verify_totp(&secret, "999999", now + 999));
    }

    #[test]
    fn otpauth_uri_shape() {
        let uri = otpauth_uri("user@example.com", RFC_SECRET);
        assert!(uri.starts_with("otpauth://totp/xPay:user@example.com?secret="));
        assert!(uri.contains("&issuer=xPay&digits=6&period=30"));
    }
}
