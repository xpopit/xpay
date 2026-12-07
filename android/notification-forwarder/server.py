"""Reference management server. Run behind an HTTPS reverse proxy."""
import argparse
import hashlib
import hmac
import json
import re
import sqlite3
import uuid
from contextlib import closing
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlsplit

MAX_BODY = 32768
PACKAGE = re.compile(r"[A-Za-z][A-Za-z0-9_]*(?:\.[A-Za-z][A-Za-z0-9_]*)+")


class Handler(BaseHTTPRequestHandler):
    def reply(self, status, data=None):
        body = json.dumps(data).encode() if data is not None else b""
        self.send_response(status)
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        if body:
            self.wfile.write(body)

    def authenticate(self):
        header = self.headers.get("Authorization", "")
        if not header.startswith("Bearer ") or len(header) > 512:
            self.reply(401)
            return None
        digest = hashlib.sha256(header[7:].encode()).hexdigest()
        try:
            devices = json.loads(self.server.config.read_text(encoding="utf-8"))["devices"]
            if not isinstance(devices, dict):
                raise ValueError("devices must be an object")
            for name, device in devices.items():
                if not hmac.compare_digest(device["token_sha256"], digest):
                    continue
                packages = device["packages"]
                include_content = device.get("include_content", False)
                if (not isinstance(packages, list) or len(packages) > 100
                        or any(not isinstance(app, str) or len(app) > 255
                               or not PACKAGE.fullmatch(app) for app in packages)
                        or type(include_content) is not bool):
                    raise ValueError("Invalid device policy")
                self.touch_device(name)
                return name, {"packages": packages, "include_content": include_content}
        except (OSError, ValueError, TypeError, KeyError, AttributeError):
            self.reply(503)
            return None
        self.reply(401)
        return None

    def touch_device(self, device):
        # Best-effort liveness marker: never fail authentication on a state write.
        try:
            with closing(sqlite3.connect(self.server.database)) as db, db:
                db.execute(
                    "INSERT INTO device_state(device) VALUES (?) "
                    "ON CONFLICT(device) DO UPDATE SET last_seen = CURRENT_TIMESTAMP",
                    (device,),
                )
        except sqlite3.Error:
            pass

    def do_GET(self):
        parts = urlsplit(self.path)
        if parts.path == "/v1/config":
            session = self.authenticate()
            if session:
                self.reply(200, session[1])
            return
        if parts.path == "/v1/logs":
            self.reply_logs(parts)
            return
        self.reply(404)

    def reply_logs(self, parts):
        session = self.authenticate()
        if not session:
            return
        device = session[0]
        try:
            query = parse_qs(parts.query)
            limit = int(query.get("limit", ["50"])[0])
            if not 1 <= limit <= 500:
                raise ValueError
            package_filter = query.get("package", [None])[0]
            if package_filter is not None and (
                    not isinstance(package_filter, str) or len(package_filter) > 255):
                raise ValueError
        except (ValueError, TypeError, IndexError):
            self.reply(400)
            return
        try:
            with closing(sqlite3.connect(self.server.database)) as db:
                rows = db.execute(
                    "SELECT id, payload, received_at FROM logs "
                    "WHERE device = ? AND (? IS NULL OR package = ?) "
                    "ORDER BY received_at DESC, rowid DESC LIMIT ?",
                    (device, package_filter, package_filter, limit),
                ).fetchall()
        except sqlite3.Error:
            self.reply(503)
            return
        events = []
        for event_id, payload, received_at in rows:
            try:
                event = json.loads(payload)
            except ValueError:
                continue
            event["received_at"] = received_at
            events.append(event)
        self.reply(200, {"events": events})

    def do_POST(self):
        if self.path != "/v1/logs":
            self.reply(404)
            return
        session = self.authenticate()
        if not session:
            return
        device, config = session
        try:
            size = int(self.headers.get("Content-Length", "0"))
            if not 0 < size <= MAX_BODY:
                self.reply(413)
                return
            payload = json.loads(self.rfile.read(size))
            event_id = str(uuid.UUID(payload["id"]))
            event_type = payload["type"]
            event = {"id": event_id, "type": event_type}
            if event_type == "notification":
                package = payload["package"]
                posted_at = payload["posted_at_ms"]
                if not isinstance(package, str) or type(posted_at) is not int or posted_at < 0:
                    raise ValueError("Invalid notification")
                if package not in config["packages"]:
                    self.reply(409)
                    return
                event.update(package=package, posted_at_ms=posted_at)
                if "label" in payload:
                    label = payload["label"]
                    if not isinstance(label, str) or len(label) > 255:
                        raise ValueError("Invalid label")
                    event["label"] = label
                if config["include_content"]:
                    for field in ("title", "text", "subtext", "bigtext", "infotext"):
                        if field in payload:
                            if not isinstance(payload[field], str) or len(payload[field]) > 2048:
                                raise ValueError("Invalid notification text")
                            event[field] = payload[field]
            elif event_type == "queue_overflow":
                count = payload["count"]
                if type(count) is not int or count < 1:
                    raise ValueError("Invalid overflow count")
                event["count"] = count
            else:
                raise ValueError("Unknown event type")
        except (ValueError, KeyError, TypeError, AttributeError, TimeoutError):
            self.reply(400)
            return
        try:
            with closing(sqlite3.connect(self.server.database)) as db, db:
                db.execute(
                    "INSERT INTO logs(device, id, payload, package) VALUES (?, ?, ?, ?) "
                    "ON CONFLICT(device, id) DO NOTHING",
                    (device, event_id, json.dumps(event, ensure_ascii=True),
                     event.get("package")),
                )
        except sqlite3.Error:
            self.reply(503)
            return
        self.reply(204)

    def setup(self):
        self.request.settimeout(10)
        super().setup()

    def log_request(self, code="-", size="-"):
        # Keep headers, bodies and arbitrary client-supplied request paths out of logs.
        self.log_message("HTTP status %s", code)


def make_server(config, database, port):
    with closing(sqlite3.connect(database)) as db, db:
        db.execute("""CREATE TABLE IF NOT EXISTS logs (
            device TEXT NOT NULL, id TEXT NOT NULL, payload TEXT NOT NULL,
            received_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            PRIMARY KEY(device, id)
        )""")
        columns = {row[1] for row in db.execute("PRAGMA table_info(logs)")}
        if "package" not in columns:
            db.execute("ALTER TABLE logs ADD COLUMN package TEXT")
        db.execute("""CREATE TABLE IF NOT EXISTS device_state (
            device TEXT PRIMARY KEY,
            last_seen TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        )""")
    server = ThreadingHTTPServer(("127.0.0.1", port), Handler)
    server.config = config
    server.database = database
    return server


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--database", type=Path, required=True)
    parser.add_argument("--port", type=int, default=8787)
    args = parser.parse_args()
    with make_server(args.config, args.database, args.port) as service:
        service.serve_forever()
