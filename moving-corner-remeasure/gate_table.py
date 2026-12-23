#!/usr/bin/env python3
"""Tables of gate_asks.sh's logs: gate_table.py DIR [bodies]. An ask is a body of one
of the document's own leaves (or its evaluation over the whole box), by the read
door's setting; `bodies` lists each. A leaf the hook replayed first as a half of a
refusing one is served from the drive's store and not finished again, so its asks
are taken from that replay."""
import collections, glob, os, re, sys
def spread(s): return max(((float(a) / float(b), float(a)) for a, b in re.findall(r"w=([^,]+),l=(\S+)", s)), default=(0, 0))
def verdict(f):
    v = f[7]
    if v.startswith("KILLED"): return v
    k = re.search(r"stop: (\w+)", v); ab = re.search(r"a: FaceKey\((\w+)\), b: FaceKey\((\w+)\)", v); m = re.search(r"splits: (\d+)", f[8] if len(f) > 8 else "")
    n = "Embedded" if v.startswith("Embedded") else (k.group(1) if k else re.sub(r"\W.*", "", v.replace("Refused(", ""))) + (f" {ab[1]}/{ab[2]}" if ab else "")
    return f"{n}, {m.group(1) if m else '?'} splits, {f[6]}"
def lab(s):
    m = re.match(r"(leaf|half\d) (\w+) (\S+)(?: of (\S+))?", s); return m.groups() if m else ("box", "open", "whole", None)
tot = collections.Counter()
def main():
    for p in sorted(glob.glob(sys.argv[1] + "/*.tsv")):
        asks, did, cur = collections.OrderedDict(), {}, []
        pend = []
        for l in open(p):
            f = l.rstrip("\n").split("\t")
            if f[0] == "ASK": pend.append(f)
            elif f[0] == "LEAF":
                k = lab(f[1]); asks.setdefault((k[1], k[2]), []); own = k[0] == "leaf"
                mine = [x for x in pend if lab(x[3])[:3] == k[:3]]; other = [x for x in pend if x not in mine]
                if mine: asks[(k[1], k[2])] = mine
                if other: asks.setdefault(("open", "whole"), []).extend(other)
                pend = []
                if own: did[(k[1], k[2])] = f[2]
        if pend: asks.setdefault(("open", "whole"), []).extend(pend)
        did.setdefault(("open", "whole"), "evaluated whole")
        t = os.path.basename(p)[:-4]
        for door in ("open", "shut"):
            own = [(b, f) for (d, b), v in asks.items() if d == door and (d, b) in did for f in v]
            if not own: continue
            e = [f for _, f in own if f[7].startswith("Embedded")]; bad = [(b, f) for b, f in own if not f[7].startswith("Embedded")]
            r = sorted(spread(f[5])[0] for _, f in own); sp = max((int(re.search(r"splits: (\d+)", f[8])[1]) for f in e), default=0)
            for k, n in (("asks", len(own)), ("embedded", len(e)), ("bodies", len({f[4] + f[5] for _, f in own}))): tot[(door, k)] += n
            print(f"{t} | door {door} | leaves {len({b for b, _ in own})} | asks {len(own)} | embedded {len(e)} | w/l median {100*r[len(r)//2]:.2g}% max {100*r[-1]:.2g}% | widest embedded {100*max((spread(f[5])[0] for f in e), default=0):.2g}% | most splits {sp}")
            if len(sys.argv) > 2: [print("     ", b, "faces", f[4], f"w/l {100*spread(f[5])[0]:.3g}%", verdict(f)) for b, f in own]
            for b, f in bad: print(f"   REFUSES {b} faces {f[4]} w/l {100*spread(f[5])[0]:.3g}% {verdict(f)} | the drive: {did[(door, b)]}")
            roots = {b for b, _ in bad}
            for d in (1, 2, 3):
                hs = [(k, f) for k, v in asks.items() for f in v if (h := lab(f[3]))[0] == f"half{d}" and h[1] == door and h[3] in roots]
                if hs: print(f"      halves at level {d}: {len(hs)} asks, {sum(f[7].startswith('Embedded') for _, f in hs)} embed;", "; ".join(f"{k[1]} w/l {100*spread(f[5])[0]:.3g}% {verdict(f)}" for k, f in hs if not f[7].startswith("Embedded"))[:700])
    print({f"{a} {b}": n for (a, b), n in tot.items()})
if __name__ == "__main__": main()
