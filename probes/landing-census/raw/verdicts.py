#!/usr/bin/env python3
"""verdicts.py HEAD EPS LOG...: every test a nextest log gives a verdict for, passes too, as rows of asked.tsv.

Prints `test, head, eps, verdict, seconds`. A test killed at the cap is `no verdict`.
Append its output to ../asked.tsv after every run.
"""
import re, sys

SAID = {"PASS": "pass", "FAIL": "red", "TIMEOUT": "no verdict"}
head, eps, logs = sys.argv[1], sys.argv[2], sys.argv[3:]
rows = {}
for log in logs:
    text = re.sub(r"\x1b\[[0-9;]*m", "", open(log, errors="replace").read())
    for kind, secs, test in re.findall(r"^ +(PASS|FAIL|TIMEOUT) \[\s*>?([\d.]+)s\] (?:\([^)]*\) )?(\S+ \S+)$", text, re.M):
        rows[test] = (SAID[kind], secs)
for test, (said, secs) in sorted(rows.items()):
    print(test, head, eps, said, secs, sep="\t")
