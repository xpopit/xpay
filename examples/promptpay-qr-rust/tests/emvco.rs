//! EMVCo / Bank of Thailand conformance tests for the PromptPay QR builder.
//!
//! Evidence anchors:
//! * BOT canonical payload — `paymux-thai/connectors/promptpay/qr_test.go`
//!   (`TestThaiQRKnownPayload`, `want`), built by `qr.go` per the BOT Thai QR
//!   Payment Standard (tag 29 + AID `A000000677010111`).
//! * Independent parse/generate — the `promptparse` crate (separate author,
//!   port of the upstream `promptparse` Python tool used across Thai banks).

use promptpay_qr_rust::{
    canonicalize, crc16_ccitt_false, decode_luma, national_id_payload, parse_tlvs, phone_payload,
    render_luma, BOT_SAMPLE_PHONE_DYNAMIC, PROMPTPAY_AID,
};

const NATIONAL_ID: &str = "1234567890123";

/// Look up a top-level tag in a flat payload.
fn tag(payload: &str, want: &str) -> Option<String> {
    parse_tlvs(payload)
        .ok()?
        .into_iter()
        .find(|(tag, _)| tag == want)
        .map(|(_, value)| value)
}

/// Look up a sub-tag inside the tag 29 merchant account template.
fn sub_tag(payload: &str, want: &str) -> Option<String> {
    let outer = tag(payload, "29")?;
    parse_tlvs(&outer)
        .ok()?
        .into_iter()
        .find(|(tag, _)| tag == want)
        .map(|(_, value)| value)
}

/// The tag 63 CRC must equal an independently computed CRC-16/CCITT-FALSE.
fn assert_crc(payload: &str) {
    let tail = payload
        .strip_suffix(&payload[payload.len() - 4..])
        .expect("payload shorter than CRC");
    let crc_field = &payload[payload.len() - 4..];
    assert!(
        crc_field.chars().all(|c| c.is_ascii_hexdigit()),
        "CRC field {crc_field:?} is not 4 hex digits"
    );
    let expected = format!("{:04X}", crc16_ccitt_false(tail));
    assert_eq!(crc_field, expected, "tag 63 CRC mismatch for {payload}");
}

/// Common structural checks for any BOT/EMVCo PromptPay payload.
fn assert_emvco_structure(payload: &str, want_static: bool, want_amount: Option<&str>) {
    assert_eq!(tag(payload, "00").as_deref(), Some("01"), "payload format");
    let poi = tag(payload, "01").expect("point of initiation");
    assert_eq!(
        poi,
        if want_static { "11" } else { "12" },
        "point of initiation method"
    );
    assert_eq!(
        sub_tag(payload, "00").as_deref(),
        Some(PROMPTPAY_AID),
        "PromptPay AID inside tag 29"
    );
    assert_eq!(tag(payload, "53").as_deref(), Some("764"), "currency THB");
    assert_eq!(tag(payload, "58").as_deref(), Some("TH"), "country TH");
    match want_amount {
        Some(want) => assert_eq!(tag(payload, "54").as_deref(), Some(want), "amount"),
        None => assert!(
            tag(payload, "54").is_none(),
            "static QR must not carry an amount"
        ),
    }
    // Top-level tags must be in ascending order (BOT canonical layout).
    let tags: Vec<String> = parse_tlvs(payload)
        .unwrap()
        .into_iter()
        .map(|(t, _)| t)
        .collect();
    let mut sorted = tags.clone();
    sorted.sort();
    assert_eq!(tags, sorted, "top-level tags not ascending: {tags:?}");
    assert_crc(payload);
}

#[test]
fn phone_dynamic_matches_bot_canonical_sample() {
    // All three phone shapes the Go reference accepts must produce the exact
    // BOT sample payload for amount 123.45 (12345 satang).
    for raw in ["0812345678", "+66812345678", "0066812345678"] {
        let payload = phone_payload(raw, Some(123.45)).expect(raw);
        assert_eq!(
            payload, BOT_SAMPLE_PHONE_DYNAMIC,
            "input {raw:?} did not match the BOT canonical sample"
        );
    }
    assert_emvco_structure(BOT_SAMPLE_PHONE_DYNAMIC, false, Some("123.45"));
}

#[test]
fn phone_static_has_no_amount() {
    let payload = phone_payload("0812345678", None).unwrap();
    assert_emvco_structure(&payload, true, None);
    assert_eq!(sub_tag(&payload, "01").as_deref(), Some("0066812345678"));
}

#[test]
fn national_id_dynamic_payload_structure() {
    let payload = national_id_payload(NATIONAL_ID, Some(150.75)).unwrap();
    assert_emvco_structure(&payload, false, Some("150.75"));
    assert_eq!(
        sub_tag(&payload, "02").as_deref(),
        Some(NATIONAL_ID),
        "13-digit national ID must be sub-tag 02"
    );
    assert_eq!(
        sub_tag(&payload, "01"),
        None,
        "national ID must not be emitted as MSISDN sub-tag 01"
    );
}

