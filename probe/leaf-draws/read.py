"""read.py OLD NEW: compares two output folders (d-1 .. d-4) of leaf-draws."""
import collections, sys


def rd(folder):
    draws = {}
    for s in "1234":
        for line in open(f"{folder}/d-{s}", errors="replace"):
            if line.startswith("RUN"):
                p = line.rstrip().split(" | ")
                cols = dict(x.split("=", 1) for x in p[1:] if "=" in x)
                draws[tuple(p[0].split()[1:3])] = (p[0], cols)
    return draws


old, new = map(rd, sys.argv[1:3])
both = sorted(set(old) & set(new), key=lambda k: (k[0], int(k[1])))
for col, good in (("ops", "OK"), ("leaf", "CERTIFIES")):
    is_good = lambda d, k: d[k][1][col] == good
    print(col, len(both), sum(is_good(old, k) for k in both), "->", sum(is_good(new, k) for k in both))
    for k in both:
        if is_good(old, k) != is_good(new, k):
            lost = is_good(old, k)
            print("  LOST" if lost else "  GAINED", new[k][0], "|", (new if lost else old)[k][1][col])
print("operations succeed, leaf does not certify, in NEW:")
odd = [new[k][1]["leaf"] for k in both if new[k][1]["ops"] == "OK" and new[k][1]["leaf"] != "CERTIFIES"]
for says, n in collections.Counter(odd).most_common():
    print(f"  {n:4} {says}")
