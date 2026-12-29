"""Draws a running Lidra program with GTK's own controls, from the messages its page gets.

python3 controls.py ./todo_screen picture.png [label=text ...] [press label ...]
Covers only the elements that the to-do and calculator examples use."""
import base64, json, os, re, socket, struct, subprocess, sys, time

import gi
gi.require_version("Gtk", "4.0")
from gi.repository import GLib, Gtk

GAPS = {"Tiny": 4, "Small": 8, "Medium": 16, "Large": 24, "Huge": 40}


class Line:
    """The program's side of the page: a WebSocket on this machine."""

    def __init__(self, program):
        self.program = subprocess.Popen([program], stdout=subprocess.PIPE, text=True, env={**os.environ, "PATH": "/nonexistent"})
        host, key = re.search(r"http://([\d.:]+)/#(\S+)", self.program.stdout.readline()).groups()
        name, port = host.split(":")
        self.to = socket.create_connection((name, int(port)))
        secret = base64.b64encode(os.urandom(16)).decode()
        self.to.sendall(f"GET /line HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: {secret}\r\n\r\n".encode())
        self.held = b""
        while b"\r\n\r\n" not in self.held:
            self.held += self.to.recv(4096)
        self.held = self.held.split(b"\r\n\r\n", 1)[1]
        self.count = 0
        self.frame(key)
        self.frame(json.dumps({"count": 0, "what": {"Hello": {"address": ""}}}))

    def frame(self, words):
        data, mask = words.encode(), os.urandom(4)
        size = bytes([0x80 | len(data)]) if len(data) < 126 else b"\xfe" + struct.pack(">H", len(data))
        self.to.sendall(b"\x81" + size + mask + bytes(b ^ mask[i % 4] for i, b in enumerate(data)))

    def tell(self, what, **holds):
        self.count += 1
        self.frame(json.dumps({"count": self.count, "what": {what: holds}}))

    def messages(self):
        """Every whole message that has come."""
        self.held += self.to.recv(1 << 20)
        while len(self.held) > 1:
            size, at = self.held[1] & 127, 2
            if size == 126:
                size, at = struct.unpack(">H", self.held[2:4])[0], 4
            elif size == 127:
                size, at = struct.unpack(">Q", self.held[2:10])[0], 10
            if len(self.held) < at + size:
                return
            kind, data, self.held = self.held[0] & 15, self.held[at:at + size], self.held[at + size:]
            if kind == 1:
                yield json.loads(data)


class Window:
    def __init__(self, line):
        self.line, self.all, self.kinds, self.holds = line, {}, {}, {}
        self.window = Gtk.Window(default_width=420, default_height=560)
        self.root = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
        self.window.set_child(self.root)
        self.all[0] = self.root

    def add(self, element, shows, **_):
        kind, holds = next(iter(shows.items()))
        across = kind == "Room" and holds["across"]
        made = {
            "Room": lambda: Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL if across else Gtk.Orientation.VERTICAL),
            "Page": lambda: Gtk.Box(orientation=Gtk.Orientation.VERTICAL, margin_top=16, margin_bottom=16, margin_start=16, margin_end=16),
            "Grid": lambda: Gtk.Grid(column_homogeneous=True),
            "Words": lambda: Gtk.Label(xalign=0, wrap=True),
            "Readout": lambda: Gtk.Label(xalign=1, css_classes=["title-1"]),
            "Button": Gtk.Button,
            "Toggle": lambda: Gtk.Switch(valign=Gtk.Align.CENTER),
            "Field": lambda: Gtk.Entry(hexpand=True),
        }[kind]()
        self.all[element], self.kinds[element] = made, kind
        if kind == "Button":
            made.connect("clicked", lambda _: self.line.tell("Pressed", element=element, part=None))
        if kind == "Toggle":
            made.connect("state-set", lambda *_: self.line.tell("Pressed", element=element, part=None) or True)
        if kind == "Field":
            made.connect("changed", lambda box: self.quiet or self.line.tell("Changed", element=element, text=box.get_text()))
            made.connect("activate", lambda box: self.line.tell("Entered", element=element, text=box.get_text()))
        self.change(element, shows)

    quiet = False

    def change(self, element, shows, **_):
        (kind, holds), it = next(iter(shows.items())), self.all[element]
        self.holds[element] = holds
        if kind == "Room":
            it.set_spacing(GAPS.get(holds["gap"], 0) if isinstance(holds["gap"], str) else 0)
        elif kind == "Grid":
            it.columns = len(holds["columns"])
            it.set_row_spacing(8), it.set_column_spacing(8)
        elif kind == "Page":
            self.window.set_title(holds["title"])
        elif kind == "Words":
            it.set_text(holds["words"])
        elif kind == "Readout":
            it.set_text(holds["words"])
        elif kind == "Button":
            it.set_label(holds["label"])
            it.set_css_classes({"Strong": ["suggested-action"], "Quiet": ["flat"], "Danger": ["destructive-action"]}.get(holds["tone"], []))
        elif kind == "Toggle":
            self.name(it, holds["label"])
            it.set_state(holds["on"]), it.set_active(holds["on"])
        elif kind == "Field":
            self.name(it, holds["label"])
            it.set_placeholder_text(holds["label"])
            if it.get_text() != holds["text"]:
                self.quiet = True
                it.set_text(holds["text"])
                self.quiet = False

    @staticmethod
    def name(it, label):
        it.update_property([Gtk.AccessibleProperty.LABEL], [label])

    def move(self, inside, order):
        up = self.all[inside]
        while up.get_first_child():
            up.remove(up.get_first_child())
        for at, one in enumerate(order):
            up.attach(self.all[one], at % up.columns, at // up.columns, 1, 1) if hasattr(up, "columns") else up.append(self.all[one])

    def apply(self, orders):
        for order in orders:
            what, holds = next(iter(order.items())) if isinstance(order, dict) else (order, {})
            {"Add": self.add, "Change": self.change, "Move": self.move}.get(what, lambda **_: None)(**holds)

    def labelled(self, label):
        return next(self.all[at] for at, holds in self.holds.items() if holds.get("label") == label and self.all[at].get_root())


def main():
    line = Line(sys.argv[1])
    Gtk.init()
    window, loop, steps = Window(line), GLib.MainLoop(), sys.argv[3:]
    window.window.present()

    def heard(*_):
        for orders in line.messages():
            window.apply(orders)
        return True

    def step():
        if not steps:
            subprocess.run(["import", "-window", "root", sys.argv[2]])
            loop.quit()
            return False
        words = steps.pop(0)
        if "=" in words:
            label, text = words.split("=", 1)
            window.labelled(label).set_text(text)
        else:
            it = window.labelled(words)
            it.activate() if isinstance(it, Gtk.Switch) else it.emit("clicked")
        return True

    GLib.io_add_watch(line.to.fileno(), GLib.IO_IN, heard)
    GLib.timeout_add(700, step)
    loop.run()
    print("memory of the window, MB:", int(re.search(r"VmRSS:\s+(\d+)", open("/proc/self/status").read())[1]) // 1024)
    line.program.kill()


main()
