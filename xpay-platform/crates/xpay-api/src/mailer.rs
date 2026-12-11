//! Outbound e-mail seam (owner decision 2026-12-11: the delivery channel
//! for invites **and** password resets is e-mail).
//!
//! One injectable [`Mailer`] behind `AppState.mail`:
//! * [`SmtpMailer`] — real delivery through the SMTP relay configured by
//!   `XPAY_SMTP_HOST` (+ optional `XPAY_SMTP_PORT`, `XPAY_SMTP_USERNAME`,
//!   `XPAY_SMTP_PASSWORD`, `XPAY_EMAIL_FROM`).
//! * [`DevMailer`] — records every message in memory for tests and logs
//!   only the envelope (never the body) when no SMTP is configured.
//!
//! Delivery failures never undo the action that triggered them (the invite
//! token is already returned to the inviter; a reset request must not leak
//! whether the account exists).

use async_trait::async_trait;
use std::sync::{Arc, Mutex};

/// One delivered (or recorded) message.
#[derive(Debug, Clone)]
pub struct MailRecord {
    pub to: String,
    pub subject: String,
    pub body: String,
}

/// Injectable outbound mail.
#[async_trait]
pub trait Mailer: Send + Sync {
    async fn send(&self, to: &str, subject: &str, body: &str) -> Result<(), String>;
}

/// Test/dev mailer: keeps every message in shared memory (so tests can
/// read tokens from bodies) and logs only to/subject in production logs.
#[derive(Clone, Default)]
pub struct DevMailer {
    sent: Arc<Mutex<Vec<MailRecord>>>,
}

impl DevMailer {
    /// All messages recorded so far, in order.
    pub fn sent(&self) -> Vec<MailRecord> {
        self.sent.lock().expect("mail lock").clone()
    }
}

#[async_trait]
impl Mailer for DevMailer {
    async fn send(&self, to: &str, subject: &str, body: &str) -> Result<(), String> {
        tracing::info!(to, subject, "dev mail recorded (body withheld from logs)");
        self.sent.lock().expect("mail lock").push(MailRecord {
            to: to.to_string(),
            subject: subject.to_string(),
            body: body.to_string(),
        });
        Ok(())
    }
}

/// Real SMTP delivery (lettre, STARTTLS via rustls).
pub struct SmtpMailer {
    from: String,
    transport: lettre::AsyncSmtpTransport<lettre::Tokio1Executor>,
}

impl SmtpMailer {
    /// Build from `XPAY_SMTP_*` env; `None` when `XPAY_SMTP_HOST` is unset
    /// (callers fall back to [`DevMailer`]).
    pub fn from_env() -> Option<Self> {
        let host = std::env::var("XPAY_SMTP_HOST")
            .ok()
            .filter(|h| !h.is_empty())?;
        let port: u16 = std::env::var("XPAY_SMTP_PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(587);
        let from = std::env::var("XPAY_EMAIL_FROM")
            .unwrap_or_else(|_| "xPay <noreply@xpay.local>".to_string());
        let mut builder =
            lettre::AsyncSmtpTransport::<lettre::Tokio1Executor>::starttls_relay(&host)
                .ok()?
                .port(port);
        if let (Ok(user), Ok(pass)) = (
            std::env::var("XPAY_SMTP_USERNAME"),
            std::env::var("XPAY_SMTP_PASSWORD"),
        ) {
            if !user.is_empty() {
                builder = builder.credentials(
                    lettre::transport::smtp::authentication::Credentials::new(user, pass),
                );
            }
        }
        Some(Self {
            from,
            transport: builder.build(),
        })
    }
}

#[async_trait]
impl Mailer for SmtpMailer {
    async fn send(&self, to: &str, subject: &str, body: &str) -> Result<(), String> {
        let to: lettre::message::Mailbox = format!("<{to}>")
            .parse()
            .map_err(|err| format!("to-address parse: {err}"))?;
        let from: lettre::message::Mailbox = self
            .from
            .parse()
            .map_err(|err| format!("from-address parse: {err}"))?;
        let message = lettre::Message::builder()
            .from(from)
            .to(to)
            .subject(subject)
            .header(lettre::message::header::ContentType::TEXT_PLAIN)
            .body(body.to_string())
            .map_err(|err| format!("message build: {err}"))?;
        use lettre::AsyncTransport;
        self.transport
            .send(message)
            .await
            .map(|_| ())
            .map_err(|err| format!("smtp send: {err}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn dev_mailer_records_envelope_and_body() {
        let mailer = DevMailer::default();
        mailer
            .send("a@example.com", "Subject", "body-with-token")
            .await
            .expect("send");
        let sent = mailer.sent();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].to, "a@example.com");
        assert_eq!(sent[0].subject, "Subject");
        assert_eq!(sent[0].body, "body-with-token");
        // Clone shares the same sink (the handle tests pass around).
        let clone = mailer.clone();
        assert_eq!(clone.sent().len(), 1);
    }

    #[test]
    fn smtp_mailer_absent_without_env() {
        if std::env::var("XPAY_SMTP_HOST").is_err() {
            assert!(SmtpMailer::from_env().is_none());
        }
    }
}
