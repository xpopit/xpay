-- Phase 03 slice 2: TOTP-based MFA (RFC 6238, authenticator apps).
-- `totp_secret` holds the base32 secret; a row is *enabled* only after
-- `totp_confirmed_at` is stamped by POST /auth/mfa/confirm (setup alone
-- must not lock anyone out).

ALTER TABLE users ADD COLUMN totp_secret TEXT NULL;
ALTER TABLE users ADD COLUMN totp_confirmed_at TEXT NULL;

CREATE INDEX idx_users_totp_confirmed ON users (totp_confirmed_at);
