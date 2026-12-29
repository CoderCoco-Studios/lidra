#!/usr/bin/env python3
"""Prints a Lidra program without its rules and choices: without.py FILE.

What the code does, its tests and what its goals are for all stay."""
import re, sys

code = open(sys.argv[1]).read()
code = re.sub(r"^  (?:rule|choice) \w+ \".*\"\n", "", code, flags=re.M)
code = re.sub(r"^  keeps .*\n", "", code, flags=re.M)
code = re.sub(r"^test (?!after\b|typing\b|doing\b|for\b)\w+(?=:| \{| after| typing| doing)(?::)?", "test", code, flags=re.M)
code = re.sub(r"^((?:export |recursive )?(?:fn|action|view) .*)\n\{$", r"\1 {", code, flags=re.M)
print(code, end="")
