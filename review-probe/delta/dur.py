import re, sys, json
ansi = re.compile(r'\x1b\[[0-9;]*m')
def load(f):
    res = {}
    for line in open(f, errors="replace"):
        line = ansi.sub('', line)
        m = re.search(r'\s(PASS|FAIL)\s+\[\s*([\d.]+)s\]\s+\(\s*\d+/\d+\)\s+(\S+)\s+(\S+)', line)
        if m: res.setdefault((m.group(3), m.group(4)), float(m.group(2)))
    return res
b, h = load(sys.argv[1]), load(sys.argv[2])
both = set(b) & set(h)
sb, sh = sum(b[k] for k in both), sum(h[k] for k in both)
print("common", len(both), "base sum s", round(sb), "head sum s", round(sh), "ratio", round(sh/sb, 3))
r = sorted(((h[k]-b[k], b[k], h[k], k[1]) for k in both), reverse=True)
for x in r[:12]: print(round(x[0]), round(x[1]), round(x[2]), x[3][:110])
print("median ratio", sorted(h[k]/b[k] for k in both if b[k] > 5)[len([k for k in both if b[k]>5])//2])
un = sorted(set(b) - set(h))
print("unreached-on-head base time sum", round(sum(b[k] for k in un)))
