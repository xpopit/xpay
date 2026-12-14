//! Demo: generate PromptPay QR PNGs (national ID + phone) and verify each
//! image decodes back to the exact payload it was rendered from.
//!
//! Run: `cargo run --release` (writes PNGs into `out/`).

use promptpay_qr_rust::{
    decode_luma, national_id_payload, phone_payload, render_luma, BOT_SAMPLE_PHONE_DYNAMIC,
};
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::path::Path::new("out");
    fs::create_dir_all(out)?;

    let cases: [(&str, String); 4] = [
        ("phone-dynamic", phone_payload("0812345678", Some(123.45))?),
        ("phone-static", phone_payload("0812345678", None)?),
        (
            "national-id-dynamic",
            national_id_payload("1234567890123", Some(150.75))?,
        ),
        (
            "national-id-static",
            national_id_payload("1234567890123", None)?,
        ),
    ];

    for (name, payload) in cases {
        let png = render_luma(&payload)?;
        let path = out.join(format!("{name}.png"));
        png.save(&path)?;
        let decoded = decode_luma(&png)?;
        if decoded != payload {
            return Err(format!("{name}: QR round-trip mismatch").into());
        }
        println!("{name}");
        println!("  payload: {payload}");
        println!("  png:     {}", path.display());
        println!("  decode:  round-trip OK ({} bytes)", payload.len());
    }

    // The phone dynamic payload must byte-match the Bank of Thailand canonical
    // sample used by the Go reference test in paymux-thai.
    let bot = phone_payload("0812345678", Some(123.45))?;
    if bot != BOT_SAMPLE_PHONE_DYNAMIC {
        return Err("phone dynamic payload differs from BOT canonical sample".into());
    }
    println!("\nBOT canonical sample match: OK");
    Ok(())
}
