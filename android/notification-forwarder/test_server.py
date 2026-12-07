"""Smoke tests for the reference forwarder server. Synthetic tokens and
notification content only — never real credentials or real notification data.

Run: python3 test_server.py
"""
import hashlib
import json
import sqlite3
import sys
import tempfile
import threading
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import server  # noqa: E402

TOKEN_A = "synthetic-token-alpha"
TOKEN_B = "synthetic-token-beta"
PKG_A = "com.example.alpha"
PKG_B = "com.example.beta"


def sha256(token):
    return hashlib.sha256(token.encode()).hexdigest()


class ServerTestCase(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        root = Path(cls.tmp.name)
        cls.config = root / "devices.json"
        cls.database = root / "logs.sqlite"
        cls._write_config()
        cls.service = server.make_server(cls.config, cls.database, 0)
        cls.port = cls.service.server_address[1]
        cls.thread = threading.Thread(target=cls.service.serve_forever, daemon=True)
        cls.thread.start()

    @classmethod
    def tearDownClass(cls):
        cls.service.shutdown()
        cls.service.server_close()
        cls.tmp.cleanup()

    @classmethod
    def _write_config(cls):
        cls.config.write_text(json.dumps({
            "devices": {
                "alpha-device": {
                    "token_sha256": sha256(TOKEN_A),
                    "packages": [PKG_A],
                    "include_content": True,
                },
                "beta-device": {
                    "token_sha256": sha256(TOKEN_B),
                    "packages": [PKG_B],
                    "include_content": False,
                },
            },
        }), encoding="utf-8")

    def setUp(self):
        self._write_config()
        with sqlite3.connect(self.database) as db:
            db.execute("DELETE FROM logs")
            db.execute("DELETE FROM device_state")

    def request(self, method, path, token=None, body=None):
        import http.client
        conn = http.client.HTTPConnection("127.0.0.1", self.port, timeout=5)
        headers = {}
        if token:
            headers["Authorization"] = "Bearer " + token
        payload = None
        if body is not None:
            payload = json.dumps(body).encode()
            headers["Content-Type"] = "application/json"
        try:
            conn.request(method, path, body=payload, headers=headers)
            response = conn.getresponse()
            data = response.read()
            return response.status, json.loads(data) if data else None
        finally:
            conn.close()

    def post_event(self, token, event):
        return self.request("POST", "/v1/logs", token=token, body=event)

    def notification(self, package=PKG_A, **extra):
        event = {
            "id": extra.pop("id", "11111111-1111-4111-8111-111111111111"),
            "type": "notification",
            "package": package,
            "posted_at_ms": 1760000000000,
            "key": package + ":1000:",
            "label": "Synthetic App",
        }
        event.update(extra)
        return event

    # --- authentication ---------------------------------------------------
    def test_config_requires_token(self):
        status, _ = self.request("GET", "/v1/config")
        self.assertEqual(status, 401)
        status, _ = self.request("GET", "/v1/config", token="wrong")
        self.assertEqual(status, 401)

    def test_config_returns_policy(self):
        status, data = self.request("GET", "/v1/config", token=TOKEN_A)
        self.assertEqual(status, 200)
        self.assertEqual(data, {"packages": [PKG_A], "include_content": True})

    # --- ingestion --------------------------------------------------------
    def test_notification_with_full_fields(self):
        status, _ = self.post_event(TOKEN_A, self.notification(
            title="Synthetic title", text="Synthetic text",
            bigtext="Synthetic big text", subtext="Synthetic subtext",
            infotext="Synthetic info text"))
        self.assertEqual(status, 204)
        with sqlite3.connect(self.database) as db:
            payload = json.loads(db.execute(
                "SELECT payload FROM logs").fetchone()[0])
        for field in ("title", "text", "bigtext", "subtext", "infotext",
                      "label", "package", "posted_at_ms"):
            self.assertIn(field, payload)
        # Device-side dedup metadata stays off the wire record.
        self.assertNotIn("key", payload)
        self.assertEqual(payload["title"], "Synthetic title")

    def test_content_stripped_when_disabled(self):
        status, _ = self.post_event(TOKEN_B, self.notification(
            package=PKG_B, title="Synthetic title", text="Synthetic text",
            label="Synthetic Beta"))
        self.assertEqual(status, 204)
        with sqlite3.connect(self.database) as db:
            payload = json.loads(db.execute(
                "SELECT payload FROM logs").fetchone()[0])
        self.assertEqual(payload["label"], "Synthetic Beta")
        for field in ("title", "text", "bigtext", "subtext", "infotext"):
            self.assertNotIn(field, payload)

    def test_label_must_be_string_within_limit(self):
        bad = self.notification(label=123)
        status, _ = self.post_event(TOKEN_A, bad)
        self.assertEqual(status, 400)
        bad = self.notification(label="x" * 256)
        status, _ = self.post_event(TOKEN_A, bad)
        self.assertEqual(status, 400)

    def test_package_must_match_allowlist(self):
        status, _ = self.post_event(
            TOKEN_A, self.notification(package="com.example.other"))
        self.assertEqual(status, 409)

    def test_duplicate_id_is_idempotent(self):
        event = self.notification()
        self.assertEqual(self.post_event(TOKEN_A, event)[0], 204)
        self.assertEqual(self.post_event(TOKEN_A, event)[0], 204)
        with sqlite3.connect(self.database) as db:
            count = db.execute("SELECT COUNT(*) FROM logs").fetchone()[0]
        self.assertEqual(count, 1)

    def test_queue_overflow_event(self):
        status, _ = self.post_event(TOKEN_A, {
            "id": "22222222-2222-4222-8222-222222222222",
            "type": "queue_overflow",
            "count": 3,
        })
        self.assertEqual(status, 204)
        with sqlite3.connect(self.database) as db:
            payload = json.loads(db.execute(
                "SELECT payload FROM logs").fetchone()[0])
        self.assertEqual(payload["type"], "queue_overflow")
        self.assertEqual(payload["count"], 3)

    def test_unknown_event_type_rejected(self):
        status, _ = self.post_event(TOKEN_A, {
            "id": "33333333-3333-4333-8333-333333333333",
            "type": "mystery",
        })
        self.assertEqual(status, 400)

    # --- liveness ---------------------------------------------------------
    def test_last_seen_recorded_on_auth(self):
        status, _ = self.request("GET", "/v1/config", token=TOKEN_A)
        self.assertEqual(status, 200)
        with sqlite3.connect(self.database) as db:
            row = db.execute(
                "SELECT last_seen FROM device_state "
                "WHERE device = 'alpha-device'").fetchone()
        self.assertIsNotNone(row)
        self.assertTrue(row[0])

    # --- history query ----------------------------------------------------
    def test_logs_requires_token(self):
        status, _ = self.request("GET", "/v1/logs")
        self.assertEqual(status, 401)

    def test_logs_returns_newest_first_with_metadata(self):
        first = self.notification(
            id="44444444-4444-4444-8444-444444444444", title="Synthetic one")
        second = self.notification(
            id="55555555-5555-4555-8555-555555555555", title="Synthetic two")
        self.post_event(TOKEN_A, first)
        self.post_event(TOKEN_A, second)
        status, data = self.request("GET", "/v1/logs", token=TOKEN_A)
        self.assertEqual(status, 200)
        events = data["events"]
        self.assertEqual(len(events), 2)
        self.assertEqual(events[0]["title"], "Synthetic two")
        self.assertTrue(events[0]["received_at"])
        self.assertEqual(events[0]["id"], second["id"])

    def test_logs_package_filter(self):
        self.post_event(TOKEN_A, self.notification(
            id="66666666-6666-4666-8666-666666666666"))
        self.post_event(TOKEN_A, self.notification(
            id="77777777-7777-4777-8777-777777777777",
            package="com.example.gamma", label="Synthetic Gamma"))
        status, data = self.request(
            "GET", "/v1/logs?package=" + PKG_A, token=TOKEN_A)
        self.assertEqual(status, 200)
        self.assertEqual(len(data["events"]), 1)
        self.assertEqual(data["events"][0]["package"], PKG_A)
        status, data = self.request(
            "GET", "/v1/logs?package=com.example.none", token=TOKEN_A)
        self.assertEqual(status, 200)
        self.assertEqual(data["events"], [])

    def test_logs_limit_and_validation(self):
        for index in range(3):
            self.post_event(TOKEN_A, self.notification(
                id=f"88888888-8888-4888-8888-8888888888{index:02d}"))
        status, data = self.request("GET", "/v1/logs?limit=2", token=TOKEN_A)
        self.assertEqual(status, 200)
        self.assertEqual(len(data["events"]), 2)
        for bad in ("0", "501", "abc"):
            status, _ = self.request(
                "GET", "/v1/logs?limit=" + bad, token=TOKEN_A)
            self.assertEqual(status, 400)

    def test_logs_isolated_per_device(self):
        self.post_event(TOKEN_A, self.notification())
        self.post_event(TOKEN_B, self.notification(
            package=PKG_B, id="99999999-9999-4999-8999-999999999999"))
        status, data = self.request("GET", "/v1/logs", token=TOKEN_B)
        self.assertEqual(status, 200)
        self.assertEqual(len(data["events"]), 1)
        self.assertEqual(data["events"][0]["package"], PKG_B)

    # --- schema migration -------------------------------------------------
    def test_legacy_database_gains_package_column(self):
        legacy = Path(self.tmp.name) / "legacy.sqlite"
        with sqlite3.connect(legacy) as db:
            db.execute("""CREATE TABLE logs (
                device TEXT NOT NULL, id TEXT NOT NULL, payload TEXT NOT NULL,
                received_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                PRIMARY KEY(device, id))""")
        service = server.make_server(self.config, legacy, 0)
        try:
            with sqlite3.connect(legacy) as db:
                columns = {row[1] for row in db.execute(
                    "PRAGMA table_info(logs)")}
                tables = {row[0] for row in db.execute(
                    "SELECT name FROM sqlite_master WHERE type='table'")}
            self.assertIn("package", columns)
            self.assertIn("device_state", tables)
        finally:
            service.server_close()


if __name__ == "__main__":
    unittest.main(verbosity=2)
