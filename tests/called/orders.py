# Hands access to a library, from Python.
import http.server
import os
import sys
import threading
import time

import orders
from orders import Clock, Files, Network, Programs, Random, Settings, Terminal, count_words, dice, fetch, greet, load, plain, save, setting, wait_for


def fails(how, words, call):
    try:
        call()
    except Exception as why:
        assert type(why) is how and (words is None or str(why) == words), repr(why)
        return why
    raise AssertionError(f"it did not fail with {how.__name__}")


os.makedirs("shop", exist_ok=True)
files = Files.inside("shop")
assert save(name="one.txt", lines=["Tea", "Milk"], files=files) is None
with open("shop/one.txt") as file:
    assert file.read() == "Tea\nMilk"
assert load(name="shop/one.txt", files=Files.all) == ["Tea", "Milk"]
assert load(name="one.txt", files=Files.all.inside(".").inside("shop")) == ["Tea", "Milk"]
why = fails(orders.FileError, None, lambda: load(name="../main.py", files=files))
assert (why.name, why.why) == ("../main.py", "it is outside the folder shop")
fails(orders.Missing, "There is no order two.txt.", lambda: load(name="two.txt", files=files))

fails(TypeError, "files has to be Files, such as Files.all, and is 'shop'", lambda: load(name="one.txt", files="shop"))
fails(TypeError, "files has to be Files, such as Files.all, and is of the type Clock", lambda: load(name="one.txt", files=Clock.all))
fails(TypeError, "Files is not made by calling it. Hand over Files.all or a part of it", Files)
fails(TypeError, "Files is narrowed with a str, and was given 1", lambda: Files.inside(1))

# Other threads go on while calls wait.
asked = []
turns = 0
start = time.monotonic()


def tell(done):
    asked.append(done)
    return done < 4


threads = [threading.Thread(target=wait_for, kwargs={"time": "0.05", "clock": Clock.all, "tell": tell}) for _ in range(20)]
[thread.start() for thread in threads]
while any(thread.is_alive() for thread in threads):
    turns += 1
    time.sleep(0.005)
assert len(asked) == 100
assert turns > 10 and time.monotonic() - start < 2, (turns, time.monotonic() - start)
assert wait_for(time="0", clock=Clock.all, tell=lambda done: plain(done) < 3) == 2


# This program answers what the library asks for.
class Answers(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.end_headers()
        self.wfile.write(b"hello")

    def log_message(self, *_):
        pass


server = http.server.HTTPServer(("127.0.0.1", 0), Answers)
threading.Thread(target=server.serve_forever, daemon=True).start()
address = f"http://127.0.0.1:{server.server_port}/"
assert fetch(address=address, network=Network.only(address)) == "hello"
fails(orders.NetworkError, None, lambda: fetch(address=address, network=Network.only("http://127.0.0.2/")))
server.shutdown()

assert count_words(text="a b c", programs=Programs.only("wc")) == "3"
fails(orders.ProgramError, None, lambda: count_words(text="a", programs=Programs.only("ls")))
os.environ["SHOP"] = "corner"
assert setting(name="SHOP", settings=Settings.all) == "corner 0"
assert dice(Random.all) is True
sys.stdout.flush()
assert greet(Terminal.all) == "Ann"
print("all is well")
