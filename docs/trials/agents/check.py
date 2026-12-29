#!/usr/bin/env python3
"""Checks one finished task: check.py TASK FOLDER. The agent never sees this.

Uses the `lidra` that LIDRA names, or the one on the path. FOLDER is left as it is."""
import json, os, re, shutil, subprocess, sys, tempfile

here = os.path.dirname(os.path.abspath(__file__))
task, folder = sys.argv[1:3]
task = os.path.join(here, "tasks", task)
lidra = os.environ.get("LIDRA", "lidra")
check = json.load(open(os.path.join(task, "check.json")))
wrong = []


def ran(words, typed=""):
    return subprocess.run([lidra, *words], cwd=work, input=typed, capture_output=True, text=True, timeout=120)


def intent(code):
    """The goals, rules, choices and tests of a file, without regard to spaces."""
    starts = r"^ *(?:goal|rule|choice|test)\b.*?(?=^\S|^  (?:rule|choice)\b|\Z)"
    return {re.sub(r"[\s,]+", "", found) for found in re.findall(starts, code, re.S | re.M)}


with tempfile.TemporaryDirectory() as above:
    work = os.path.join(above, "work")
    os.mkdir(work)
    codes = {name: open(os.path.join(folder, name)).read() for name in os.listdir(folder) if name[1:].endswith(".lid")}
    for name, code in codes.items():
        open(os.path.join(work, name), "w").write(code)
    for name in [check["file"], *check.get("needs", [])]:
        if name not in codes:
            sys.exit(f"FAILED: there is no {name}")
    everything = "\n".join(codes.values())
    start = os.path.join(task, "start")
    for name in os.listdir(start) if os.path.isdir(start) else []:
        for lost in intent(open(os.path.join(start, name)).read()) - intent(everything):
            wrong.append(f"gone or changed: {lost}")
    wrong += [f"nowhere in the code: {part}" for part in check.get("source_has", []) if part not in everything]
    tested = ran(["test", check["file"]])
    if tested.returncode:
        wrong.append("lidra test fails:\n" + tested.stdout + tested.stderr)
    for step in [] if tested.returncode else check["steps"]:
        if "add_tests" in step:
            with open(os.path.join(work, check["file"]), "a") as file:
                file.write(step["add_tests"])
            tested = ran(["check", check["file"]])
            if tested.returncode:
                wrong.append("a hidden test fails:\n" + tested.stdout + tested.stderr)
            continue
        for name, text in step.get("files", {}).items():
            path = os.path.join(work, name)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            if not name.endswith("/"):
                open(path, "w").write(text)
        got = ran(["run", step["run"], *step["words"]], step.get("typed", ""))
        said = f"lidra run {step['run']} {step['words']}\n  gave {got.returncode}, {got.stdout!r}, {got.stderr!r}"
        if got.returncode != step["code"]:
            wrong.append(f"{said}\n  expected exit code {step['code']}")
        elif "out" in step and [line.rstrip() for line in got.stdout.rstrip("\n").split("\n")] != (step["out"] or [""]):
            wrong.append(f"{said}\n  expected {step['out']}")
        parts = step.get("out_has", [])
        for part in [parts] if isinstance(parts, str) else parts:
            if part not in got.stdout:
                wrong.append(f"{said}\n  expected to find {part!r}")
        if step.get("err_has", "") not in got.stderr:
            wrong.append(f"{said}\n  expected to find {step['err_has']!r} on standard error")
        if step["code"] == 1 and not got.stderr.strip():
            wrong.append(f"{said}\n  expected a reason on standard error")

print("\n".join(["FAILED", *wrong]) if wrong else "PASSED")
sys.exit(bool(wrong))
