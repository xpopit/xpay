//! Native core for the xPay notification forwarder.
//!
//! Built per-ABI with `cargo ndk` (see `../build.sh`) and loaded by
//! `io.xpay.forwarder.Sync`. The dedup policy lives here so it can be
//! exercised by `cargo test` on the host.

use jni::objects::{JClass, JString};
use jni::sys::{jboolean, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use serde_json::Value;

const CONTENT_FIELDS: [&str; 5] = ["title", "text", "bigtext", "subtext", "infotext"];

/// Field lookup mirroring the previous `optString` semantics: absent field
/// equals empty string; non-string values compare as empty (the device only
/// ever emits strings or omits a field).
fn field(value: &Value, name: &str) -> String {
    value
        .get(name)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

/// An incoming event is a duplicate when an already-queued event shares its
/// notification key and all content fields. Different content under the same
/// key (a genuinely new message on the same notification) is not a duplicate.
fn is_pending_duplicate(queue_json: &str, event_json: &str) -> bool {
    let Ok(queue) = serde_json::from_str::<Value>(queue_json) else {
        return false;
    };
    let Ok(event) = serde_json::from_str::<Value>(event_json) else {
        return false;
    };
    let Some(key) = event.get("key").and_then(Value::as_str) else {
        return false;
    };
    if key.is_empty() {
        return false;
    }
    let Some(entries) = queue.as_array() else {
        return false;
    };
    for queued in entries {
        if queued.get("key").and_then(Value::as_str) != Some(key) {
            continue;
        }
        if CONTENT_FIELDS
            .iter()
            .all(|name| field(queued, name) == field(&event, name))
        {
            return true;
        }
    }
    false
}

#[no_mangle]
pub extern "system" fn Java_io_xpay_forwarder_Sync_pendingDuplicate(
    mut env: JNIEnv,
    _class: JClass,
    queue: JString,
    event: JString,
) -> jboolean {
    let (Ok(queue), Ok(event)) = (env.get_string(&queue), env.get_string(&event)) else {
        return JNI_FALSE;
    };
    let queue: String = queue.into();
    let event: String = event.into();
    if is_pending_duplicate(&queue, &event) {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(key: &str, title: &str, text: &str) -> String {
        format!(
            r#"{{"id":"e1","type":"notification","package":"com.example.app","key":"{key}","label":"Example","title":"{title}","text":"{text}"}}"#
        )
    }

    #[test]
    fn identical_key_and_content_is_duplicate() {
        let queue = format!("[{}]", event("0|com.example.app|1|tag|1", "Hi", "Body"));
        let incoming = event("0|com.example.app|1|tag|1", "Hi", "Body");
        assert!(is_pending_duplicate(&queue, &incoming));
    }

    #[test]
    fn same_key_with_new_content_is_not_duplicate() {
        let queue = format!("[{}]", event("0|com.example.app|1|tag|1", "Hi", "Body"));
        let incoming = event("0|com.example.app|1|tag|1", "Hi", "Second body");
        assert!(!is_pending_duplicate(&queue, &incoming));
    }

    #[test]
    fn different_key_with_same_content_is_not_duplicate() {
        let queue = format!("[{}]", event("0|com.example.app|1|tag|1", "Hi", "Body"));
        let incoming = event("0|com.example.app|2|tag|1", "Hi", "Body");
        assert!(!is_pending_duplicate(&queue, &incoming));
    }

    #[test]
    fn missing_or_empty_key_is_never_duplicate() {
        let queue = format!("[{}]", event("0|com.example.app|1|tag|1", "Hi", "Body"));
        let no_key = r#"{"title":"Hi","text":"Body"}"#;
        let empty_key = r#"{"key":"","title":"Hi","text":"Body"}"#;
        assert!(!is_pending_duplicate(&queue, no_key));
        assert!(!is_pending_duplicate(&queue, empty_key));
    }

    #[test]
    fn legacy_queue_entries_without_key_are_skipped() {
        let queue = r#"[{"id":"old","title":"Hi","text":"Body"}]"#;
        let incoming = event("0|com.example.app|1|tag|1", "Hi", "Body");
        assert!(!is_pending_duplicate(&queue, &incoming));
    }

    #[test]
    fn absent_content_fields_match_on_both_sides() {
        let queue = r#"[{"key":"k1","label":"Example"}]"#;
        let incoming = r#"{"key":"k1","label":"Example"}"#;
        assert!(is_pending_duplicate(queue, incoming));
    }

    #[test]
    fn malformed_json_is_not_a_duplicate() {
        let incoming = event("k1", "Hi", "Body");
        assert!(!is_pending_duplicate("not-json", &incoming));
        assert!(!is_pending_duplicate("[]", "not-json"));
    }

    #[test]
    fn extra_unrelated_entries_do_not_match() {
        let queue = format!(
            "[{},{}]",
            event("0|com.example.app|1|tag|1", "Hi", "Body"),
            event("0|com.example.app|2|tag|1", "Other", "Content")
        );
        let incoming = event("0|com.example.app|3|tag|1", "Hi", "Body");
        assert!(!is_pending_duplicate(&queue, &incoming));
    }
}
