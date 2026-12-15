import sys, os, collections, re
def load(d):
    out = collections.defaultdict(list)   # (bin,test) -> [(kind,text)]
    for fn in os.listdir(d):
        for line in open(os.path.join(d, fn), errors="replace"):
            parts = line.rstrip("\n").split("\t", 3)
            if len(parts) < 4: continue
            b, t, k, x = parts
            out[(b, t)].append((k, x))
    return out
if sys.argv[1] == "pairs":
    base, head = load(sys.argv[2]), load(sys.argv[3])
    keys = sorted(set(base) | set(head))
    same = diff = only = 0; nonempty = 0
    for key in keys:
        pb = [x for k, x in base.get(key, []) if k.startswith("pairs")]
        ph = [x for k, x in head.get(key, []) if k.startswith("pairs")]
        if not pb and not ph: continue
        if key not in base or key not in head:
            only += 1; print("ONLY", "base" if key in base else "head", key, len(pb), len(ph)); continue
        if pb == ph:
            same += 1
            if any("Cited" in x or "Contact" in x and "[]" not in x for x in pb): nonempty += 1
        else:
            diff += 1; print("DIFF", key, len(pb), len(ph))
            for a, b in zip(pb, ph):
                if a != b: print("   base:", a[:1500]); print("   head:", b[:1500]); break
    print("tests with pairs lines: same", same, "diff", diff, "only-one-side", only)
elif sys.argv[1] == "copies":
    head = load(sys.argv[2])
    n = 0
    for key, ev in sorted(head.items()):
        c = sum(1 for k, _ in ev if k == "copy"); a = sum(1 for k, _ in ev if k == "accounted")
        p = sum(1 for k, _ in ev if k.startswith("pairs"))
        if c: n += 1; print(c, a, p, key[0], key[1], sep="\t")
    print("tests minting copies:", n, file=sys.stderr)
elif sys.argv[1] == "joins":
    head = load(sys.argv[2]); cnt = collections.Counter()
    for key, ev in head.items():
        for k, x in ev:
            if k == "join":
                x = re.sub(r"Some\(EdgeKey\([^)]*\)\)", "Some", x); cnt[x] += 1
    for x, c in cnt.most_common(): print(c, x)
elif sys.argv[1] == "mutant":
    head = load(sys.argv[2]); cnt = collections.Counter()
    for key, ev in sorted(head.items()):
        kinds = [k for k, _ in ev]
        if "copy-dropped" not in kinds: continue
        acc = [x for k, x in ev if k == "accounted"]
        i = kinds.index("copy-dropped")
        after = [x for k, x in ev[i:] if k == "accounted"]
        if not after: v = "no-accounted-after-drop"
        elif any("CellUnstated" in x for x in after): v = "CellUnstated"
        else: v = "ACCEPTED"
        cnt[v] += 1; print(v, key[0], key[1], sep="\t")
    print(dict(cnt), file=sys.stderr)
if sys.argv[1] == "persplit":
    head = load(sys.argv[2]); cnt = collections.Counter(); ex = collections.defaultdict(list)
    for key, ev in sorted(head.items()):
        i = 0
        while i < len(ev):
            if ev[i][0] != "split-begin": i += 1; continue
            j = i + 1; dropped = 0; res = "panic-or-error-before-accounted"
            while j < len(ev) and ev[j][0] != "split-begin":
                if ev[j][0] == "copy-dropped": dropped += 1
                if ev[j][0] == "accounted":
                    res = "ACCEPTED" if ev[j][1] == "ok" else ("CellUnstated" if "CellUnstated" in ev[j][1] else ev[j][1]); break
                j += 1
            if dropped:
                cnt[res] += 1
                if len(ex[res]) < 400: ex[res].append(key[1])
            i = j
    print(dict(cnt))
    for r, ks in ex.items(): print(r, len(set(ks)), "tests:", sorted(set(ks))[:12])
