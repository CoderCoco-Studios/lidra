"""A stand-in for a real bank, so that the examples of this page can be recorded again.
Run it with: python3 bank_server.py"""
import json
from http.server import BaseHTTPRequestHandler, HTTPServer

paid = []

class Bank(BaseHTTPRequestHandler):
    def say(self, status, body):
        data = json.dumps(body).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Set-Cookie", "session=abc123")
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        if self.headers.get("x-key") != "s3cr3t":
            return self.say(401, {"why": "no key"})
        self.say(200, {"owner": "ann", "amount": 10 - sum(paid)})

    def do_POST(self):
        length = int(self.headers.get("Content-Length", 0))
        asked = json.loads(self.rfile.read(length))
        paid.append(asked["amount"])
        self.say(200, {"taken": asked["amount"]})

    def log_message(self, *args):
        pass

HTTPServer(("127.0.0.1", 8765), Bank).serve_forever()
