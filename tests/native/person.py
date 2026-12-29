# What a person does with an app, and what a screen reader reads of it.
SCRIPT = """# SCRIPT"""
import ctypes as c, os, subprocess, sys, time
import gi

gi.require_version('Atspi', '2.0')
from gi.repository import Atspi, GLib


class One:
    def __init__(self, node, box):
        self.node = node
        self.role, self.name = node.get_role_name(), node.get_name()
        self.x, self.y, self.w, self.h = box.x, box.y, box.width, box.height
        self.on = node.get_state_set().contains(Atspi.StateType.CHECKED) or node.get_state_set().contains(Atspi.StateType.SELECTED)


KINDS = ['label', 'push button', 'toggle button', 'check box', 'switch', 'slider', 'progress bar', 'text', 'image', 'page tab', 'combo box', 'password text']


def see():
    GLib.MainContext.default().iteration(False)
    desktop, found = Atspi.get_desktop(0), []

    def walk(node, inside):
        if not node: return
        node.clear_cache_single()
        role = node.get_role_name()
        kept = role in KINDS and node.get_name() and not (role == 'label' and inside == node.get_name())
        if kept and node.get_state_set().contains(Atspi.StateType.SHOWING): found.append(One(node, node.get_extents(Atspi.CoordType.WINDOW)))
        if role == 'slider': return
        for at in range(node.get_child_count()):
            child = node.get_child_at_index(at)
            names = [node.get_child_at_index(i).get_name() for i in range(node.get_child_count()) if i != at and node.get_child_at_index(i).get_role_name() in KINDS[3:]]
            own = child.get_name() if child else ''
            walk(child, own if own in names else node.get_name() if kept else inside)

    for at in range(desktop.get_child_count()): walk(desktop.get_child_at_index(at), '')
    return found


def find(name):
    found = [one for one in see() if one.name == name]
    return found[-1] if found else None


def wait(what, over=40):
    end = time.time() + over
    while time.time() < end:
        try:
            if what(): return True
        except GLib.Error: pass
        time.sleep(0.05)
    print('waited in vain')


def tool(*words): subprocess.run(['xdotool', *map(str, words)], check=True, stdout=subprocess.DEVNULL)
def tool_out(*words): return subprocess.run(['xdotool', *map(str, words)], capture_output=True, text=True).stdout.strip()
def press(x, y): tool('mousemove', x, y, 'click', 1)
def at(name, across):
    one = find(name)
    press(one.x + across, one.y + one.h // 2 if one.h < 60 else one.y + 30)
def click(name):
    wait(lambda: find(name))
    one = find(name)
    press(one.x + one.w // 2, one.y + one.h // 2)
def type(words): tool('type', '--delay', 5, words)
def key(name): tool('key', name)
def held(name):
    """What a control says that it holds."""
    def walk(node):
        if node.get_text_iface() and node.get_role_name() != 'label': return Atspi.Text.get_text(node, 0, -1)
        if node.get_role_name() == 'label' and node.get_name() and node.get_state_set().contains(Atspi.StateType.SHOWING): return node.get_name()
        for at in range(node.get_child_count()):
            words = walk(node.get_child_at_index(at))
            if words: return words
        return ''
    return walk(find(name).node)
def said(): return next(one.name for one in see() if one.name.startswith('said '))
def color(x, y): return subprocess.run(['import', '-window', 'root', '-crop', f'1x1+{x}+{y}', '-depth', '8', '-format', '%[hex:p{0,0}]', 'info:-'], capture_output=True, text=True).stdout.lower().join(['#', ''])
def window(): return subprocess.run(['xdotool', 'search', '--onlyvisible', '--name', '.'], capture_output=True, text=True).stdout.split()[-1]
def resize(wide, tall): tool('windowsize', '--sync', window(), wide, tall)


def close():
    """Closes the window as its close button does. No program that manages windows runs here."""
    x = c.CDLL('libX11.so.6')
    x.XOpenDisplay.restype, x.XInternAtom.restype, x.XInternAtom.argtypes = c.c_void_p, c.c_ulong, [c.c_void_p, c.c_char_p, c.c_int]

    class Message(c.Structure):
        _fields_ = [('type', c.c_int), ('serial', c.c_ulong), ('sent', c.c_int), ('display', c.c_void_p), ('window', c.c_ulong), ('kind', c.c_ulong), ('format', c.c_int), ('data', c.c_long * 5), ('rest', c.c_long * 24)]
    screen, to = c.c_void_p(x.XOpenDisplay(None)), int(window())
    message = Message(33, 0, 1, screen, to, x.XInternAtom(screen, b'WM_PROTOCOLS', 0), 32)
    message.data[0] = x.XInternAtom(screen, b'WM_DELETE_WINDOW', 0)
    x.XSendEvent(screen, c.c_ulong(to), 0, 0, c.byref(message))
    x.XSync(screen, 0)


sys.stdout = open('said.txt', 'w', buffering=1)
# The display can be a moment behind the command that starts it.
for tries in range(200):
    if subprocess.run(['xdotool', 'getdisplaygeometry'], capture_output=True).returncode == 0: break
    time.sleep(0.1)
else: print('the display never came', file=sys.stderr)
app = subprocess.Popen(['./try'], env=dict(os.environ, XDG_STATE_HOME=os.getcwd() + '/state'))
try:
    wait(see, 90)
    tool('windowfocus', '--sync', window())
    time.sleep(0.3)
    exec(SCRIPT)
finally:
    if app.poll() is None: app.kill()
