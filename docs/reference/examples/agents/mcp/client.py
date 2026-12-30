"""Sends JSON-RPC lines to a program that speaks MCP on standard input and output,
and prints each answer. Usage: python3 client.py [--pretty] requests.jsonl -- lidra mcp"""
import json, subprocess, sys

split = sys.argv.index("--")
requests, command = sys.argv[split - 1], sys.argv[split + 1:]
child = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
for line in open(requests):
    line = line.strip()
    if not line:
        continue
    print(">>> " + line)
    child.stdin.write(line + "\n")
    child.stdin.flush()
    if '"id"' not in line:
        continue
    answer = child.stdout.readline()
    if "--pretty" in sys.argv[:split]:
        answer = json.dumps(json.loads(answer), indent=2, ensure_ascii=False)
    print("<<< " + answer.rstrip())
child.stdin.close()
sys.exit(child.wait())
