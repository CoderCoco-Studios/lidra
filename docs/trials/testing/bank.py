"""Runs a real shop program against a real, local bank that has each kind of trouble.

The shop is built twice: as it is, and with a new order number for every press of Pay.
Pay is typed again when the first answer was unsure. Takes about 20 seconds.
"""
import http.server, json, os, pathlib, shutil, subprocess, tempfile, threading, time

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
LIDRA = os.environ.get("LIDRA", str(ROOT / "target/release/lidra"))
TROUBLES = ["Fine", "Slow", "TooSlow", "Broken", "Down", "Silent", "AnswerLost"]


class Bank(http.server.ThreadingHTTPServer):
    daemon_threads = True

    def __init__(self, trouble):
        super().__init__(("127.0.0.1", 0), Answers)
        self.trouble, self.paid = trouble, {}


class Answers(http.server.BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_POST(self):
        bank, trouble = self.server, self.server.trouble
        payment = json.loads(self.rfile.read(int(self.headers["content-length"])))
        if trouble == "Silent":
            return time.sleep(30)
        if trouble == "Down":
            return self.connection.close()
        if trouble == "Broken":
            self.send_response(500)
            return self.end_headers()
        bank.paid.setdefault(payment["order"], payment["amount"])
        if trouble == "AnswerLost":
            return self.connection.close()
        time.sleep({"Slow": 3, "TooSlow": 12}.get(trouble, 0))
        self.send_response(200)
        self.send_header("content-length", "2")
        self.end_headers()
        self.wfile.write(b"{}")


def run(program, trouble, results, key):
    bank = Bank(trouble)
    threading.Thread(target=bank.serve_forever, daemon=True).start()
    env = {k: v for k, v in os.environ.items() if "proxy" not in k.lower()}
    shop = subprocess.Popen([program, f"http://127.0.0.1:{bank.server_port}"],
                            stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env)

    def pay():
        shop.stdin.write("pay\n")
        shop.stdin.flush()
        shown = shop.stdout.readline()
        while "Paying" in shown:
            shown = shop.stdout.readline()
        return shown.strip()

    shown, first = [pay()], len(bank.paid)
    if "did not answer" in shown[0]:
        bank.trouble = "Fine"
        shown.append(pay())
    shop.stdin.close()
    shop.wait(5)
    results[key] = (first, len(bank.paid), " / ".join(shown))


with tempfile.TemporaryDirectory() as folder:
    results, runs = {}, []
    for kind, number in [("as it is", '"A-100"'), ("new number", '"A-100-{shop.tries}"')]:
        place = pathlib.Path(folder) / kind.replace(" ", "_")
        place.mkdir()
        shutil.copy(ROOT / "docs/programs/tea/payments.lid", place)
        code = (HERE / "shop.lid").read_text()
        assert code.count('"A-100"') == 1
        (place / "shop.lid").write_text(code.replace('"A-100"', number))
        subprocess.run([LIDRA, "build", str(place / "shop.lid")], check=True, capture_output=True)
        for trouble in TROUBLES:
            runs.append(threading.Thread(target=run, args=(str(place / "shop"), trouble, results, (kind, trouble))))
    for one in runs:
        one.start()
    for one in runs:
        one.join()

print(f"{'Order number':<13}{'Bank':<12}{'Taken':<7}{'In the end':<12}Shown")
for (kind, trouble), (first, last, shown) in sorted(results.items()):
    print(f"{kind:<13}{trouble:<12}{first:<7}{last:<12}{shown}")
