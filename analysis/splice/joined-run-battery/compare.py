"""Tallies one battery log, or two pose by pose: compare.py <log> [<other log>]."""
import collections
import re
import sys


def load(path):
    answers = {}
    for line in open(path, errors="replace"):
        m = re.search(r"BAT (\S+ \S+ \S+ \S+ \S+ \S+): (.*)", line)
        if not m:
            continue
        said = m[2]
        if said.startswith("refused"):
            parts = [re.match(r"refused \w+", said)[0]]
            for name, pattern in (("trim", r"trim: (.*?)( }|$)"), ("", r"decision: (.*?), diag")):
                if found := re.search(pattern, said):
                    parts.append((name + " " + found[1][:40]).strip())
            said = ", ".join(parts)
        elif said.startswith("WRONG"):
            said = "WRONG"
        elif not said.startswith(("right", "NOVOLUME")):
            # An empty result: how far what is owed is from nothing.
            said = "right" if abs(float(said)) < 3e-4 else "WRONG, empty"
        answers[m[1]] = said
    return answers


logs = [load(path) for path in sys.argv[1:]]
if len(logs) == 1:
    tally = collections.Counter(logs[0].values())
else:
    old, new = logs
    tally = collections.Counter(
        ("same: " if old[k] == new[k] else "moved: ") + f"{old[k]} -> {new[k]}"
        for k in old
        if k in new
    )
for said, count in tally.most_common():
    print(count, said)
