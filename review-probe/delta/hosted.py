import re, sys
ansi = re.compile(r'\x1b\[[0-9;]*m')
def load(f):
    res = {}
    for line in open(f, errors="replace"):
        line = ansi.sub('', line)
        m = re.search(r'\s(PASS|FAIL|TIMEOUT|SIGABRT|SIGSEGV|LEAK|FLAKY)\s+\[\s*([\d.]+)s\]\s+\(\s*\d+/\d+\)\s+(\S+)\s+(\S+)', line)
        if m: res.setdefault((m.group(3), m.group(4)), m.group(1))
    return res
b, h = load(sys.argv[1]), load(sys.argv[2])
import collections
print("base", len(b), collections.Counter(b.values())); print("head", len(h), collections.Counter(h.values()))
both = set(b) & set(h)
print("both", len(both), "moved", [(k, b[k], h[k]) for k in both if b[k] != h[k]])
print("base only", len(set(b) - set(h)), "head only", len(set(h) - set(b)))
import json; json.dump({"base": sorted(map(list, b)), "head": sorted(map(list, h))}, open(sys.argv[3], "w"))
