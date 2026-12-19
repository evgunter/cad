#!/usr/bin/env python3
"""Compare the line-foot battery's rows on two trees.

Usage: tally.py <base.tsv> <head.tsv> <eps>

Rows pair by position (both trees run the same fixture). Prints, per
family and kind: the verdicts that differ, by direction; and on each
side the readings judged wrong against the truth outside the band's
escalation (K = 10, so |truth| > 10.1 eps), and the refusals there.
"""

import collections
import sys

K = 10.0


def judge(row, eps):
    fam, _kind, _, _place, _a, b, truth, verdict = row
    if fam == "door":
        k = float(b)
        if abs(k) <= K * 1.01:
            return "band"
        if verdict.startswith("refused"):
            return "refused"
        crosses = k > 0
        if verdict == "meet0":
            return "ok" if not crosses else "WRONG"
        if verdict == "meet2":
            return "ok" if crosses else "WRONG"
        return "WRONG" if not crosses else "touch"
    t = float(truth)
    if abs(t) <= K * eps * 1.01:
        return "band"
    if verdict.startswith("refused"):
        return "refused"
    want = "In" if t < 0 else "Out"
    return "ok" if verdict == want else "WRONG"


def main():
    base_path, head_path, eps = sys.argv[1], sys.argv[2], float(sys.argv[3])
    rows = []
    for path in (base_path, head_path):
        with open(path) as f:
            rows.append([line.rstrip("\n").split("\t") for line in f if line.strip()])
    base, head = rows
    assert len(base) == len(head), "the two trees ran different fixtures"
    moved = collections.Counter()
    judged = {"base": collections.Counter(), "head": collections.Counter()}
    examples = {}
    for b, h in zip(base, head, strict=False):
        assert b[:7] == h[:7], (b, h)
        key = (b[0], b[1], b[3] if b[0] == "door" else b[3] + "/" + b[4])
        if b[7] != h[7]:
            moved[(*key, b[7], h[7])] += 1
            examples.setdefault((*key, b[7], h[7]), h[:7])
        for side, r in (("base", b), ("head", h)):
            judged[side][(*key, judge(r, eps))] += 1
    print(f"# eps {eps:g}: {len(base)} readings; verdicts that moved, base -> head")
    for k, n in sorted(moved.items()):
        print(f"moved\t{n}\t" + "\t".join(k) + "\teg\t" + " ".join(examples[k][4:7]))
    print(
        "# judged against the truth outside K eps (ok / WRONG / touch / refused / band)"
    )
    keys = sorted({k[:3] for s in judged.values() for k in s})
    for k in keys:
        cells = []
        for side in ("base", "head"):
            c = judged[side]
            cells.append(
                side
                + " "
                + " ".join(
                    f"{v}={c[(*k, v)]}"
                    for v in ("ok", "WRONG", "touch", "refused", "band")
                )
            )
        print("judged\t" + "\t".join(k) + "\t" + "\t".join(cells))


if __name__ == "__main__":
    main()
