"""hooked.py <run.hooked>...: how many cuts of hooked_prisms.rs each run built,
refused and got wrong, a volume against the same cut of the straight prism."""
import collections
import re
import sys

for path in sys.argv[1:]:
    got = {}
    for line in open(path):
        m = re.match(r"([a-z ]+)/(\S+) (\(\S+\)) (split|inter|minus|from|union) (.*)", line)
        if m:
            got[m.groups()[:4]] = m[5]
    count, why = collections.Counter(), collections.Counter()
    for (name, hook, plane, op), said in got.items():
        straight = got["plain", hook, plane, op]
        kind = "plain" if name == "plain" else "hooked"
        if "REFUSED" in said or said.startswith("Err"):
            count[kind, "refused"] += 1
            why[re.sub(r'.*REFUSED ', "", said)[:45].split("{")[0]] += 1
        elif kind == "hooked" and "REFUSED" not in straight:
            read = [[float(x) for x in re.findall(r"\d+\.\d+", s)] for s in (said, straight)]
            same = len(read[0]) == len(read[1]) and all(abs(a - b) < 2e-6 for a, b in zip(*read))
            count[kind, "right" if same else "WRONG"] += 1
            if not same:
                print("WRONG", name, hook, plane, op, said, "not", straight)
        else:
            count[kind, "built"] += 1
    print(path, dict(count), dict(why.most_common(6)))
