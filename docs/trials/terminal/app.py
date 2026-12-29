"""A pretend chat drawn two ways, to see what a resize and an ending leave behind.

python3 app.py above|careful|whole
  above    finished rows are printed, and a live part under them is erased and drawn again
  careful  the same, but works out how the terminal has wrapped the live part before erasing it
  whole    the app has the whole window, and prints the finished rows when it ends
"""
import os, signal, sys, time

how = sys.argv[1]
out = sys.stdout
wide, tall = os.get_terminal_size()
rows, drawn, screen = [], [], []
sent = []


def write(text):
    sent.append(len(text.encode()))
    out.write(text)
    out.flush()


def live(count):
    bar = "─" * (wide - 2)
    return [f"Answering {count}", f"╭{bar}╮", "│ > " + " " * (wide - 5) + "│", f"╰{bar}╯"]


def erase():
    if not drawn:
        return ""
    lines = len(drawn)
    if how == "careful":
        lines = sum(max(1, -(-len(line) // wide)) for line in drawn)
    return "\r" + (f"\x1b[{lines - 1}A" if lines > 1 else "") + "\x1b[J"


def show(count, finished=None):
    global drawn, screen
    if finished:
        rows.append(finished)
    if how == "whole":
        body = (rows + [""] * tall)[: tall - 4] if len(rows) < tall - 4 else rows[-(tall - 4):]
        now = body + live(count)
        changed = [f"\x1b[{at + 1};1H{line}\x1b[K" for at, line in enumerate(now) if at >= len(screen) or screen[at] != line]
        screen = now
        write("\x1b[?2026h" + "".join(changed) + "\x1b[?2026l")
        return
    text = erase() + (finished + "\r\n" if finished else "")
    drawn = live(count)
    write(text + "\r\n".join(drawn))


def resized(*_):
    global wide, tall, screen
    wide, tall = os.get_terminal_size()
    screen = []
    if how == "whole":
        out.write("\x1b[2J")


signal.signal(signal.SIGWINCH, resized)
if how == "whole":
    write("\x1b[?1049h\x1b[?25l")
for count in range(150):
    show(count, f"row-{count // 5:03}" if count % 5 == 0 else None)
    time.sleep(0.02)
if how == "whole":
    write("\x1b[?1049l\x1b[?25h" + "\r\n".join(rows) + "\r\n")
else:
    write(erase() + "\r\n")
sys.stderr.write("")