#[test]
fn national_id_static_payload_structure() {
    let payload = national_id_payload(NATIONAL_ID, None).unwrap();
    assert_emvco_structure(&payload, true, None);
    assert_eq!(sub_tag(&payload, "02").as_deref(), Some(NATIONAL_ID));
}

#[test]
fn raw_promptpay_rs_crc_is_ccitt_false() {
    // Before canonicalisation, promptpay-rs's own tag 63 must already be a
    // valid CRC-16/CCITT-FALSE over `…6304` — proves the crate's checksum
    // implementation matches EMVCo, independent of our re-sorting.
    let raw = {
        let mut qr = promptpay_rs::PromptPayQR::new("0812345678");
        qr.set_amount(123.45);
        qr.create().unwrap()
    };
    assert_crc(&raw);
}

#[test]
fn promptparse_validates_promptpay_rs_payloads() {
    // Phone payload: promptparse must recover MSISDN 0812345678 + amount.
    let phone = phone_payload("0812345678", Some(123.45)).unwrap();
    let parsed = promptparse::validate::any_id(&phone).expect("phone payload parses");
    assert_eq!(parsed.r#type, promptparse::generate::ProxyType::Msisdn);
    assert_eq!(parsed.target, "0812345678");
    assert_eq!(parsed.amount, Some(123.45));

    // National ID payload: promptparse must recover ProxyType::NatId + target.
    let nid = national_id_payload(NATIONAL_ID, Some(150.75)).unwrap();
    let parsed = promptparse::validate::any_id(&nid).expect("national id payload parses");
    assert_eq!(parsed.r#type, promptparse::generate::ProxyType::NatId);
    assert_eq!(parsed.target, NATIONAL_ID);
    assert_eq!(parsed.amount, Some(150.75));
}

#[test]
fn promptparse_generator_parity() {
    // The independent crate must generate semantically identical payloads
    // (after canonical TLV ordering) for both recipient types.
    let phone = promptparse::generate::any_id(promptparse::generate::AnyIdConfig {
        proxy_type: promptparse::generate::ProxyType::Msisdn,
        target: "0812345678".into(),
        amount: Some(123.45),
    })
    .unwrap();
    assert_eq!(canonicalize(&phone).unwrap(), BOT_SAMPLE_PHONE_DYNAMIC);

    let nid = promptparse::generate::any_id(promptparse::generate::AnyIdConfig {
        proxy_type: promptparse::generate::ProxyType::NatId,
        target: NATIONAL_ID.into(),
        amount: Some(150.75),
    })
    .unwrap();
    let ours = national_id_payload(NATIONAL_ID, Some(150.75)).unwrap();
    assert_eq!(canonicalize(&nid).unwrap(), ours);
}

#[test]
fn qr_png_round_trip_for_both_recipient_types() {
    for payload in [
        phone_payload("0812345678", Some(123.45)).unwrap(),
        phone_payload("0812345678", None).unwrap(),
        national_id_payload(NATIONAL_ID, Some(150.75)).unwrap(),
        national_id_payload(NATIONAL_ID, None).unwrap(),
    ] {
        let img = render_luma(&payload).expect("render");
        let decoded = decode_luma(&img).expect("decode");
        assert_eq!(decoded, payload, "QR round-trip mismatch");
    }
}

#[test]
fn rejects_invalid_inputs() {
    assert!(phone_payload("123", Some(10.0)).is_err(), "short phone");
    assert!(
        phone_payload("0066012345678", Some(10.0)).is_err(),
        "national number starting with 0"
    );
    assert!(
        phone_payload("0812345678", Some(0.0)).is_err(),
        "zero amount"
    );
    assert!(
        phone_payload("0812345678", Some(-5.0)).is_err(),
        "negative amount"
    );
    assert!(
        phone_payload("0812345678", Some(10.005)).is_err(),
        "sub-satang amount"
    );
    assert!(
        national_id_payload("12345", Some(10.0)).is_err(),
        "short national id"
    );
    assert!(
        national_id_payload("12345678901234", None).is_err(),
        "long national id"
    );
    assert!(
        national_id_payload("abcdefghijk lm", None).is_err(),
        "non-digit national id"
    );
}

#[test]
fn crc16_known_vectors() {
    // CRC-16/CCITT-FALSE check value ("123456789" -> 0x29B1) and the CRC of
    // the BOT sample prefix must reproduce the sample's own CRC field.
    assert_eq!(crc16_ccitt_false("123456789"), 0x29B1);
    let prefix = &BOT_SAMPLE_PHONE_DYNAMIC[..BOT_SAMPLE_PHONE_DYNAMIC.len() - 4];
    let crc = &BOT_SAMPLE_PHONE_DYNAMIC[BOT_SAMPLE_PHONE_DYNAMIC.len() - 4..];
    assert_eq!(format!("{:04X}", crc16_ccitt_false(prefix)), crc);
}
