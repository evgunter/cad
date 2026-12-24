"""The PR's first tables: each judged arc's verdict on main, at the first
fix pass and at the unit's head, line for line.

usage: python3 analyze_final.py, beside `judged.main`, `judged.head12b` and
`judged.head4` (`zz_gapjudge`'s output). Rows lying on the surface (every
arc's ends on, on) are set aside.
"""

import collections


def load(v):
    out = []
    with open(f"judged.{v}") as f:
        for line in f:
            p = line.rstrip("\n").split("\t")
            tag = "E" if p[0] == "E" else "R"
            q = p[2:] if tag == "E" else p[1:]
            key = (tag, p[1] if tag == "E" else p[0], q[0], q[1])
            verdict = p[-4]
            ends = p[-1][5:].split(",")
            self_d = [float(x) for x in p[-3].split(",")] if verdict != "NOTRUTH" else [9, 9]
            label = p[-2]
            cls = verdict.split()[0]
            row = int(p[1] if tag == "E" else p[0])
            past = q[6] if len(q) > 6 else ""
            unit = q[7] if len(q) > 7 else ""
            out.append((key, tag, row, cls, verdict, ends, q[3], q[5], past, unit, self_d, label))
    return out


def lying_rows(judged):
    """The rows every arc of which has both ends on the surface, and their arc count."""
    rows = collections.defaultdict(list)
    for x in judged:
        rows[(x[1], x[2])].append(x[5])
    lying = {k for k, v in rows.items() if k[0] == "R" and all(e == ["on", "on"] for e in v)}
    return lying, sum(len(rows[k]) for k in lying)


def wrong_kind(verdict):
    parts = verdict.split()[1].split("-")
    return parts[0] + "-" + "-".join(parts[1:3])


def main():
    m_all, h12_all, h_all = load("main"), load("head12b"), load("head4")
    assert [x[0] for x in m_all] == [x[0] for x in h_all]
    lying, arcs = lying_rows(m_all)
    print("lying rows", len(lying), "arcs", arcs)
    for tag in ["R", "E"]:
        c = collections.Counter()
        for m, h12, h in zip(m_all, h12_all, h_all, strict=True):
            if m[1] != tag or (tag, m[2]) in lying:
                continue
            c[(m[3], h12[3], h[3])] += 1
        print("transitions", tag, sum(c.values()))
        for k, n in sorted(c.items(), key=lambda kv: -kv[1]):
            print("   main %-6s -> 1-2 %-6s -> all %-6s %d" % (*k, n))
    for v, judged in [("main", m_all), ("head12", h12_all), ("head", h_all)]:
        w = [x for x in judged if x[3] == "WRONG" and (x[1], x[2]) not in lying]
        print(v, "WRONG", len(w), collections.Counter(wrong_kind(x[4]) for x in w).most_common(8))
    print("--- head WRONG")
    for h in h_all:
        if h[3] == "WRONG" and (h[1], h[2]) not in lying:
            print(h[1], h[2], h[6], h[7], h[8][:80], h[4][:120], h[5])
    print("--- OK->OK->REF (item 3 alone)")
    for m, h12, h in zip(m_all, h12_all, h_all, strict=True):
        if (m[1], m[2]) in lying:
            continue
        if m[3] == "OK" and h12[3] == "OK" and h[3] == "REF":
            print(h[1], h[2], "past", h[6], "ends", h[5], "main", m[8][:60], "|", h[9][:110])


if __name__ == "__main__":
    main()
