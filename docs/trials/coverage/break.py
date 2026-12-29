"""Changes one line of a sample program at a time and asks whether its tests notice.

Each line of code gets at most one change, the first that fits. A change that the checker refuses is not counted.
Where the tests still pass, the line is made to stop the program instead, which shows whether a test runs it at all.
"""
import concurrent.futures, os, pathlib, re, shutil, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parents[3]
LIDRA = os.environ.get("LIDRA", str(ROOT / "target/release/lidra"))
CHANGES = [(r" == ", " != "), (r" != ", " == "), (r" <= ", " < "), (r" >= ", " > "), (r" < ", " <= "),
           (r" > ", " >= "), (r" and ", " or "), (r" or ", " and "), (r"\btrue\b", "false"), (r"\bfalse\b", "true"),
           (r" \+= ", " -= "), (r" -= ", " += "), (r" \+ ", " - "), (r" - ", " + "), (r" \* ", " + "),
           (r"\bnot ", ""), (r"(?<![\w.\"])(\d+)(?![\w.\"])", lambda m: str(int(m[1]) + 1))]


def sites(lines):
    """The lines that hold code: not tests, reasons, imports or what a type looks like."""
    skip = None
    for at, line in enumerate(lines):
        word = line.split(" ")[0]
        if not line.startswith((" ", "}", ")", "]", "{")) and line:
            skip = word in ("test", "goal", "import", "type", "error", "module", "test:", "export") or line.startswith("test")
        if not skip and line.strip():
            yield at, line


def changed(line):
    parts = re.split(r'("(?:[^"\\]|\\.)*")', line)
    for find, put in CHANGES:
        for i in range(0, len(parts), 2):
            new = re.sub(find, put, parts[i], count=1)
            if new != parts[i]:
                return "".join(parts[:i] + [new] + parts[i + 1:])


def stopped(line):
    """The line with a stop in it, where the shape of the line allows one."""
    before = re.match(r"(\s*)", line)[1]
    if " => " in line and not line.rstrip().endswith("{"):
        return line.split(" => ")[0] + ' => bug "here"'
    whole = re.match(r"((?:action|fn) .*?) \{ (.*) \}$", line)
    if whole:
        return f'{whole[1]} {{\n  if 1 < 2 {{ bug "here" }}\n  {whole[2]}\n}}'
    if line.startswith("const"):
        return None
    if re.match(r"\s*(const|var|if|for|while|return|[a-z_]+(\[.*\])? [-+*/]?= )", line):
        return f'{before}if 1 < 2 {{ bug "here" }}\n{line}'


def ask(program, lines, at, line):
    with tempfile.TemporaryDirectory() as folder:
        place = pathlib.Path(folder) / program.name
        place.write_text("\n".join(lines[:at] + [line] + lines[at + 1:]))
        try:
            ran = subprocess.run([LIDRA, "check", str(place)], capture_output=True, text=True, timeout=20)
        except subprocess.TimeoutExpired:
            return "noticed"
    if ran.returncode == 0:
        return "passed"
    return "noticed" if "test failed" in ran.stderr or "test stopped" in ran.stderr or "never finished" in ran.stderr else "refused"


def one(job):
    program, lines, at, line = job
    answer = ask(program, lines, at, changed(line))
    if answer == "passed":
        stop = stopped(line)
        ran = ask(program, lines, at, stop) if stop else "refused"
        answer = {"noticed": "run, not noticed", "passed": "never run", "refused": "not noticed, unknown if run"}[ran]
    return program.name, at + 1, answer, line.strip(), changed(line).strip()


jobs = []
for name in sys.argv[1:]:
    program = pathlib.Path(name)
    lines = program.read_text().split("\n")
    jobs += [(program, lines, at, line) for at, line in sites(lines) if changed(line)]
with concurrent.futures.ThreadPoolExecutor(4) as pool:
    found = list(pool.map(one, jobs))
for kind in ("noticed", "run, not noticed", "never run", "not noticed, unknown if run", "refused"):
    print(f"{sum(f[2] == kind for f in found):4} {kind}")
for name, at, answer, was, now in found:
    if answer not in ("noticed", "refused"):
        print(f"{name}:{at}: {answer}\n    {was}\n    {now}")
