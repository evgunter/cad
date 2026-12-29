#!/usr/bin/env python3
"""check-list.py LIST HEAD [EPS]: fails while a test of LIST has neither a verdict at HEAD nor a stated reason.

LIST is `cargo nextest list --message-format json` made on HEAD itself, the slow
profile included (`--profile ci --ignore-default-filter -E 'not default()'` for the
slow set). A list is never carried over a merge: make it again on the new head.
Verdicts are ../asked.tsv, reasons ../not-asked.tsv (`test, head, reason`; a test may
end in `*`). EPS defaults to 1e-9.
"""
import collections, json, os, sys

HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
listed, head, eps = sys.argv[1], sys.argv[2], (sys.argv + ["1e-9"])[3]
tests = [
    f"{binary} {name}"
    for binary, suite in json.load(open(listed))["rust-suites"].items()
    for name, case in suite["testcases"].items()
    if case["filter-match"]["status"] == "matches" and not case["ignored"]
]


def rows(name):
    path = os.path.join(HERE, name)
    if os.path.exists(path):
        for line in open(path):
            if line.strip() and not line.startswith("#"):
                yield line.rstrip("\n").split("\t")


same = lambda h: h and (h.startswith(head) or head.startswith(h))
asked = {r[0] for r in rows("asked.tsv") if same(r[1]) and r[2] == eps}
reasons = [r[0] for r in rows("not-asked.tsv") if same(r[1]) and len(r) > 2 and r[2]]
exact, stems = {r for r in reasons if r[-1] != "*"}, tuple(r[:-1] for r in reasons if r[-1] == "*")
left = [t for t in tests if t not in asked and t not in exact and not (stems and t.startswith(stems))]
print(f"{len(tests)} tests listed, {sum(t in asked for t in tests)} with a verdict at {head}, {len(left)} with neither verdict nor reason")
by = collections.Counter((t.split(" ")[0], t.split(" ", 1)[1].split("::")[0]) for t in left)
for (binary, module), n in by.most_common():
    print(f"  {n}\t{binary}\t{module}")
if not tests:
    sys.exit("the list holds no test")
sys.exit(1 if left else 0)
