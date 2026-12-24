import re
import sys
import glob
import os

os.chdir(sys.argv[1])  # the folder holding dump/
# compare the finished bodies of p0 and p1: same text once numbers are read to the move's size and node ids dropped
num = re.compile(r"^-?\d+\.\d+(e-?\d+)?$|^-?\d+e-?\d+$")


def toks(p):
    out = []
    for line in open(p):
        out += re.findall(r"-?\d+\.?\d*(?:e-?\d+)?|\w+|[^\w\s]", line)
    return out


for a in sorted(glob.glob("dump/*-p0-ask*.txt")):
    b = a.replace("-p0-", "-p1-")
    A, B = toks(a), toks(b)
    worst = 0
    other = []
    if len(A) != len(B):
        print(a, "LEN", len(A), len(B))
    for i, (x, y) in enumerate(zip(A, B, strict=False)):
        if x == y:
            continue
        if num.match(x) or num.match(y):
            try:
                d = abs(float(x) - float(y))
                worst = max(worst, d)
            except ValueError:
                other.append((x, y, A[max(0, i - 6) : i]))
                continue
            if d > 1e-4:
                other.append((x, y, A[max(0, i - 6) : i]))
        else:
            other.append((x, y, A[max(0, i - 6) : i]))
    print(
        os.path.basename(a), "worst float move", worst, "other", len(other), other[:4]
    )
